//! The downloaded model's runner. It starts on the first question, stays up
//! for the next one, and stops after ten idle minutes or when the app quits,
//! so it holds gigabytes only while it is in use.

use std::io;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use reqwest::blocking::Client;

use crate::ai::local::fetch::Stop;
use crate::ai::local::models::DownloadControl;
use crate::net::{random_key, tls_config};

const IDLE_LIMIT: Duration = Duration::from_secs(10 * 60);
/// A big model can take minutes to load before the runner answers.
const START_WAIT: Duration = Duration::from_secs(300);
/// Room for a conversation, far more than the check after a download needs.
const CHAT_CONTEXT: &str = "8192";
const CHECK_CONTEXT: &str = "512";

/// A started runner. It stops when this goes out of scope, however a check
/// or a chat ends.
struct RunningServer {
    child: Child,
    port: u16,
    key: String,
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl RunningServer {
    fn link(&self) -> RunnerLink {
        RunnerLink {
            address: format!("http://127.0.0.1:{}", self.port),
            key: self.key.clone(),
        }
    }
}

/// How chat reaches the runner. The key comes through the environment, so it
/// is not in the process list, and other programs on the computer cannot ask.
pub(crate) struct RunnerLink {
    pub(crate) address: String,
    pub(crate) key: String,
}

/// Start the model server on a free port, with a random key.
fn start_server(
    server: &Path,
    model: &Path,
    gpu_layers: &str,
    context: &str,
    key: String,
) -> io::Result<RunningServer> {
    let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let folder = server.parent().unwrap_or(Path::new("."));
    let child = Command::new(server)
        .args(["--host", "127.0.0.1", "--port", &port.to_string()])
        .args(["-ngl", gpu_layers, "-c", context])
        .arg("-m")
        .arg(model)
        .current_dir(folder)
        .env("LD_LIBRARY_PATH", folder)
        .env("LLAMA_API_KEY", &key)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(RunningServer { child, port, key })
}

/// Wait until the runner reports healthy. False when it exits, takes too long,
/// or `stop` says to give up.
fn answers(server: &mut RunningServer, stop: &dyn Fn() -> bool) -> bool {
    let Ok(tls) = tls_config() else {
        return false;
    };
    let client = Client::builder()
        .tls_backend_preconfigured(tls)
        .no_proxy()
        .timeout(Duration::from_secs(5))
        .build();
    let Ok(client) = client else {
        return false;
    };
    let url = format!("http://127.0.0.1:{}/health", server.port);
    let started = Instant::now();
    while started.elapsed() < START_WAIT && !stop() {
        if !matches!(server.child.try_wait(), Ok(None)) {
            return false;
        }
        if client
            .get(&url)
            .send()
            .is_ok_and(|reply| reply.status().is_success())
        {
            return true;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    false
}

/// Start the runner on the model, on the graphics card if it can and on the
/// processor if it cannot, and wait until it answers.
fn start_answering(
    server: &Path,
    model: &Path,
    context: &str,
    stop: &dyn Fn() -> bool,
) -> Result<RunningServer, Stop> {
    let key = random_key().map_err(|error| Stop::Failed(error.to_string()))?;
    for gpu_layers in ["99", "0"] {
        let mut running = start_server(server, model, gpu_layers, context, key.clone())?;
        if answers(&mut running, stop) {
            return Ok(running);
        }
        if stop() {
            return Err(Stop::Asked);
        }
    }
    Err(Stop::Failed(
        "The model downloaded, but it would not start here. This computer may not have enough memory."
            .into(),
    ))
}

/// See a downloaded model answer, then stop it again. Chat starts it when it
/// needs it, so the check does not hold the memory.
pub(crate) fn check_model(
    server: &Path,
    model: &Path,
    control: &DownloadControl,
) -> Result<(), Stop> {
    start_answering(server, model, CHECK_CONTEXT, &|| control.should_stop()).map(|_| ())
}

struct Running {
    model_id: String,
    last_used: Instant,
    server: RunningServer,
}

/// The one runner the app keeps up, if any. A start can take minutes, so it
/// holds `starting` and never `running`, which stopping and ticks need.
#[derive(Default)]
pub(crate) struct Runner {
    running: Mutex<Option<Running>>,
    starting: Mutex<()>,
    /// Counts stops, so that a start under way can see it should give up.
    stops: AtomicU64,
}

impl Runner {
    /// A link to a runner on this model, starting one if needed. Another
    /// model's runner stops first, since a computer rarely fits two.
    pub(crate) fn link(
        &self,
        model_id: &str,
        server: &Path,
        file: &Path,
    ) -> Result<RunnerLink, String> {
        let could_not = "The model would not start. This computer may not have enough memory.";
        let cut_short = "The model stopped before it could answer. Try again.";
        let stops = self.stops.load(Ordering::SeqCst);
        let stopped = || self.stops.load(Ordering::SeqCst) != stops;
        let _one_at_a_time = self.starting.lock().map_err(|_| could_not.to_owned())?;
        {
            let mut running = self.running.lock().map_err(|_| could_not.to_owned())?;
            if let Some(current) = running.as_mut() {
                if current.model_id == model_id {
                    current.last_used = Instant::now();
                    return Ok(current.server.link());
                }
            }
            *running = None;
        }
        let started =
            start_answering(server, file, CHAT_CONTEXT, &stopped).map_err(|stop| match stop {
                Stop::Failed(text) => text,
                Stop::Asked => cut_short.to_owned(),
            })?;
        let mut running = self.running.lock().map_err(|_| could_not.to_owned())?;
        if stopped() {
            return Err(cut_short.to_owned());
        }
        let link = started.link();
        *running = Some(Running {
            model_id: model_id.to_owned(),
            last_used: Instant::now(),
            server: started,
        });
        Ok(link)
    }

    /// Count a reply as use, so a long answer does not look idle.
    pub(crate) fn touch(&self) {
        if let Ok(mut running) = self.running.lock() {
            if let Some(current) = running.as_mut() {
                current.last_used = Instant::now();
            }
        }
    }

    /// Stop the runner if it has sat unused for the idle limit.
    pub(crate) fn stop_if_idle(&self, now: Instant) {
        if let Ok(mut running) = self.running.lock() {
            let idle = running
                .as_ref()
                .is_some_and(|current| now.duration_since(current.last_used) >= IDLE_LIMIT);
            if idle {
                *running = None;
            }
        }
    }

    /// Stop the runner now. A start under way gives up at its next check, and
    /// this waits for that, so no process outlives the app.
    pub(crate) fn stop(&self) {
        self.stops.fetch_add(1, Ordering::SeqCst);
        let _started_or_gave_up = self.starting.lock();
        if let Ok(mut running) = self.running.lock() {
            *running = None;
        }
    }

    pub(crate) fn is_running(&self) -> bool {
        self.running.lock().is_ok_and(|running| running.is_some())
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    use std::os::unix::fs::PermissionsExt;
    use std::sync::Arc;

    #[test]
    fn stopping_ends_a_start_that_is_still_waiting() {
        let dir = tempfile::tempdir().unwrap();
        let server = dir.path().join("llama-server");
        std::fs::write(&server, "#!/bin/sh\nexec sleep 60\n").unwrap();
        std::fs::set_permissions(&server, std::fs::Permissions::from_mode(0o755)).unwrap();

        let runner = Arc::new(Runner::default());
        let starter = runner.clone();
        let start = std::thread::spawn(move || starter.link("model", &server, Path::new("model")));
        std::thread::sleep(Duration::from_millis(400));

        let asked = Instant::now();
        runner.stop_if_idle(asked);
        runner.touch();
        runner.stop();
        assert!(asked.elapsed() < Duration::from_secs(10));
        assert!(start.join().unwrap().is_err());
        assert!(!runner.is_running());
    }
}
