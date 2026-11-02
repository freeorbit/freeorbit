//! What the screens hold and what each key does, with no terminal, so tests
//! drive it with fixed keys. Work runs through `work`, so a slow step can show
//! that it has started.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};

use crate::accept::accept;
use crate::apply::{apply, Failure};
use crate::check::check;
use crate::cli::Report;
use crate::dates::today;
use crate::draft::DraftRecord;
use crate::error::Result;
use crate::flag::flag;
use crate::model_step::{run_batch, ModelReport, ModelStep};
use crate::pages::Pages;
use crate::plan::{plan, PlanOptions};
use crate::repo::{remove_file, Repo};
use crate::scan::{read_candidates, scan_file, write_candidates, Candidate};
use crate::status::{status, ServiceState, StatusRow};

use super::guide::{readable, NO_GUIDE};
use super::scroll::{Move, Scroll};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Services,
    Candidates,
    Run,
    Review,
}

/// In the order a run goes, so the tabs read as its steps.
pub const SCREENS: [(Screen, &str); 4] = [
    (Screen::Candidates, "1 Scan mail"),
    (Screen::Services, "2 Choose services"),
    (Screen::Run, "3 Run"),
    (Screen::Review, "4 Review"),
];

/// Services in the order a person works through them.
pub const GROUPS: [(ServiceState, &str); 4] = [
    (ServiceState::Draft, "Drafts to review"),
    (ServiceState::Missing, "No guide yet"),
    (ServiceState::Outdated, "Outdated"),
    (ServiceState::Current, "Current"),
];

/// What a page key moves in a list.
const PAGE: usize = 10;
/// Lines of text a notch of the wheel moves.
const WHEEL: usize = 3;
/// A rough guide from the first real batches.
pub const COST_PER_SERVICE: f64 = 0.08;

/// What a file picker can read.
const MAIL_FILES: [&str; 4] = [".zip", ".tgz", ".tar.gz", ".mbox"];

/// A folder being browsed for a file to scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picker {
    pub folder: PathBuf,
    /// Folders first, each ending in `/`, and then the files that can be read.
    pub entries: Vec<String>,
    pub cursor: usize,
}

impl Picker {
    pub fn open(folder: PathBuf) -> Self {
        let mut folders = Vec::new();
        let mut files = Vec::new();
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            if entry.path().is_dir() {
                folders.push(format!("{name}/"));
            } else if MAIL_FILES
                .iter()
                .any(|ending| name.to_lowercase().ends_with(ending))
            {
                files.push(name);
            }
        }
        folders.sort();
        files.sort();
        folders.append(&mut files);
        Self {
            folder,
            entries: folders,
            cursor: 0,
        }
    }

    fn up(&self) -> Option<Self> {
        self.folder
            .parent()
            .map(|parent| Self::open(parent.to_path_buf()))
    }
}

/// Where the picker starts: Downloads if there is one, else the home folder.
fn start_folder() -> PathBuf {
    let home = std::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from);
    let downloads = home.join("Downloads");
    if downloads.is_dir() {
        downloads
    } else {
        home
    }
}

/// What a line of typing is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Typing {
    FlagReason(String),
    Filter,
}

/// Work that waits for the next pass, so the screen can say it has begun.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Work {
    Check,
    Plan,
    Model,
    Apply,
    Accept(Vec<String>),
}

/// A page that covers the screen's body until it is closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Help,
    Log,
}

/// The part of Review that the keys move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Drafts,
    Draft,
    Current,
}

/// Where the last drawing put things, for the mouse.
#[derive(Debug, Clone, Copy, Default)]
pub struct Places {
    pub tabs: Rect,
    pub log: Rect,
    pub drafts: Rect,
    pub draft: Rect,
    pub current: Rect,
}

pub struct App<'a> {
    repo: Repo,
    pages: &'a dyn Pages,
    model: &'a dyn ModelStep,
    pub screen: Screen,
    pub services: Vec<StatusRow>,
    pub candidates: Vec<Candidate>,
    pub cursor: usize,
    /// The services ticked to run. With none, a plan takes all that need it.
    pub chosen: Vec<String>,
    /// The batches the last plan left, for the model step.
    pub batches: Vec<Vec<String>>,
    pub typing: Option<(Typing, String)>,
    pub picker: Option<Picker>,
    /// Words a row must hold to show, on Scan mail and Choose services.
    pub filter: String,
    pub page: Option<Page>,
    pub pane: Pane,
    pub draft_scroll: Scroll,
    pub current_scroll: Scroll,
    pub run_scroll: Scroll,
    pub page_scroll: Scroll,
    pub log_scroll: Scroll,
    pub places: Cell<Places>,
    /// What the last apply refused, shown on each service's row.
    pub failed: Vec<Failure>,
    /// A response waiting for apply, for each id.
    pub waiting: Vec<String>,
    /// The action waiting for a yes.
    confirm: Option<Vec<String>>,
    pub log: Vec<String>,
    pub quit: bool,
    work: Option<Work>,
}

impl<'a> App<'a> {
    pub fn new(repo: Repo, pages: &'a dyn Pages, model: &'a dyn ModelStep) -> Self {
        let mut app = Self {
            repo,
            pages,
            model,
            screen: Screen::Services,
            services: Vec::new(),
            candidates: Vec::new(),
            cursor: 0,
            chosen: Vec::new(),
            batches: Vec::new(),
            typing: None,
            picker: None,
            filter: String::new(),
            page: None,
            pane: Pane::Drafts,
            draft_scroll: Scroll::default(),
            current_scroll: Scroll::default(),
            run_scroll: Scroll::default(),
            page_scroll: Scroll::default(),
            log_scroll: Scroll::default(),
            places: Cell::default(),
            failed: Vec::new(),
            waiting: Vec::new(),
            confirm: None,
            log: Vec::new(),
            quit: false,
            work: None,
        };
        app.refresh();
        app
    }

    fn refresh(&mut self) {
        let report = status(&self.repo, &today());
        self.note_failure(report.as_ref().err());
        self.services = report.map(|report| report.services).unwrap_or_default();
        self.services
            .sort_by_key(|row| GROUPS.iter().position(|(state, _)| *state == row.state));
        let list = read_candidates(&self.repo.candidates_file());
        self.note_failure(list.as_ref().err());
        self.candidates = list.unwrap_or_default();
        self.waiting = self
            .repo
            .response_ids()
            .map(|ids| ids.into_iter().collect())
            .unwrap_or_default();
        let open: Vec<String> = self
            .services
            .iter()
            .filter(|row| matches!(row.state, ServiceState::Missing | ServiceState::Outdated))
            .map(|row| row.id.clone())
            .collect();
        self.chosen.retain(|id| open.contains(id));
        self.reset_guides();
        self.cursor = self.cursor.min(self.rows().saturating_sub(1));
    }

    fn reset_guides(&self) {
        self.draft_scroll.reset();
        self.current_scroll.reset();
    }

    fn matches(&self, words: &str) -> bool {
        words.to_lowercase().contains(&self.filter.to_lowercase())
    }

    /// The services that show now, by their place in `services`.
    pub fn shown_services(&self) -> Vec<usize> {
        let rows = self.services.iter().enumerate();
        rows.filter(|(_, row)| self.matches(&row.id))
            .map(|(at, _)| at)
            .collect()
    }

    /// The candidates that show now, by their place in `candidates`.
    pub fn shown_candidates(&self) -> Vec<usize> {
        let rows = self.candidates.iter().enumerate();
        rows.filter(|(_, item)| self.matches(&format!("{} {}", item.name, item.domains.join(" "))))
            .map(|(at, _)| at)
            .collect()
    }

    /// The question waiting for y or n.
    pub fn question(&self) -> Option<String> {
        self.confirm
            .as_ref()
            .map(|ids| format!("Accept all {} drafts? y or n", ids.len()))
    }

    fn note_failure(&mut self, err: Option<&crate::error::CatalogError>) {
        if let Some(err) = err {
            self.say(&err.to_string());
        }
    }

    /// Add to the log, a line for each line.
    fn say(&mut self, text: &str) {
        self.log.extend(text.lines().map(str::to_owned));
        self.log_scroll.follow_end();
    }

    /// What to do next, from where things stand.
    pub fn next_step(&self) -> &'static str {
        if self.work.is_some() {
            "Working…"
        } else if !self.failed.is_empty() {
            "Next: a response failed. Step 2 shows why, and x there asks the model again."
        } else if !self.drafts().is_empty() {
            "Next: step 4, read the drafts on Review, and accept what is right."
        } else if !self.batches.is_empty() {
            "Next: step 3, press m to ask the model."
        } else if self.repo.response_ids().is_ok_and(|ids| !ids.is_empty()) {
            "Next: step 3, press a to check what came back."
        } else if self
            .services
            .iter()
            .any(|row| row.state != ServiceState::Current)
        {
            "Next: step 2 to choose services, or step 3 and press p for all that need a guide."
        } else {
            "Every guide is current. Step 3, press c to check the pages."
        }
    }

    /// The services with a draft, for the Review screen.
    pub fn drafts(&self) -> Vec<&StatusRow> {
        self.services
            .iter()
            .filter(|row| row.state == ServiceState::Draft)
            .collect()
    }

    fn draft_id(&self) -> Option<&str> {
        self.drafts().get(self.cursor).map(|row| row.id.as_str())
    }

    /// The draft under the cursor, as a person reads it, with the model's notes.
    pub fn draft_text(&self) -> String {
        let Some(id) = self.draft_id() else {
            return "No drafts are waiting.".to_owned();
        };
        let Ok(text) = fs::read_to_string(self.repo.draft_file(id)) else {
            return "This draft could not be read.".to_owned();
        };
        let mut out = readable(id, &text);
        if let Ok(record) = DraftRecord::read(&self.repo, id) {
            if !record.notes.is_empty() {
                out.push_str(&format!("\nThe model's notes\n{}\n", record.notes));
            }
        }
        out
    }

    /// The guide the draft would replace.
    pub fn current_text(&self) -> String {
        let Some(id) = self.draft_id() else {
            return String::new();
        };
        match fs::read_to_string(self.repo.service_file(id)) {
            Ok(text) => readable(id, &text),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => NO_GUIDE.to_owned(),
            Err(_) => "This guide could not be read.".to_owned(),
        }
    }

    /// True when the draft has a guide to read beside it.
    pub fn has_guide(&self) -> bool {
        self.draft_id().is_some() && self.current_text() != NO_GUIDE
    }

    /// What a service's row says beyond its id.
    pub fn service_note(&self, row: &StatusRow) -> String {
        if let Some(failed) = self.failed.iter().find(|failed| failed.id == row.id) {
            return format!("failed: {}", failed.reason);
        }
        if self.waiting.contains(&row.id) {
            return "answered, waiting for Apply".to_owned();
        }
        row.reasons.join("; ")
    }

    /// The whole of the row under the cursor, which a long row cannot show.
    pub fn detail(&self) -> String {
        match self.screen {
            Screen::Services => self
                .shown_services()
                .get(self.cursor)
                .map(|at| &self.services[*at])
                .map_or_else(String::new, |row| {
                    format!("{}: {}", row.id, self.service_note(row))
                }),
            Screen::Candidates => self
                .shown_candidates()
                .get(self.cursor)
                .map(|at| &self.candidates[*at])
                .map_or_else(String::new, |item| {
                    format!(
                        "{}, {} messages: {}",
                        item.name,
                        item.messages,
                        item.domains.join(", ")
                    )
                }),
            Screen::Run | Screen::Review => String::new(),
        }
    }

    fn rows(&self) -> usize {
        match self.screen {
            Screen::Services => self.shown_services().len(),
            Screen::Candidates => self.shown_candidates().len(),
            Screen::Run => 0,
            Screen::Review => self.drafts().len(),
        }
    }

    pub fn has_work(&self) -> bool {
        self.work.is_some()
    }

    /// Do what a key asked for, and report it in the log.
    pub fn work(&mut self) {
        let Some(work) = self.work.take() else {
            return;
        };
        let day = today();
        let line = match work {
            Work::Check => said(check(&self.repo, self.pages, &day)),
            Work::Plan => self.plan(&day),
            Work::Model => self.run_model(),
            Work::Apply => self.apply(&day),
            Work::Accept(ids) => said(accept(&self.repo, &ids, &day)),
        };
        self.say(&line);
        self.refresh();
    }

    fn plan(&mut self, day: &str) -> String {
        let options = PlanOptions {
            only: self.chosen.clone(),
            ..PlanOptions::default()
        };
        match plan(&self.repo, &options, day) {
            Ok(report) => {
                self.batches = report.batches.clone();
                report.plain()
            }
            Err(err) => err.to_string(),
        }
    }

    fn apply(&mut self, day: &str) -> String {
        match apply(&self.repo, self.pages, day) {
            Ok(report) => {
                let waiting = &self.waiting;
                self.failed.retain(|failure| !waiting.contains(&failure.id));
                self.failed.extend(report.failed.iter().cloned());
                report.plain()
            }
            Err(err) => err.to_string(),
        }
    }

    /// One batch a pass, so the screen shows each as it goes.
    fn run_model(&mut self) -> String {
        if self.batches.is_empty() {
            return "No batches wait. Plan first.".to_owned();
        }
        let batch = self.batches.remove(0);
        let mut report = ModelReport::default();
        if let Err(err) = run_batch(&self.repo, &batch, self.model, &mut report) {
            self.batches.clear();
            return format!("{}{err}", report.plain());
        }
        self.failed
            .retain(|failure| !report.answered.contains(&failure.id));
        self.failed.extend(report.failed.iter().cloned());
        let mut line = report.plain();
        if !self.batches.is_empty() {
            self.work = Some(Work::Model);
            line.push_str(&format!("\n{} batches left.", self.batches.len()));
        }
        line
    }

    /// Answer one key.
    pub fn key(&mut self, key: KeyCode) {
        if self.typing.is_some() {
            return self.typing_key(key);
        }
        if self.picker.is_some() {
            return self.picker_key(key);
        }
        if let Some(ids) = self.confirm.take() {
            if key == KeyCode::Char('y') {
                self.work = Some(Work::Accept(ids));
            }
            return;
        }
        if self.page.is_some() {
            return self.page_key(key);
        }
        match key {
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Tab => self.move_screen(1),
            KeyCode::BackTab => self.move_screen(SCREENS.len() - 1),
            KeyCode::Char(digit @ '1'..='4') => {
                let at = usize::from(digit as u8 - b'1');
                self.go(SCREENS[at].0);
            }
            KeyCode::Char('?') => self.open_page(Page::Help),
            KeyCode::Char('l') => self.open_page(Page::Log),
            KeyCode::Char('/') if matches!(self.screen, Screen::Services | Screen::Candidates) => {
                self.typing = Some((Typing::Filter, String::new()));
            }
            KeyCode::Esc if self.pane != Pane::Drafts => self.pane = Pane::Drafts,
            KeyCode::Esc if !self.filter.is_empty() => {
                self.filter.clear();
                self.cursor = 0;
            }
            other => match Move::from_key(other) {
                Some(step) => self.travel(step),
                None => self.screen_key(other),
            },
        }
    }

    /// Answer the mouse. The wheel moves what it is over.
    pub fn mouse(&mut self, event: MouseEvent) {
        if self.typing.is_some() || self.confirm.is_some() {
            return;
        }
        let at = Position::new(event.column, event.row);
        match event.kind {
            MouseEventKind::ScrollUp => self.wheel(Move::Up, at),
            MouseEventKind::ScrollDown => self.wheel(Move::Down, at),
            MouseEventKind::Down(MouseButton::Left) => self.click(at),
            _ => {}
        }
    }

    fn wheel(&mut self, step: Move, at: Position) {
        let places = self.places.get();
        let notch = |scroll: &Scroll| (0..WHEEL).for_each(|_| scroll.go(step));
        if self.picker.is_some() {
            self.picker_key(if step == Move::Up {
                KeyCode::Up
            } else {
                KeyCode::Down
            });
        } else if self.page.is_some() {
            notch(&self.page_scroll);
        } else if places.log.contains(at) {
            notch(&self.log_scroll);
        } else if self.screen == Screen::Review && places.draft.contains(at) {
            notch(&self.draft_scroll);
        } else if self.screen == Screen::Review && places.current.contains(at) {
            notch(&self.current_scroll);
        } else if self.screen == Screen::Review {
            self.move_cursor(step);
        } else if self.screen == Screen::Run {
            notch(&self.run_scroll);
        } else {
            self.move_cursor(step);
        }
    }

    fn click(&mut self, at: Position) {
        if self.picker.is_some() || self.page.is_some() {
            return;
        }
        let places = self.places.get();
        if places.tabs.contains(at) {
            let mut left = places.tabs.x + 1;
            for (screen, title) in SCREENS {
                let right = left + 2 + title.chars().count() as u16;
                if (left..right).contains(&at.x) {
                    self.go(screen);
                }
                left = right + 1;
            }
        } else if places.log.contains(at) {
            self.open_page(Page::Log);
        } else if self.screen == Screen::Review {
            for (place, pane) in [
                (places.drafts, Pane::Drafts),
                (places.draft, Pane::Draft),
                (places.current, Pane::Current),
            ] {
                if place.contains(at) {
                    self.pane = pane;
                }
            }
        }
    }

    fn open_page(&mut self, page: Page) {
        self.page = Some(page);
        match page {
            Page::Help => self.page_scroll.reset(),
            Page::Log => self.page_scroll.follow_end(),
        }
    }

    fn page_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q' | '?' | 'l') => self.page = None,
            other => {
                if let Some(step) = Move::from_key(other) {
                    self.page_scroll.go(step);
                }
            }
        }
    }

    /// Move the part of the screen that the keys hold.
    fn travel(&mut self, step: Move) {
        match (self.screen, self.pane, step) {
            (Screen::Run, _, _) => self.run_scroll.go(step),
            (Screen::Review, Pane::Drafts, Move::PageUp | Move::PageDown)
            | (Screen::Review, Pane::Draft, _) => self.draft_scroll.go(step),
            (Screen::Review, Pane::Current, _) => self.current_scroll.go(step),
            _ => self.move_cursor(step),
        }
    }

    fn move_cursor(&mut self, step: Move) {
        let row = match step {
            Move::Up => self.cursor.saturating_sub(1),
            Move::Down => self.cursor + 1,
            Move::PageUp => self.cursor.saturating_sub(PAGE),
            Move::PageDown => self.cursor + PAGE,
            Move::Home => 0,
            Move::End => usize::MAX,
        };
        let row = row.min(self.rows().saturating_sub(1));
        if row != self.cursor {
            self.cursor = row;
            self.reset_guides();
        }
    }

    /// Go to the next pane on Review, leaving out one with nothing to read.
    fn move_pane(&mut self, forward: bool) {
        if self.drafts().is_empty() {
            return;
        }
        self.pane = match (self.pane, forward) {
            (Pane::Drafts, true) => Pane::Draft,
            (Pane::Draft, true) if self.has_guide() => Pane::Current,
            (Pane::Draft | Pane::Current, true) => self.pane,
            (Pane::Current, false) => Pane::Draft,
            (Pane::Draft | Pane::Drafts, false) => Pane::Drafts,
        };
    }

    fn move_screen(&mut self, by: usize) {
        let at = SCREENS
            .iter()
            .position(|(screen, _)| *screen == self.screen);
        self.go(SCREENS[(at.unwrap_or(0) + by) % SCREENS.len()].0);
    }

    fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.filter.clear();
        self.cursor = 0;
        self.pane = Pane::Drafts;
        self.reset_guides();
        self.run_scroll.reset();
    }

    fn screen_key(&mut self, key: KeyCode) {
        match (self.screen, key) {
            (Screen::Services, KeyCode::Char(' ')) => self.choose_service(),
            (Screen::Services, KeyCode::Char('f')) => self.start_flag(self.service_id()),
            (Screen::Services, KeyCode::Char('a')) => self.choose_group(),
            (Screen::Services, KeyCode::Char('x')) => self.ask_again(),
            (Screen::Candidates, KeyCode::Char('a')) => self.tick_shown(),
            (Screen::Candidates, KeyCode::Char(' ')) => self.tick(),
            (Screen::Candidates, KeyCode::Char('s')) => {
                self.picker = Some(Picker::open(start_folder()));
            }
            (Screen::Run, KeyCode::Char('c')) => self.work = Some(Work::Check),
            (Screen::Run, KeyCode::Char('p')) => self.work = Some(Work::Plan),
            (Screen::Run, KeyCode::Char('m')) => self.work = Some(Work::Model),
            (Screen::Run, KeyCode::Char('a')) => self.work = Some(Work::Apply),
            (Screen::Review, KeyCode::Right | KeyCode::Enter) => self.move_pane(true),
            (Screen::Review, KeyCode::Left) => self.move_pane(false),
            (Screen::Review, KeyCode::Char('a')) => {
                if let Some(row) = self.drafts().get(self.cursor) {
                    self.work = Some(Work::Accept(vec![row.id.clone()]));
                }
            }
            (Screen::Review, KeyCode::Char('A')) => {
                let ids: Vec<String> = self.drafts().iter().map(|row| row.id.clone()).collect();
                if !ids.is_empty() {
                    self.confirm = Some(ids);
                }
            }
            (Screen::Review, KeyCode::Char('f')) => {
                let id = self.drafts().get(self.cursor).map(|row| row.id.clone());
                self.start_flag(id);
            }
            _ => {}
        }
    }

    fn service_id(&self) -> Option<String> {
        let at = *self.shown_services().get(self.cursor)?;
        self.services.get(at).map(|row| row.id.clone())
    }

    fn choose_service(&mut self) {
        let Some(id) = self.service_id() else {
            return;
        };
        match self.chosen.iter().position(|chosen| *chosen == id) {
            Some(at) => {
                self.chosen.remove(at);
            }
            None => self.chosen.push(id),
        }
    }

    /// Choose every service in the cursor's group, or none if all are chosen.
    fn choose_group(&mut self) {
        let Some(id) = self.service_id() else {
            return;
        };
        let state = self
            .services
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.state);
        let group: Vec<String> = self
            .shown_services()
            .into_iter()
            .map(|at| &self.services[at])
            .filter(|row| Some(row.state) == state)
            .map(|row| row.id.clone())
            .collect();
        if group.iter().all(|id| self.chosen.contains(id)) {
            self.chosen.retain(|id| !group.contains(id));
        } else {
            for id in group {
                if !self.chosen.contains(&id) {
                    self.chosen.push(id);
                }
            }
        }
    }

    /// Drop a response that failed, so the next plan asks for it again.
    fn ask_again(&mut self) {
        let Some(id) = self.service_id() else {
            return;
        };
        let failed = self.failed.iter().any(|failure| failure.id == id);
        if !failed && !self.waiting.contains(&id) {
            return self.say(&format!("{id} has nothing to ask again."));
        }
        if self.waiting.contains(&id) {
            let removed = remove_file(&self.repo.response_file(&id));
            self.note_failure(removed.as_ref().err());
        }
        self.failed.retain(|failure| failure.id != id);
        if !self.chosen.contains(&id) {
            self.chosen.push(id.clone());
        }
        self.say(&format!("{id}: the next plan asks again."));
        self.refresh();
    }

    fn start_flag(&mut self, id: Option<String>) {
        if let Some(id) = id {
            self.typing = Some((Typing::FlagReason(id), String::new()));
        }
    }

    /// Tick a candidate. The list is the file, so a command sees it too.
    fn tick(&mut self) {
        let Some(at) = self.shown_candidates().get(self.cursor).copied() else {
            return;
        };
        self.candidates[at].ticked = !self.candidates[at].ticked;
        self.save_ticks();
    }

    /// Tick every row that shows, or none if all are ticked.
    fn tick_shown(&mut self) {
        let shown = self.shown_candidates();
        let on = !shown.iter().all(|at| self.candidates[*at].ticked);
        for at in shown {
            self.candidates[at].ticked = on;
        }
        self.save_ticks();
    }

    fn save_ticks(&mut self) {
        let saved = write_candidates(&self.repo.candidates_file(), &self.candidates);
        self.note_failure(saved.as_ref().err());
        self.refresh();
    }

    fn typing_key(&mut self, key: KeyCode) {
        let Some((purpose, text)) = self.typing.as_mut() else {
            return;
        };
        if *purpose == Typing::Filter {
            match key {
                KeyCode::Esc => {
                    self.filter.clear();
                    self.typing = None;
                }
                KeyCode::Enter => self.typing = None,
                KeyCode::Backspace => {
                    self.filter.pop();
                }
                KeyCode::Char(c) => self.filter.push(c),
                _ => {}
            }
            self.cursor = 0;
            return;
        }
        match key {
            KeyCode::Esc => self.typing = None,
            KeyCode::Backspace => {
                text.pop();
            }
            KeyCode::Char(c) => text.push(c),
            KeyCode::Enter => {
                let (purpose, text) = (purpose.clone(), text.clone());
                self.typing = None;
                self.finish_typing(purpose, &text);
            }
            _ => {}
        }
    }

    fn finish_typing(&mut self, purpose: Typing, text: &str) {
        let line = match purpose {
            Typing::FlagReason(id) => said(flag(&self.repo, &id, text)),
            Typing::Filter => return,
        };
        self.say(&line);
        self.refresh();
    }

    fn picker_key(&mut self, key: KeyCode) {
        let Some(picker) = self.picker.as_mut() else {
            return;
        };
        match key {
            KeyCode::Esc => self.picker = None,
            KeyCode::Down | KeyCode::Char('j') => {
                picker.cursor = (picker.cursor + 1).min(picker.entries.len().saturating_sub(1));
            }
            KeyCode::Up | KeyCode::Char('k') => picker.cursor = picker.cursor.saturating_sub(1),
            KeyCode::PageDown => {
                picker.cursor = (picker.cursor + PAGE).min(picker.entries.len().saturating_sub(1));
            }
            KeyCode::PageUp => picker.cursor = picker.cursor.saturating_sub(PAGE),
            KeyCode::Home => picker.cursor = 0,
            KeyCode::End => picker.cursor = picker.entries.len().saturating_sub(1),
            KeyCode::Backspace | KeyCode::Left => {
                if let Some(parent) = picker.up() {
                    *picker = parent;
                }
            }
            KeyCode::Enter | KeyCode::Right => {
                let Some(name) = picker.entries.get(picker.cursor) else {
                    return;
                };
                let path = picker.folder.join(name.trim_end_matches('/'));
                if name.ends_with('/') {
                    *picker = Picker::open(path);
                } else {
                    self.picker = None;
                    self.scan(&path);
                }
            }
            _ => {}
        }
    }

    fn scan(&mut self, path: &Path) {
        let line = said(scan_file(&self.repo, path));
        self.say(&line);
        self.refresh();
    }
}

/// A report as its words, or why it failed.
fn said<T: Report>(result: Result<T>) -> String {
    match result {
        Ok(report) => report.plain(),
        Err(err) => err.to_string(),
    }
}
