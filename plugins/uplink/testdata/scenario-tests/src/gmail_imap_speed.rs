//! Timings for the Gmail IMAP passes (PERF-038, PERF-039): a scan resumed at
//! 90% and a whole copy, against DS-GM-28 `large` with a round trip added in
//! front of the Gmail side: 60,000 distinct messages, 115,873 folder entries.
//! On 2026-11-20 (37y), the copy took 1,289 s before and 45 s after; the
//! resumed scan 12.5 s before (a whole scan 12.6 s) and 7.2 s after. Run by hand:
//! `cargo test --release -p freeorbit-uplink-scenario-tests time_the_gmail -- --ignored --nocapture --test-threads 1`.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::time::{Duration, Instant};

use freeorbit_core::Core;
use freeorbit_uplink as uplink;

use freeorbit_testdata_base::stand_in::mailbox::MailboxStandIn;
use freeorbit_testdata_uplink::assess::{imap, Profile};
use freeorbit_testdata_uplink::new_provider::{MARA, PASSWORD as NEW_PASSWORD};
use freeorbit_testdata_uplink::prepared::provider_stand_in;

const UPLINK: &str = freeorbit_uplink::ID;
/// The wait added to each command sent to Gmail, standing for a round trip.
const ROUND_TRIP: Duration = Duration::from_millis(10);

/// A pass-through that holds each write from the client for `ROUND_TRIP`
/// before the server sees it. Replies pass at once.
fn delay_proxy(upstream: u16) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for client in listener.incoming().flatten() {
            let Ok(server) = TcpStream::connect(("127.0.0.1", upstream)) else {
                continue;
            };
            let _ = client.set_nodelay(true);
            let _ = server.set_nodelay(true);
            let (client_back, server_back) =
                (client.try_clone().unwrap(), server.try_clone().unwrap());
            std::thread::spawn(move || pipe(client, server, ROUND_TRIP));
            std::thread::spawn(move || pipe(server_back, client_back, Duration::ZERO));
        }
    });
    port
}

fn pipe(mut from: TcpStream, mut to: TcpStream, wait: Duration) {
    let mut buf = [0u8; 64 * 1024];
    while let Ok(n) = from.read(&mut buf) {
        if n == 0 {
            break;
        }
        if !wait.is_zero() {
            std::thread::sleep(wait);
        }
        if to.write_all(&buf[..n]).is_err() {
            break;
        }
    }
    let _ = to.shutdown(Shutdown::Both);
}

struct Setup {
    _dir: tempfile::TempDir,
    core: Core,
    _gmail: MailboxStandIn,
    _new: MailboxStandIn,
}

/// DS-GM-28 `large` behind the added round trip, signed in and read.
fn setup() -> Setup {
    let gmail = MailboxStandIn::start(imap::stand_in_config(
        imap::USER,
        imap::PASSWORD,
        Profile::Large,
    ))
    .unwrap();
    let new_side = provider_stand_in(MARA).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let core = freeorbit_testdata_uplink::testkit::open(dir.path()).unwrap();
    freeorbit_testdata_uplink::testkit::fresh(&core).unwrap();
    core.install(UPLINK, &[]).unwrap();
    let ctx = core.context(UPLINK).unwrap();
    ctx.start_journey().unwrap();
    uplink::pick_provider(&ctx, "fastmail").unwrap();
    uplink::use_address(&ctx, MARA).unwrap();
    let port = delay_proxy(gmail.imap_port);
    core.approve_host(UPLINK, uplink::GMAIL_IMAP_HOST_ID, "127.0.0.1", port)
        .unwrap();
    core.approve_host(
        UPLINK,
        uplink::COPY_HOST_ID,
        "127.0.0.1",
        new_side.imap_port,
    )
    .unwrap();
    let signed_in = uplink::gmail_imap_connect(&ctx, imap::USER, imap::PASSWORD).unwrap();
    assert_eq!(signed_in.problem, None);
    let started = Instant::now();
    uplink::gmail_imap_read(&ctx, &mut || false).unwrap();
    println!("read: {} ms", started.elapsed().as_millis());
    Setup {
        _dir: dir,
        core,
        _gmail: gmail,
        _new: new_side,
    }
}

#[test]
#[ignore = "timing"]
fn time_the_gmail_scan_resumed_at_90_percent() {
    // How many pause checks a whole scan makes, to pause at 90% of them.
    let whole = setup();
    let mut checks = 0u64;
    let started = Instant::now();
    freeorbit_testdata_uplink::read_scan(&whole.core.context(UPLINK).unwrap(), &mut || {
        checks += 1;
        false
    })
    .unwrap();
    println!("whole scan: {} ms", started.elapsed().as_millis());

    let s = setup();
    let ctx = s.core.context(UPLINK).unwrap();
    let mut left = checks * 9 / 10;
    freeorbit_testdata_uplink::read_scan(&ctx, &mut || {
        left = left.saturating_sub(1);
        left == 0
    })
    .unwrap();
    let started = Instant::now();
    freeorbit_testdata_uplink::read_scan(&ctx, &mut || false).unwrap();
    println!("scan resumed at 90%: {} ms", started.elapsed().as_millis());
    assert_eq!(
        uplink::scan_status(&ctx, None).unwrap().phase,
        uplink::ScanPhase::Done
    );
}

#[test]
#[ignore = "timing"]
fn time_the_gmail_copy() {
    let s = setup();
    let ctx = s.core.context(UPLINK).unwrap();
    assert_eq!(
        uplink::copy_connect(&ctx, MARA, NEW_PASSWORD).unwrap(),
        None
    );
    let included = uplink::move_state(&ctx, &[])
        .unwrap()
        .folders
        .into_iter()
        .filter(|f| f.included)
        .map(|f| f.name)
        .collect();
    uplink::copy_begin(&ctx, &included).unwrap();
    let started = Instant::now();
    uplink::run_copy_job(&ctx, &mut || false).unwrap();
    println!("copy: {} ms", started.elapsed().as_millis());
    uplink::copy_count(&ctx).unwrap();
    let copy = uplink::move_state(&ctx, &[]).unwrap().copy.unwrap();
    let copied: u64 = copy
        .folders
        .iter()
        .filter(|f| f.included)
        .map(|f| f.count)
        .sum();
    println!("copied {copied} messages");
    for folder in copy.folders.iter().filter(|f| f.included) {
        assert_eq!(folder.counted, Some(folder.count), "{}", folder.name);
    }
}
