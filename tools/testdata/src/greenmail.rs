//! GreenMail in a Podman container, as the fake new mailbox (Gmail chunk
//! 14b). It serves plain IMAP on a loopback port, which the plugin allows
//! only for loopback. A small proxy in front of it can drop the connection
//! partway, for the dropped-connection fault.
//!
//! GreenMail cannot fill a quota or turn away one message on its own, so
//! those faults are not covered here yet.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

pub const IMAGE: &str = "docker.io/greenmail/standalone:2.1.3";
pub const USER: &str = "mara.lindqvist@newmail.example.net";
pub const PASSWORD: &str = "dlph-app-password-1";
/// The screens' GreenMail: its container and fixed ports (IMAP, SMTP).
pub const SCREEN_NAME: &str = "freeorbit-greenmail-screen";
pub const SCREEN_IMAP: u16 = 11143;
pub const SCREEN_SMTP: u16 = 11025;
/// The name `greenmail start` gives its container, so `stop` can find it.
pub const SHARED_NAME: &str = "freeorbit-greenmail";
/// Mailbox users the test container has besides `USER`, one per test, so tests
/// sharing one container do not see each other's mail.
const TEST_USERS: usize = 32;
/// A test container stops itself after this long, even if the run is killed.
const TEST_TIMEOUT_SECS: &str = "900";

/// The test user for the `n`th test, with `PASSWORD`.
pub fn test_user(n: usize) -> String {
    format!("box{n}@newmail.example.net")
}

/// One GreenMail for every test in this run. None when Podman is missing.
/// Each test takes its own user with `next_user`.
pub fn shared() -> Option<&'static Greenmail> {
    static SHARED: OnceLock<Option<Greenmail>> = OnceLock::new();
    SHARED
        .get_or_init(|| {
            if !podman_available() {
                return None;
            }
            // Earlier runs leave theirs until it times out. Clear them first.
            if let Ok(out) = Command::new("podman")
                .args(["ps", "-aq", "--filter", "name=dlph-greenmail-test-"])
                .output()
            {
                for id in String::from_utf8_lossy(&out.stdout).split_whitespace() {
                    let _ = Command::new("podman")
                        .args(["rm", "-f", "-t", "0", id])
                        .output();
                }
            }
            let port = free_port().expect("a free port");
            let name = format!("dlph-greenmail-test-{}", std::process::id());
            Some(Greenmail::run(&name, port, true).expect("GreenMail starts"))
        })
        .as_ref()
}

/// A mailbox user no other test in this run has.
pub fn next_user() -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    assert!(n < TEST_USERS, "add more TEST_USERS in greenmail.rs");
    test_user(n)
}

/// One running GreenMail. Stopped when dropped, unless it is the shared one.
pub struct Greenmail {
    pub port: u16,
    /// Plain SMTP, for sending the notice (GM-20).
    pub smtp_port: u16,
    name: String,
    keep: bool,
}

pub fn podman_available() -> bool {
    Command::new("podman")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
}

impl Greenmail {
    /// Start a fresh GreenMail with one user. None when Podman is missing.
    pub fn start() -> Result<Option<Self>, String> {
        if !podman_available() {
            return Ok(None);
        }
        let port = free_port()?;
        let name = format!("dlph-greenmail-{}-{port}", std::process::id());
        Self::run(&name, port, false).map(Some)
    }

    /// Start the shared container for an app-testing run.
    pub fn start_shared() -> Result<Self, String> {
        if !podman_available() {
            return Err("Podman is not installed. See docs/workflow/tools.md.".into());
        }
        let _ = Command::new("podman")
            .args(["rm", "-f", "-t", "0", SHARED_NAME])
            .output();
        Self::run(SHARED_NAME, free_port()?, true)
    }

    pub fn stop_shared() -> Result<(), String> {
        let out = Command::new("podman")
            .args(["rm", "-f", "-t", "0", SHARED_NAME])
            .output()
            .map_err(|err| err.to_string())?;
        if out.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).into_owned())
        }
    }

    fn run(name: &str, port: u16, keep: bool) -> Result<Self, String> {
        // Each free port is let go at once, so two asks can return the same one.
        let mut smtp_port = free_port()?;
        while smtp_port == port {
            smtp_port = free_port()?;
        }
        Self::run_at(name, port, smtp_port, keep)
    }

    /// The GreenMail screens read live (chunk 35i), on fixed ports so a
    /// scenario built before a run still finds it. Started by a scenario that
    /// needs it, kept up through a screen review, and stopped with the app.
    /// Each such scenario signs in as its own user, so parallel apps keep apart.
    pub fn start_screen() -> Result<(), String> {
        if TcpStream::connect(("127.0.0.1", SCREEN_IMAP)).is_ok() {
            return Ok(());
        }
        if !podman_available() {
            return Err("Podman is not installed. See docs/workflow/tools.md.".into());
        }
        let _ = Command::new("podman")
            .args(["rm", "-f", "-t", "0", SCREEN_NAME])
            .output();
        let server = Self::run_at(SCREEN_NAME, SCREEN_IMAP, SCREEN_SMTP, true)?;
        for seed in crate::test_data_plugins()
            .into_iter()
            .filter_map(|plugin| plugin.mail_server_seed)
        {
            (seed.fill)(server.port)?;
        }
        Ok(())
    }

    /// Have the app's start bring up the screens' GreenMail, and start it now.
    pub fn use_screen(data_dir: &std::path::Path) -> Result<(), String> {
        Self::start_screen()?;
        crate::stand_in::set_test_env(
            data_dir,
            "FREEORBIT_TEST_GREENMAIL",
            &SCREEN_IMAP.to_string(),
        )
        .map_err(|err| err.to_string())
    }

    pub fn stop_screen() -> Result<(), String> {
        let _ = Command::new("podman")
            .args(["rm", "-f", "-t", "0", SCREEN_NAME])
            .output();
        Ok(())
    }

    /// Start a fresh GreenMail whose only users are `users`, each with its
    /// own password, such as D28's Gmail with its fake app password (R-98).
    /// None when Podman is missing.
    pub fn start_with_users(users: &[(&str, &str)]) -> Result<Option<Self>, String> {
        if !podman_available() {
            return Ok(None);
        }
        let port = free_port()?;
        let mut smtp_port = free_port()?;
        while smtp_port == port {
            smtp_port = free_port()?;
        }
        let name = format!("dlph-greenmail-{}-{port}", std::process::id());
        let users = users
            .iter()
            .map(|(address, password)| user_option(address, password))
            .collect::<Vec<_>>()
            .join(",");
        Self::run_users(&name, port, smtp_port, false, &users).map(Some)
    }

    fn run_at(name: &str, port: u16, smtp_port: u16, keep: bool) -> Result<Self, String> {
        let plugin_users = crate::test_data_plugins()
            .into_iter()
            .filter_map(|plugin| plugin.mail_server_seed)
            .flat_map(|seed| seed.users.iter())
            .map(|(address, password)| user_option(address, password));
        let users = std::iter::once(user_option(USER, PASSWORD))
            .chain(plugin_users)
            .chain((0..TEST_USERS).map(|n| user_option(&test_user(n), PASSWORD)))
            .collect::<Vec<_>>()
            .join(",");
        Self::run_users(name, port, smtp_port, keep, &users)
    }

    fn run_users(
        name: &str,
        port: u16,
        smtp_port: u16,
        keep: bool,
        users: &str,
    ) -> Result<Self, String> {
        let opts = format!(
            "-Dgreenmail.setup.test.imap -Dgreenmail.setup.test.smtp -Dgreenmail.hostname=0.0.0.0 \
             -Dgreenmail.users={users} -Dgreenmail.users.login=email \
             -Dgreenmail.verbose=false"
        );
        let out = Command::new("podman")
            .args([
                "run",
                "-d",
                "--rm",
                "--timeout",
                TEST_TIMEOUT_SECS,
                "--name",
                name,
                "-p",
            ])
            .arg(format!("127.0.0.1:{port}:3143"))
            .arg("-p")
            .arg(format!("127.0.0.1:{smtp_port}:3025"))
            .args(["-e", &format!("GREENMAIL_OPTS={opts}"), IMAGE])
            .output()
            .map_err(|err| err.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        let started = Self {
            port,
            smtp_port,
            name: name.to_owned(),
            keep,
        };
        started.wait_ready()?;
        Ok(started)
    }

    fn wait_ready(&self) -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(60);
        while Instant::now() < deadline {
            if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", self.port)) {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let mut buf = [0u8; 64];
                if let Ok(n) = stream.read(&mut buf) {
                    if buf[..n].starts_with(b"* OK") {
                        return Ok(());
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        Err("GreenMail did not answer within 60 seconds".into())
    }
}

impl Drop for Greenmail {
    fn drop(&mut self) {
        if !self.keep {
            let _ = Command::new("podman")
                .args(["rm", "-f", "-t", "0", &self.name])
                .output();
        }
    }
}

/// One `greenmail.users` entry: `login:password@domain`.
fn user_option(address: &str, password: &str) -> String {
    let (login, domain) = address.split_once('@').unwrap_or((address, "example.net"));
    format!("{login}:{password}@{domain}")
}

fn free_port() -> Result<u16, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|err| err.to_string())?;
    Ok(listener.local_addr().map_err(|err| err.to_string())?.port())
}

/// A loopback proxy that drops each connection once the client has sent
/// `drop_after` bytes, while dropping is on.
pub struct DropProxy {
    pub port: u16,
    dropping: Arc<AtomicBool>,
}

impl DropProxy {
    pub fn start(upstream: u16, drop_after: u64) -> Result<Self, String> {
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|err| err.to_string())?;
        let port = listener.local_addr().map_err(|err| err.to_string())?.port();
        let dropping = Arc::new(AtomicBool::new(true));
        let flag = dropping.clone();
        std::thread::spawn(move || {
            for client in listener.incoming().flatten() {
                let Ok(server) = TcpStream::connect(("127.0.0.1", upstream)) else {
                    continue;
                };
                // The proxy forwards each read as its own write: without
                // this, Nagle holds each one until a delayed ACK, ~40 ms.
                let _ = client.set_nodelay(true);
                let _ = server.set_nodelay(true);
                let sent = Arc::new(AtomicU64::new(0));
                let limit = flag.load(Ordering::SeqCst).then_some(drop_after);
                pipe(
                    client.try_clone().unwrap(),
                    server.try_clone().unwrap(),
                    Some(sent),
                    limit,
                );
                pipe(server, client, None, None);
            }
        });
        Ok(Self { port, dropping })
    }

    pub fn stop_dropping(&self) {
        self.dropping.store(false, Ordering::SeqCst);
    }

    pub fn start_dropping(&self) {
        self.dropping.store(true, Ordering::SeqCst);
    }
}

fn pipe(mut from: TcpStream, mut to: TcpStream, sent: Option<Arc<AtomicU64>>, limit: Option<u64>) {
    std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        loop {
            let n = match from.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            if to.write_all(&buf[..n]).is_err() {
                break;
            }
            if let (Some(sent), Some(limit)) = (&sent, limit) {
                if sent.fetch_add(n as u64, Ordering::SeqCst) + n as u64 >= limit {
                    break;
                }
            }
        }
        let _ = from.shutdown(Shutdown::Both);
        let _ = to.shutdown(Shutdown::Both);
    });
}

/// Deliver one raw message to `to` over GreenMail's plain SMTP, as mail
/// arriving at the new mailbox (D37's mail). Loopback only.
pub fn deliver(smtp_port: u16, to: &str, raw: &str) -> Result<(), String> {
    use std::io::{BufRead, BufReader, Write};
    let stream =
        std::net::TcpStream::connect(("127.0.0.1", smtp_port)).map_err(|err| err.to_string())?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|err| err.to_string())?);
    let mut writer = stream;
    let mut expect = |code: &str| -> Result<(), String> {
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).map_err(|err| err.to_string())?;
            if !line.starts_with(code) {
                return Err(format!("SMTP said {line:?}, expected {code}"));
            }
            if line.as_bytes().get(3) != Some(&b'-') {
                return Ok(());
            }
        }
    };
    expect("220")?;
    let body = raw
        .replace("\r\n", "\n")
        .replace('\n', "\r\n")
        .replace("\r\n.", "\r\n..");
    for (command, code) in [
        ("EHLO freeorbit.test\r\n".to_owned(), "250"),
        ("MAIL FROM:<sender@freeorbit.test>\r\n".to_owned(), "250"),
        (format!("RCPT TO:<{to}>\r\n"), "250"),
        ("DATA\r\n".to_owned(), "354"),
        (format!("{body}\r\n.\r\n"), "250"),
        ("QUIT\r\n".to_owned(), "221"),
    ] {
        writer
            .write_all(command.as_bytes())
            .map_err(|err| err.to_string())?;
        expect(code)?;
    }
    Ok(())
}

/// Put one message into a user's folder over plain IMAP, making the folder
/// first. For seeding a mailbox; the app never writes this way to Gmail.
pub fn append(port: u16, user: &str, folder: &str, flags: &str, raw: &str) -> Result<(), String> {
    use std::io::{BufRead, BufReader, Write};
    let stream =
        std::net::TcpStream::connect(("127.0.0.1", port)).map_err(|err| err.to_string())?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|err| err.to_string())?);
    let mut writer = stream;
    let mut wait = |tag: &str| -> Result<String, String> {
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).map_err(|err| err.to_string())?;
            if line.is_empty() {
                return Err("IMAP closed the connection".into());
            }
            if line.starts_with('+') || line.starts_with(tag) {
                return Ok(line);
            }
        }
    };
    wait("* OK")?;
    let body = raw.replace("\r\n", "\n").replace('\n', "\r\n");
    let mut send = |text: &str| {
        writer
            .write_all(text.as_bytes())
            .map_err(|err| err.to_string())
    };
    send(&format!("a1 LOGIN \"{user}\" \"{PASSWORD}\"\r\n"))?;
    let ok = wait("a1 ")?;
    if !ok.starts_with("a1 OK") {
        return Err(format!("LOGIN: {ok}"));
    }
    if !folder.eq_ignore_ascii_case("INBOX") {
        send(&format!("a2 CREATE \"{folder}\"\r\n"))?;
        wait("a2 ")?;
    }
    send(&format!(
        "a3 APPEND \"{folder}\" ({flags}) {{{}}}\r\n",
        body.len()
    ))?;
    let go = wait("a3 ")?;
    if !go.starts_with('+') {
        return Err(format!("APPEND: {go}"));
    }
    send(&format!("{body}\r\n"))?;
    let done = wait("a3 ")?;
    if !done.starts_with("a3 OK") {
        return Err(format!("APPEND: {done}"));
    }
    send("a4 LOGOUT\r\n")?;
    Ok(())
}

/// Fill a mailbox over one plain IMAP session: make each of `folders`, even
/// an empty one, then append each `(folder, flags, raw)`. For seeding a
/// stand-in; the app never writes this way to Gmail.
pub fn fill(
    port: u16,
    user: &str,
    password: &str,
    folders: &[&str],
    messages: &[(String, String, String)],
) -> Result<(), String> {
    use std::io::{BufRead, BufReader, Write};
    let stream =
        std::net::TcpStream::connect(("127.0.0.1", port)).map_err(|err| err.to_string())?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|err| err.to_string())?);
    let mut writer = stream;
    let mut wait = |tag: &str| -> Result<String, String> {
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).map_err(|err| err.to_string())?;
            if line.is_empty() {
                return Err("IMAP closed the connection".into());
            }
            if line.starts_with('+') || line.starts_with(tag) {
                return Ok(line);
            }
        }
    };
    let mut send = |text: &str| {
        writer
            .write_all(text.as_bytes())
            .map_err(|err| err.to_string())
    };
    wait("* OK")?;
    send(&format!("a LOGIN \"{user}\" \"{password}\"\r\n"))?;
    let ok = wait("a ")?;
    if !ok.starts_with("a OK") {
        return Err(format!("LOGIN: {ok}"));
    }
    for (n, folder) in folders.iter().enumerate() {
        if !folder.eq_ignore_ascii_case("INBOX") {
            send(&format!("c{n} CREATE \"{folder}\"\r\n"))?;
            wait(&format!("c{n} "))?;
        }
    }
    for (n, (folder, flags, raw)) in messages.iter().enumerate() {
        let body = raw.replace("\r\n", "\n").replace('\n', "\r\n");
        let tag = format!("p{n} ");
        send(&format!(
            "p{n} APPEND \"{folder}\" ({flags}) {{{}}}\r\n",
            body.len()
        ))?;
        let go = wait(&tag)?;
        if !go.starts_with('+') {
            return Err(format!("APPEND: {go}"));
        }
        send(&format!("{body}\r\n"))?;
        let done = wait(&tag)?;
        if !done.starts_with(&format!("p{n} OK")) {
            return Err(format!("APPEND: {done}"));
        }
    }
    send("z LOGOUT\r\n")?;
    Ok(())
}
