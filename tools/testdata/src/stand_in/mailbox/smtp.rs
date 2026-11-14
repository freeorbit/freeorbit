//! The stand-in's SMTP side: submission with AUTH (RFC 6409, RFC 4954),
//! scripted per-recipient replies with RFC 5321 and RFC 3463 codes (R-GM-141),
//! and each envelope and message logged whole (R-GM-133).

use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex};

use super::{lock, record, Config, Shared, Smtp};

struct Session {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    shared: Arc<Mutex<Shared>>,
    config: Arc<Config>,
    user: Option<String>,
    from: Option<String>,
    to: Vec<String>,
}

/// Serve one connection until QUIT or a drop.
pub(super) fn serve(stream: TcpStream, shared: Arc<Mutex<Shared>>, config: Arc<Config>) {
    let Ok(writer) = stream.try_clone() else {
        return;
    };
    let mut session = Session {
        reader: BufReader::new(stream),
        writer,
        shared,
        config,
        user: None,
        from: None,
        to: Vec::new(),
    };
    if session
        .send("220 newmail.example.net ESMTP DLPH-D39 stand-in")
        .is_ok()
    {
        while let Ok(Some(line)) = session.line() {
            match session.handle(&line) {
                Ok(true) => {}
                _ => break,
            }
        }
    }
    let _ = session.writer.shutdown(Shutdown::Both);
}

/// Standard base64, enough for AUTH.
fn base64_decode(text: &str) -> Vec<u8> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    let (mut buffer, mut bits) = (0u32, 0u32);
    for byte in text.trim().bytes() {
        let Some(value) = ALPHABET.iter().position(|b| *b == byte) else {
            continue;
        };
        buffer = (buffer << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    out
}

/// The address between angle brackets.
fn address(line: &str) -> String {
    line.split_once('<')
        .and_then(|(_, rest)| rest.split_once('>'))
        .map_or_else(|| line.to_owned(), |(inside, _)| inside.to_owned())
}

impl Session {
    fn send(&mut self, text: &str) -> std::io::Result<()> {
        self.writer.write_all(format!("{text}\r\n").as_bytes())?;
        self.writer.flush()
    }

    fn line(&mut self) -> std::io::Result<Option<String>> {
        let mut raw = Vec::new();
        if self.reader.read_until(b'\n', &mut raw)? == 0 {
            return Ok(None);
        }
        Ok(Some(
            String::from_utf8_lossy(&raw)
                .trim_end_matches(['\r', '\n'])
                .to_owned(),
        ))
    }

    fn log(&self, command: &str, detail: String) {
        record(&self.shared, "SMTP", command, detail, false);
    }

    /// Handle one command. False ends the connection.
    fn handle(&mut self, line: &str) -> std::io::Result<bool> {
        let verb = line
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        match verb.as_str() {
            "EHLO" | "HELO" => {
                self.log(&verb, line[verb.len()..].trim().to_owned());
                self.send("250-newmail.example.net")?;
                self.send("250-AUTH PLAIN LOGIN")?;
                self.send("250-SIZE 35882577")?;
                self.send("250 8BITMIME")?;
            }
            "AUTH" => self.auth(line)?,
            "MAIL" => return self.mail(line),
            "RCPT" => self.rcpt(line)?,
            "DATA" => self.data()?,
            "RSET" => {
                self.from = None;
                self.to.clear();
                self.send("250 2.0.0 OK")?;
            }
            "NOOP" => self.send("250 2.0.0 OK")?,
            "QUIT" => {
                self.log("QUIT", String::new());
                self.send("221 2.0.0 Bye")?;
                return Ok(false);
            }
            _ => {
                self.log(&verb, line.to_owned());
                self.send("502 5.5.1 Not implemented")?;
            }
        }
        Ok(true)
    }

    fn auth(&mut self, line: &str) -> std::io::Result<()> {
        let mut words = line.split_whitespace().skip(1);
        let mechanism = words.next().unwrap_or_default().to_ascii_uppercase();
        let (user, password) = if mechanism == "LOGIN" {
            self.send("334 VXNlcm5hbWU6")?;
            let user = self.line()?.unwrap_or_default();
            self.send("334 UGFzc3dvcmQ6")?;
            let password = self.line()?.unwrap_or_default();
            (
                String::from_utf8_lossy(&base64_decode(&user)).into_owned(),
                String::from_utf8_lossy(&base64_decode(&password)).into_owned(),
            )
        } else {
            let initial = match words.next() {
                Some(initial) => initial.to_owned(),
                None => {
                    self.send("334 ")?;
                    self.line()?.unwrap_or_default()
                }
            };
            let decoded = base64_decode(&initial);
            let mut parts = decoded.split(|b| *b == 0).skip(1);
            let user = String::from_utf8_lossy(parts.next().unwrap_or_default()).into_owned();
            let password = String::from_utf8_lossy(parts.next().unwrap_or_default()).into_owned();
            (user, password)
        };
        let known = self
            .config
            .accounts
            .iter()
            .any(|a| a.user.eq_ignore_ascii_case(&user) && a.password == password);
        if self.config.smtp == Smtp::AuthRefused || !known {
            self.log("AUTH", format!("{mechanism} {user} -> 535"));
            return self.send("535 5.7.8 Authentication credentials invalid");
        }
        self.log("AUTH", format!("{mechanism} {user} -> 235"));
        self.user = Some(user);
        self.send("235 2.7.0 Authentication successful")
    }

    fn mail(&mut self, line: &str) -> std::io::Result<bool> {
        if self.user.is_none() {
            self.send("530 5.7.0 Authentication required")?;
            return Ok(true);
        }
        if let Smtp::DropAfter(after) = self.config.smtp {
            let mut shared = lock(&self.shared);
            if shared.delivered >= after && !shared.dropped_smtp {
                shared.dropped_smtp = true;
                drop(shared);
                self.log("DROP", format!("after {after} messages"));
                return Ok(false);
            }
        }
        let from = address(line);
        self.log("MAIL", from.clone());
        self.from = Some(from);
        self.to.clear();
        self.send("250 2.1.0 OK")?;
        Ok(true)
    }

    fn rcpt(&mut self, line: &str) -> std::io::Result<()> {
        if self.from.is_none() {
            return self.send("503 5.5.1 MAIL first");
        }
        let to = address(line);
        let reply = match &self.config.smtp {
            Smtp::Cap(limit) if self.to.len() >= *limit => "452 4.5.3 Too many recipients",
            Smtp::Mixed(script) => {
                match script.iter().find(|(who, _)| who.eq_ignore_ascii_case(&to)) {
                    Some((who, replies)) => {
                        let mut shared = lock(&self.shared);
                        let tries = shared.tries.entry(who.to_ascii_lowercase()).or_default();
                        let reply = replies[(*tries).min(replies.len() - 1)];
                        *tries += 1;
                        reply
                    }
                    None => "250 2.1.5 OK",
                }
            }
            _ => "250 2.1.5 OK",
        };
        self.log("RCPT", format!("{to} -> {}", &reply[..3]));
        if reply.starts_with('2') {
            self.to.push(to);
        }
        self.send(reply)
    }

    fn data(&mut self) -> std::io::Result<()> {
        if self.to.is_empty() {
            return self.send("503 5.5.1 RCPT first");
        }
        self.send("354 Go ahead")?;
        let mut message = String::new();
        loop {
            let Some(line) = self.line()? else {
                return Ok(());
            };
            if line == "." {
                break;
            }
            // Undo dot-stuffing (RFC 5321 §4.5.2).
            message.push_str(line.strip_prefix('.').unwrap_or(&line));
            message.push_str("\r\n");
        }
        let envelope = format!(
            "from {} to {}",
            self.from.clone().unwrap_or_default(),
            self.to.join(", ")
        );
        self.log("DATA", format!("{envelope}\n{message}"));
        lock(&self.shared).delivered += 1;
        self.from = None;
        self.to.clear();
        self.send("250 2.0.0 Queued")
    }
}
