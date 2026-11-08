//! A slow pass-through to the screens' GreenMail (chunk 35i).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

/// A slow pass-through to the screens' GreenMail, so a copy started on
/// screen is still running when its picture is taken (gm-overview-running).
pub const SLOW_IMAP: u16 = 11144;
/// How much the slow pass-through lets through, each way, per tenth of a second.
const SLOW_BYTES: usize = 512;

fn slow_pipe(mut from: TcpStream, mut to: TcpStream) {
    let mut buffer = [0u8; SLOW_BYTES];
    while let Ok(n) = from.read(&mut buffer) {
        if n == 0 || to.write_all(&buffer[..n]).is_err() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = to.shutdown(std::net::Shutdown::Both);
}

/// Pass each connection on `SLOW_IMAP` through to the screens' GreenMail, slowly.
pub(super) fn serve_slow_imap() {
    let Ok(listener) = TcpListener::bind(("127.0.0.1", SLOW_IMAP)) else {
        return;
    };
    for client in listener.incoming().flatten() {
        let Ok(server) = TcpStream::connect(("127.0.0.1", crate::greenmail::SCREEN_IMAP)) else {
            continue;
        };
        let (Ok(client_back), Ok(server_back)) = (client.try_clone(), server.try_clone()) else {
            continue;
        };
        std::thread::spawn(move || slow_pipe(client, server));
        std::thread::spawn(move || slow_pipe(server_back, client_back));
    }
}
