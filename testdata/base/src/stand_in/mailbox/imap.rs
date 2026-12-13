//! The stand-in's IMAP side: just what the app's client sends (RFC 9051,
//! RFC 3501 as the floor). Plain text, since it is loopback only.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex};

use super::{
    body_marker, header_of, lock, message_id, record, Config, Fault, Imap, Shared, SPECIAL,
};

/// One part of a command line.
#[derive(Debug, Clone)]
enum Token {
    Text(String),
    Literal(Vec<u8>),
}

impl Token {
    fn text(&self) -> String {
        match self {
            Token::Text(text) => text.clone(),
            Token::Literal(bytes) => String::from_utf8_lossy(bytes).into_owned(),
        }
    }
}

struct Session {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    shared: Arc<Mutex<Shared>>,
    config: Arc<Config>,
    user: Option<String>,
    selected: Option<String>,
}

/// Serve one connection until it logs out or drops.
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
        selected: None,
    };
    if session
        .send(b"* OK [CAPABILITY IMAP4rev1 UIDPLUS] DLPH-D39 stand-in ready\r\n")
        .is_err()
    {
        return;
    }
    while let Ok(Some((line, tokens))) = session.read_command() {
        match session.handle(&line, &tokens) {
            Ok(true) => {}
            _ => break,
        }
    }
    let _ = session.writer.shutdown(Shutdown::Both);
}

/// Split a line into atoms, quoted strings, and bracketed or parenthesized runs.
fn tokenize(text: &str, out: &mut Vec<Token>) {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            ' ' => i += 1,
            '"' => {
                let mut value = String::new();
                i += 1;
                while i < chars.len() && chars[i] != '"' {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        i += 1;
                    }
                    value.push(chars[i]);
                    i += 1;
                }
                i += 1;
                out.push(Token::Text(value));
            }
            _ => {
                let mut value = String::new();
                let mut depth = 0i32;
                while i < chars.len() && (depth > 0 || chars[i] != ' ') {
                    match chars[i] {
                        '(' | '[' => depth += 1,
                        ')' | ']' => depth -= 1,
                        _ => {}
                    }
                    value.push(chars[i]);
                    i += 1;
                }
                out.push(Token::Text(value));
            }
        }
    }
}

/// The literal size at the end of a line, `{n}` or `{n+}`, and the text before it.
fn literal_at_end(line: &str) -> Option<(&str, usize, bool)> {
    let open = line.rfind('{')?;
    let inner = line[open + 1..].strip_suffix('}')?;
    let (digits, plus) = match inner.strip_suffix('+') {
        Some(digits) => (digits, true),
        None => (inner, false),
    };
    Some((&line[..open], digits.parse().ok()?, plus))
}

/// A sequence set, such as `1:*` or `2,4:6`, as message numbers from 1.
fn sequence(set: &str, exists: usize) -> Vec<usize> {
    let number = |part: &str| {
        if part == "*" {
            exists
        } else {
            part.parse().unwrap_or(0)
        }
    };
    let mut out = Vec::new();
    for part in set.split(',') {
        let (from, to) = match part.split_once(':') {
            Some((a, b)) => (number(a), number(b)),
            None => (number(part), number(part)),
        };
        let (low, high) = (from.min(to), from.max(to));
        out.extend((low.max(1)..=high.min(exists)).filter(|n| *n >= 1));
    }
    out
}

/// A mailbox name as LIST and STATUS give it: quoted when plain, a literal otherwise.
fn mailbox_name(name: &str) -> Vec<u8> {
    let plain =
        name.chars().all(|c| c.is_ascii_graphic() || c == ' ') && !name.contains(['"', '\\']);
    if plain {
        format!("\"{name}\"").into_bytes()
    } else {
        let mut out = format!("{{{}}}\r\n", name.len()).into_bytes();
        out.extend_from_slice(name.as_bytes());
        out
    }
}

impl Session {
    fn send(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.writer.write_all(bytes)?;
        self.writer.flush()
    }

    fn reply(&mut self, tag: &str, text: &str) -> std::io::Result<bool> {
        self.send(format!("{tag} {text}\r\n").as_bytes())?;
        Ok(true)
    }

    /// One command, its literals read in after a go-ahead.
    fn read_command(&mut self) -> std::io::Result<Option<(String, Vec<Token>)>> {
        let mut tokens = Vec::new();
        let mut whole = String::new();
        loop {
            let mut raw = Vec::new();
            if self.reader.read_until(b'\n', &mut raw)? == 0 {
                return Ok(None);
            }
            let line = String::from_utf8_lossy(&raw)
                .trim_end_matches(['\r', '\n'])
                .to_owned();
            match literal_at_end(&line) {
                None => {
                    tokenize(&line, &mut tokens);
                    whole.push_str(&line);
                    return Ok(Some((whole, tokens)));
                }
                Some((before, size, plus)) => {
                    tokenize(before, &mut tokens);
                    whole.push_str(before);
                    if !plus {
                        self.send(b"+ Ready for literal data\r\n")?;
                    }
                    let mut bytes = vec![0; size];
                    self.reader.read_exact(&mut bytes)?;
                    tokens.push(Token::Literal(bytes));
                }
            }
        }
    }

    fn log(&self, command: &str, detail: String, refused: bool) {
        record(&self.shared, "IMAP", command, detail, refused);
    }

    /// Handle one command. False ends the connection.
    fn handle(&mut self, line: &str, tokens: &[Token]) -> std::io::Result<bool> {
        let tag = tokens
            .first()
            .map(Token::text)
            .unwrap_or_else(|| "*".into());
        let mut command = tokens
            .get(1)
            .map(Token::text)
            .unwrap_or_default()
            .to_ascii_uppercase();
        let mut args: Vec<Token> = tokens.iter().skip(2).cloned().collect();
        if command == "UID" {
            command = format!(
                "UID {}",
                args.first()
                    .map(Token::text)
                    .unwrap_or_default()
                    .to_ascii_uppercase()
            );
            args.remove(0);
        }
        match command.as_str() {
            "CAPABILITY" => {
                self.send(b"* CAPABILITY IMAP4rev1 UIDPLUS\r\n")?;
                self.reply(&tag, "OK CAPABILITY completed")
            }
            "NOOP" | "CHECK" => self.reply(&tag, "OK NOOP completed"),
            "ID" => {
                self.send(b"* ID NIL\r\n")?;
                self.reply(&tag, "OK ID completed")
            }
            "LOGOUT" => {
                self.log("LOGOUT", String::new(), false);
                self.send(b"* BYE DLPH-D39 stand-in closing\r\n")?;
                self.reply(&tag, "OK LOGOUT completed")?;
                Ok(false)
            }
            "LOGIN" => self.login(&tag, &args),
            _ if self.user.is_none() => self.reply(&tag, "NO Sign in first"),
            "LIST" | "LSUB" => self.list(&tag),
            "CREATE" => self.create(&tag, &args),
            "SELECT" | "EXAMINE" => self.select(&tag, &command, &args),
            "STATUS" => self.status(&tag, &args),
            "FETCH" | "UID FETCH" => self.fetch(&tag, &command, line, &args),
            "APPEND" => self.append(&tag, &args),
            "CLOSE" | "UNSELECT" => {
                self.selected = None;
                self.reply(&tag, "OK done")
            }
            "ENABLE" => self.reply(&tag, "OK nothing enabled"),
            _ => {
                // STORE, COPY, MOVE, EXPUNGE, DELETE, RENAME and the rest change mail.
                self.log(&command, line.to_owned(), true);
                self.reply(&tag, "NO [CANNOT] DLPH stand-in refuses this command")
            }
        }
    }

    fn login(&mut self, tag: &str, args: &[Token]) -> std::io::Result<bool> {
        let user = args.first().map(Token::text).unwrap_or_default();
        let password = args.get(1).map(Token::text).unwrap_or_default();
        let known = self
            .config
            .accounts
            .iter()
            .any(|a| a.user.eq_ignore_ascii_case(&user) && a.password == password);
        if lock(&self.shared).refuse_logins || !known {
            self.log("LOGIN", format!("{user} -> NO"), false);
            return self.reply(tag, "NO [AUTHENTICATIONFAILED] Invalid credentials");
        }
        self.log("LOGIN", format!("{user} -> OK"), false);
        self.user = Some(user);
        self.reply(tag, "OK LOGIN completed")
    }

    fn list(&mut self, tag: &str) -> std::io::Result<bool> {
        self.log("LIST", String::new(), false);
        let names: Vec<String> = lock(&self.shared).folders.keys().cloned().collect();
        for name in names {
            let special = SPECIAL
                .iter()
                .find(|(folder, _)| *folder == name)
                .filter(|_| matches!(self.config.imap, Imap::Writable(_)))
                .map_or("", |(_, flag)| flag);
            let mut line = format!(
                "* LIST (\\HasNoChildren{}{special}) \"/\" ",
                if special.is_empty() { "" } else { " " }
            )
            .into_bytes();
            line.extend(mailbox_name(&name));
            line.extend_from_slice(b"\r\n");
            self.send(&line)?;
        }
        self.reply(tag, "OK LIST completed")
    }

    fn create(&mut self, tag: &str, args: &[Token]) -> std::io::Result<bool> {
        let name = args.first().map(Token::text).unwrap_or_default();
        if !matches!(self.config.imap, Imap::Writable(_)) {
            self.log("CREATE", name, true);
            return self.reply(tag, "NO [CANNOT] DLPH-D39 is read-only");
        }
        let made = {
            let mut shared = lock(&self.shared);
            match shared.folders.contains_key(&name) {
                true => false,
                false => {
                    shared.folders.insert(name.clone(), Vec::new());
                    true
                }
            }
        };
        self.log("CREATE", name, false);
        match made {
            true => self.reply(tag, "OK CREATE completed"),
            false => self.reply(tag, "NO [ALREADYEXISTS] Mailbox exists"),
        }
    }

    fn select(&mut self, tag: &str, command: &str, args: &[Token]) -> std::io::Result<bool> {
        let name = args.first().map(Token::text).unwrap_or_default();
        let name = if name.eq_ignore_ascii_case("inbox") {
            "INBOX".to_owned()
        } else {
            name
        };
        let exists = lock(&self.shared).folders.get(&name).map(Vec::len);
        self.log(command, name.clone(), false);
        let Some(exists) = exists else {
            return self.reply(tag, "NO [NONEXISTENT] No such mailbox");
        };
        self.send(format!("* {exists} EXISTS\r\n* 0 RECENT\r\n* FLAGS (\\Seen \\Answered \\Flagged \\Deleted \\Draft)\r\n* OK [UIDVALIDITY 1] UIDs valid\r\n* OK [UIDNEXT {}] Predicted next UID\r\n", exists + 1).as_bytes())?;
        self.selected = Some(name);
        self.reply(tag, &format!("OK [READ-ONLY] {command} completed"))
    }

    fn status(&mut self, tag: &str, args: &[Token]) -> std::io::Result<bool> {
        let name = args.first().map(Token::text).unwrap_or_default();
        let exists = lock(&self.shared).folders.get(&name).map(Vec::len);
        self.log("STATUS", name.clone(), false);
        let Some(exists) = exists else {
            return self.reply(tag, "NO [NONEXISTENT] No such mailbox");
        };
        let mut line = b"* STATUS ".to_vec();
        line.extend(mailbox_name(&name));
        line.extend(format!(" (MESSAGES {exists} UIDNEXT {})\r\n", exists + 1).bytes());
        self.send(&line)?;
        self.reply(tag, "OK STATUS completed")
    }

    fn fetch(
        &mut self,
        tag: &str,
        command: &str,
        line: &str,
        args: &[Token],
    ) -> std::io::Result<bool> {
        let Some(folder) = self.selected.clone() else {
            return self.reply(tag, "BAD Select a mailbox first");
        };
        let set = args.first().map(Token::text).unwrap_or_default();
        let items = line.to_ascii_uppercase();
        let mail = lock(&self.shared)
            .folders
            .get(&folder)
            .cloned()
            .unwrap_or_default();
        let wanted = sequence(&set, mail.len());
        let body = items.contains("BODY[]")
            || items.contains("BODY.PEEK[]")
            || items.contains("RFC822 ")
            || items.ends_with("RFC822)");
        self.log(
            command,
            format!(
                "{folder} {set}{}",
                if body {
                    " body"
                } else if items.contains("HEADER.FIELDS") {
                    " field headers"
                } else {
                    " headers"
                }
            ),
            false,
        );
        for n in wanted {
            let message = &mail[n - 1];
            let mut parts: Vec<Vec<u8>> = Vec::new();
            if items.contains("UID") || command == "UID FETCH" {
                parts.push(format!("UID {n}").into_bytes());
            }
            if items.contains("FLAGS") {
                parts.push(b"FLAGS (\\Seen)".to_vec());
            }
            if items.contains("RFC822.SIZE") {
                parts.push(format!("RFC822.SIZE {}", message.len()).into_bytes());
            }
            let section = if items.contains("HEADER.FIELDS") {
                let fields = header_fields(message, &items);
                Some(("BODY[HEADER.FIELDS (MESSAGE-ID)]", fields))
            } else if items.contains("HEADER") {
                Some(("BODY[HEADER]", header_of(message).to_vec()))
            } else if body {
                Some(("BODY[]", message.clone()))
            } else {
                None
            };
            if let Some((name, data)) = section {
                let mut part = format!("{name} {{{}}}\r\n", data.len()).into_bytes();
                part.extend(data);
                parts.push(part);
            }
            let mut out = format!("* {n} FETCH (").into_bytes();
            out.extend(parts.join(&b' '));
            out.extend_from_slice(b")\r\n");
            self.send(&out)?;
        }
        self.reply(tag, &format!("OK {command} completed"))
    }

    fn append(&mut self, tag: &str, args: &[Token]) -> std::io::Result<bool> {
        let folder = args.first().map(Token::text).unwrap_or_default();
        let folder = if folder.eq_ignore_ascii_case("inbox") {
            "INBOX".to_owned()
        } else {
            folder
        };
        let message = args
            .iter()
            .rev()
            .find_map(|t| match t {
                Token::Literal(bytes) => Some(bytes.clone()),
                Token::Text(_) => None,
            })
            .unwrap_or_default();
        let id = message_id(&message).unwrap_or_default();
        let marker = body_marker(&message).unwrap_or_default();
        // The optional flag list, such as `(\Seen \Flagged)`, after the folder.
        let flags = args
            .iter()
            .skip(1)
            .find_map(|t| match t {
                Token::Text(text) if text.starts_with('(') => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "()".to_owned());
        let named = format!(
            "{folder} id={id} marker={marker} bytes={} flags={flags}",
            message.len()
        );
        let fault = match &self.config.imap {
            Imap::ReadOnly => {
                self.log("APPEND", named, true);
                return self.reply(tag, "NO [CANNOT] DLPH-D39 is read-only");
            }
            Imap::Writable(fault) => fault.clone(),
        };
        let mut shared = lock(&self.shared);
        if let Some(hold) = self.config.hold.as_ref().filter(|h| h.folder == folder) {
            if !shared.released && shared.kept() >= hold.at {
                shared.log.push(super::Logged {
                    protocol: "IMAP",
                    command: "APPEND".into(),
                    detail: format!("{named} -> held"),
                    refused: false,
                });
                shared.holding += 1;
                let signal = shared.signal.clone();
                signal.notify_all();
                shared = signal
                    .wait_while(shared, |s| !s.released)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                shared.holding -= 1;
            }
        }
        let Some(held) = shared.folders.get(&folder).map(Vec::len) else {
            drop(shared);
            self.log("APPEND", format!("{named} -> TRYCREATE"), false);
            return self.reply(tag, "NO [TRYCREATE] No such mailbox");
        };
        match fault {
            Some(Fault::Drop { folder: at, after })
                if at == folder && held >= after && !shared.dropped_append =>
            {
                shared.dropped_append = true;
                drop(shared);
                self.log("APPEND", format!("{named} -> dropped"), false);
                let _ = self.writer.shutdown(Shutdown::Both);
                Ok(false)
            }
            Some(Fault::Refuse { folder: at }) if at == folder => {
                drop(shared);
                self.log("APPEND", format!("{named} -> NO"), false);
                self.reply(tag, "NO DLPH-D32 refuses this folder")
            }
            Some(Fault::RefuseOne { message_id }) if message_id == id => {
                drop(shared);
                self.log("APPEND", format!("{named} -> NO [LIMIT]"), false);
                self.reply(tag, "NO [LIMIT] DLPH-D32 refuses this message")
            }
            Some(Fault::Lose { message_id }) if message_id == id => {
                drop(shared);
                self.log("APPEND", format!("{named} -> OK, lost"), false);
                self.reply(tag, "OK APPEND completed")
            }
            _ => {
                let mail = shared.folders.entry(folder).or_default();
                mail.push(message);
                let uid = mail.len();
                drop(shared);
                self.log("APPEND", format!("{named} -> OK"), false);
                self.reply(tag, &format!("OK [APPENDUID 1 {uid}] APPEND completed"))
            }
        }
    }
}

/// The header lines a `HEADER.FIELDS (...)` fetch names, then a blank line.
fn header_fields(message: &[u8], items: &str) -> Vec<u8> {
    let names: Vec<String> = items
        .split_once("HEADER.FIELDS")
        .and_then(|(_, rest)| {
            rest.split_once('(')?
                .1
                .split_once(')')
                .map(|(list, _)| list.to_owned())
        })
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect();
    let header = String::from_utf8_lossy(header_of(message)).into_owned();
    let mut out = String::new();
    let mut keep = false;
    for line in header.lines() {
        if line.starts_with([' ', '\t']) {
            if keep {
                out.push_str(line);
                out.push_str("\r\n");
            }
            continue;
        }
        keep = line
            .split_once(':')
            .is_some_and(|(name, _)| names.contains(&name.trim().to_ascii_lowercase()));
        if keep {
            out.push_str(line);
            out.push_str("\r\n");
        }
    }
    out.push_str("\r\n");
    out.into_bytes()
}
