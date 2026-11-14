use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

use super::*;

const USER: &str = "mara.lindqvist@newmail.example.net";
const PASSWORD: &str = "DLPH-D39-CANARY-NEWPW-1";
const MESSAGE: &[u8] = b"Message-ID: <m1@example.net>\r\nSubject: hi\r\n\r\nDLPH-D39-MSG-1\r\n";

/// A bare line client: send, then read through the tagged reply.
struct Client {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
}

impl Client {
    fn open(port: u16) -> Self {
        let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let mut client = Self {
            reader: BufReader::new(stream.try_clone().unwrap()),
            writer: stream,
        };
        client.line();
        client
    }

    fn line(&mut self) -> String {
        let mut line = String::new();
        self.reader.read_line(&mut line).unwrap();
        line
    }

    fn say(&mut self, text: &str) {
        self.writer
            .write_all(format!("{text}\r\n").as_bytes())
            .unwrap();
    }

    /// Send a tagged command and return every line through its tagged reply.
    fn ask(&mut self, text: &str) -> String {
        self.say(&format!("a {text}"));
        let mut all = String::new();
        loop {
            let line = self.line();
            all.push_str(&line);
            if line.starts_with("a ") || line.is_empty() {
                return all;
            }
        }
    }

    fn append(&mut self, folder: &str) -> String {
        self.say(&format!(
            "a APPEND \"{folder}\" (\\Seen) {{{}}}",
            MESSAGE.len()
        ));
        assert!(self.line().starts_with('+'));
        self.writer.write_all(MESSAGE).unwrap();
        self.writer.write_all(b"\r\n").unwrap();
        self.line()
    }
}

#[test]
fn the_read_only_side_refuses_and_logs_every_write() {
    let mut config = Config::new(USER, PASSWORD, Imap::ReadOnly);
    config.inbox = vec![MESSAGE.to_vec()];
    let server = MailboxStandIn::start(config).unwrap();
    let mut imap = Client::open(server.imap_port);
    assert!(imap.ask("LOGIN wrong@example.net x").contains("a NO"));
    assert!(imap
        .ask(&format!("LOGIN {USER} {PASSWORD}"))
        .contains("a OK"));
    assert!(imap.ask("EXAMINE INBOX").contains("* 1 EXISTS"));
    let fetched = imap.ask("FETCH 1:* BODY.PEEK[HEADER]");
    assert!(fetched.contains("BODY[HEADER]") && fetched.contains("<m1@example.net>"));
    assert!(!fetched.contains("DLPH-D39-MSG-1"), "headers only");
    assert!(imap.append("INBOX").starts_with("a NO"));
    assert!(imap.ask("STORE 1 +FLAGS (\\Deleted)").contains("a NO"));
    assert!(imap.ask("CREATE Archive").contains("a NO"));
    assert!(imap.ask("EXPUNGE").contains("a NO"));
    assert_eq!(server.folder("INBOX"), vec![MESSAGE.to_vec()]);
    let log = server.log();
    let refused: Vec<_> = log
        .iter()
        .filter(|l| l.refused)
        .map(|l| l.command.as_str())
        .collect();
    assert_eq!(
        refused,
        ["APPEND", "STORE", "CREATE", "EXPUNGE"],
        "R-GM-133"
    );
    assert!(log.iter().all(|l| !l.detail.contains(PASSWORD)), "R-GM-25");
}

#[test]
fn the_writable_side_keeps_appends_and_plays_its_faults() {
    // R-GM-61
    let fault = Fault::RefuseOne {
        message_id: "m1@example.net".into(),
    };
    let server =
        MailboxStandIn::start(Config::new(USER, PASSWORD, Imap::Writable(Some(fault)))).unwrap();
    let mut imap = Client::open(server.imap_port);
    imap.ask(&format!("LOGIN \"{USER}\" \"{PASSWORD}\""));
    assert!(imap.ask("LIST \"\" \"*\"").contains("\\Junk"));
    assert!(imap.ask("CREATE \"Travel\"").contains("a OK"));
    assert!(imap.append("Travel").contains("NO [LIMIT]"), "R-GM-152");
    assert!(server.folder("Travel").is_empty());
    let appended = server
        .log()
        .into_iter()
        .find(|l| l.command == "APPEND")
        .unwrap();
    assert!(appended
        .detail
        .contains("id=m1@example.net marker=DLPH-D39-MSG-1"));

    let drop = Fault::Drop {
        folder: "INBOX".into(),
        after: 1,
    };
    let server =
        MailboxStandIn::start(Config::new(USER, PASSWORD, Imap::Writable(Some(drop)))).unwrap();
    let mut imap = Client::open(server.imap_port);
    imap.ask(&format!("LOGIN {USER} {PASSWORD}"));
    assert!(imap.append("INBOX").contains("a OK"));
    assert_eq!(
        imap.append("INBOX"),
        "",
        "R-GM-116: the second APPEND drops"
    );
    let mut again = Client::open(server.imap_port);
    again.ask(&format!("LOGIN {USER} {PASSWORD}"));
    assert!(again.append("INBOX").contains("a OK"), "once only");
    assert_eq!(server.folder_counts()["INBOX"], 2);
}

#[test]
fn smtp_answers_each_recipient_as_scripted_and_logs_the_message_whole() {
    let mut config = Config::new(USER, PASSWORD, Imap::ReadOnly);
    config.smtp = Smtp::Mixed(vec![(
        "c4@example.org".into(),
        vec!["451 4.3.0 Try later", "250 2.1.5 OK"],
    )]);
    let server = MailboxStandIn::start(config).unwrap();
    let mut smtp = Client::open(server.smtp_port);
    let say = |client: &mut Client, text: &str| {
        client.say(text);
        let mut last = client.line();
        while last.as_bytes().get(3) == Some(&b'-') {
            last = client.line();
        }
        last
    };
    assert!(say(&mut smtp, "EHLO client").starts_with("250 "));
    assert!(say(&mut smtp, "MAIL FROM:<a@example.net>").starts_with("530"));
    let token = base64_encode(format!("\0{USER}\0{PASSWORD}").as_bytes());
    assert!(say(&mut smtp, &format!("AUTH PLAIN {token}")).starts_with("235"));
    assert!(say(&mut smtp, &format!("MAIL FROM:<{USER}>")).starts_with("250"));
    assert!(say(&mut smtp, "RCPT TO:<C4@example.org>").starts_with("451"));
    assert!(say(&mut smtp, "RCPT TO:<c4@example.org>").starts_with("250"));
    assert!(say(&mut smtp, "DATA").starts_with("354"));
    smtp.say("Subject: x\r\n\r\n..alone\r\nFrom here");
    assert!(say(&mut smtp, ".").starts_with("250"));
    let data = server
        .log()
        .into_iter()
        .find(|l| l.command == "DATA")
        .unwrap();
    assert!(
        data.detail.contains(".alone\r\nFrom here"),
        "dot-stuffing undone"
    );
    assert!(data
        .detail
        .starts_with(&format!("from {USER} to c4@example.org")));
}

#[test]
fn hold_keeps_the_append_unanswered_and_unkept_until_released() {
    let mut config = Config::new(USER, PASSWORD, Imap::Writable(None));
    config.hold = Some(Hold {
        folder: "Archive".into(),
        at: 2,
    });
    let server = MailboxStandIn::start(config).unwrap();
    let mut imap = Client::open(server.imap_port);
    imap.ask(&format!("LOGIN {USER} {PASSWORD}"));
    // Below the share, the held folder is answered at once.
    assert!(imap.append("Archive").starts_with("a OK"));
    assert!(imap.append("INBOX").starts_with("a OK"));
    assert!(!server.wait_held(Duration::from_millis(50)));
    let held = std::thread::spawn(move || {
        let reply = imap.append("Archive");
        (imap, reply)
    });
    assert!(
        server.wait_held(Duration::from_secs(10)),
        "the third APPEND is held"
    );
    assert_eq!(
        server.folder("Archive").len(),
        1,
        "nothing kept that is not answered"
    );
    assert!(server.log().last().unwrap().detail.ends_with("-> held"));
    server.release();
    let (mut imap, reply) = held.join().unwrap();
    assert!(reply.starts_with("a OK"));
    assert_eq!(server.folder("Archive").len(), 2);
    // Released, it holds no more.
    assert!(imap.append("Archive").starts_with("a OK"));
}

/// Standard base64 with padding, for the AUTH PLAIN token.
fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().fold(0u32, |n, b| (n << 8) | *b as u32) << (8 * (3 - chunk.len()));
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                ALPHABET[(n >> (18 - 6 * i)) as usize & 63] as char
            } else {
                '='
            });
        }
    }
    out
}
