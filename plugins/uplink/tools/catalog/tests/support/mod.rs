//! A synthetic checkout and a local page server. No test reaches the network.
#![allow(dead_code)]

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;

use freeorbit_catalog::pages::{HttpPages, PageAnswer, Pages};
use freeorbit_catalog::repo::Repo;
use freeorbit_catalog::state::create;
use serde_json::{json, Value};
use tempfile::TempDir;

pub const TODAY: &str = "2026-11-03";

pub const LUMEN: &str = r#"# Work. Matched on the sender domain.

id = "lumen"
name = "Lumen"
category = "work"
domains = ["lumen.test"]
checked = "2026-10-01"

[[source]]
label = "Lumen Help"
address = "https://help.lumen.test/email"

[[section]]
heading = "Change your email"
steps = ["Open Settings.", "Change the email."]
"#;

/// What the server answers on a path.
#[derive(Clone)]
pub enum Route {
    Page(u16, String),
    Redirect(String),
}

/// A plain http server on this computer.
pub struct PageServer {
    pub port: u16,
    routes: Arc<Mutex<HashMap<String, Route>>>,
    hits: Arc<Mutex<Vec<String>>>,
}

impl PageServer {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let routes: Arc<Mutex<HashMap<String, Route>>> = Arc::default();
        let hits: Arc<Mutex<Vec<String>>> = Arc::default();
        let (shared_routes, shared_hits) = (routes.clone(), hits.clone());
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut seen = Vec::new();
                let mut chunk = [0u8; 1024];
                while !seen.windows(4).any(|end| end == b"\r\n\r\n") {
                    match stream.read(&mut chunk) {
                        Ok(0) | Err(_) => break,
                        Ok(count) => seen.extend_from_slice(&chunk[..count]),
                    }
                }
                let head = String::from_utf8_lossy(&seen);
                let path = head.split_whitespace().nth(1).unwrap_or("/").to_owned();
                shared_hits.lock().unwrap().push(path.clone());
                let route = shared_routes.lock().unwrap().get(&path).cloned();
                let reply = match route {
                    Some(Route::Page(status, body)) => format!(
                        "HTTP/1.1 {status} Page\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    ),
                    Some(Route::Redirect(to)) => format!(
                        "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    ),
                    None => "HTTP/1.1 404 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .to_owned(),
                };
                let _ = stream.write_all(reply.as_bytes());
            }
        });
        Self { port, routes, hits }
    }

    pub fn route(&self, path: &str, route: Route) {
        self.routes.lock().unwrap().insert(path.to_owned(), route);
    }

    pub fn page(&self, path: &str, body: &str) {
        self.route(path, Route::Page(200, body.to_owned()));
    }

    pub fn hits(&self, path: &str) -> usize {
        let hits = self.hits.lock().unwrap();
        hits.iter().filter(|hit| *hit == path).count()
    }

    pub fn address(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    /// The real reader, with `https://host/path` sent to `/host/path` here.
    pub fn pages(&self) -> LocalPages<'_> {
        LocalPages { server: self }
    }
}

/// Serves the public addresses a guide must use from the local server.
pub struct LocalPages<'a> {
    server: &'a PageServer,
}

impl Pages for LocalPages<'_> {
    fn fetch(&self, address: &str) -> PageAnswer {
        let path = address.strip_prefix("https://").unwrap();
        HttpPages::default().fetch(&self.server.address(&format!("/{path}")))
    }
}

/// A checkout with a guide and three services that have none.
pub struct TestRepo {
    _folder: TempDir,
    pub root: PathBuf,
    pub repo: Repo,
}

impl TestRepo {
    pub fn new() -> Self {
        let test = Self::empty();
        test.service("lumen", LUMEN);
        for id in ["harbor", "quill", "tally"] {
            test.service(id, &bare_service(id));
        }
        create(&test.repo).unwrap();
        test
    }

    pub fn empty() -> Self {
        let folder = TempDir::new().unwrap();
        let root = folder.path().to_owned();
        fs::create_dir_all(root.join("plugins/uplink/data/services")).unwrap();
        let repo = Repo::at(&root);
        Self {
            _folder: folder,
            root,
            repo,
        }
    }

    pub fn service(&self, id: &str, text: &str) {
        fs::write(self.repo.service_file(id), text).unwrap();
    }

    pub fn respond(&self, id: &str, response: &Value) {
        fs::write(self.repo.response_file(id), response.to_string()).unwrap();
    }

    /// Every file under the root and its bytes.
    pub fn files(&self) -> BTreeMap<String, Vec<u8>> {
        let mut files = BTreeMap::new();
        collect(&self.root, &self.root, &mut files);
        files
    }
}

fn collect(root: &Path, folder: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(root, &path, files);
        } else {
            let name = path.strip_prefix(root).unwrap().display().to_string();
            files.insert(name, fs::read(&path).unwrap());
        }
    }
}

/// The paths added, removed, or changed between two snapshots.
pub fn changed(
    before: &BTreeMap<String, Vec<u8>>,
    after: &BTreeMap<String, Vec<u8>>,
) -> Vec<String> {
    let mut names: Vec<String> = before.keys().chain(after.keys()).cloned().collect();
    names.sort();
    names.dedup();
    names.retain(|name| before.get(name) != after.get(name));
    names
}

pub fn bare_service(id: &str) -> String {
    format!("id = \"{id}\"\nname = \"{id}\"\ncategory = \"work\"\ndomains = [\"{id}.test\"]\n")
}

/// A response that passes every check, for a service with these pages up.
pub fn good_response(id: &str) -> Value {
    json!({
        "id": id,
        "sections": [{
            "heading": "Change your email",
            "steps": ["Open Settings.", "Change the email."],
            "links": [{ "label": "Settings", "address": format!("https://help.{id}.test/settings") }]
        }],
        "sources": [{ "label": "Help", "address": format!("https://help.{id}.test/email") }],
        "sign_in_email": "covered",
        "suggested": "change-email",
        "help": format!("https://help.{id}.test/"),
        "other_tasks": [
            {
                "task": "other-emails",
                "coverage": "covered",
                "sections": [{ "heading": "Alert addresses", "steps": ["Open Alerts.", "Change each address."] }],
                "sources": [{ "label": "Alerts help", "address": format!("https://help.{id}.test/alerts") }]
            },
            { "task": "unsubscribe", "coverage": "not-in-sources" },
            { "task": "delete-account", "coverage": "not-in-sources" }
        ]
    })
}

/// Serve the pages `good_response` cites.
pub fn serve_guide_pages(server: &PageServer, id: &str) {
    server.page(&format!("/help.{id}.test/settings"), "<p>Settings</p>");
    server.page(&format!("/help.{id}.test/alerts"), "<p>Alerts</p>");
    server.page(&format!("/help.{id}.test/"), "<p>Help</p>");
    server.page(
        &format!("/help.{id}.test/email"),
        "<p>Change your email</p>",
    );
}
