//! What the screens hold and what each key does, with no terminal, so tests
//! drive it with fixed keys. Work runs through `work`, so a slow step can show
//! that it has started.

mod mouse;
mod picker;
mod review;
mod work;

use std::cell::Cell;
use std::path::Path;

use crossterm::event::KeyCode;

use crate::apply::Failure;
use crate::cli::Report;
use crate::dates::today;
use crate::error::Result;
use crate::flag::flag;
use crate::model_step::ModelStep;
use crate::pages::Pages;
use crate::repo::{remove_file, Repo};
use crate::scan::{read_candidates, scan_file, write_candidates, Candidate};
use crate::status::{for_people, status, ServiceState, StatusRow};

use super::scroll::{Move, Scroll};

pub use self::mouse::Places;
use self::picker::start_folder;
pub use self::picker::Picker;
use self::work::Work;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Services,
    Candidates,
    Run,
    Review,
}

/// In the order a run goes, so the tabs read as its steps.
pub const SCREENS: [(Screen, &str); 4] = [
    (Screen::Candidates, "1 Find senders in your mail"),
    (Screen::Services, "2 Choose services"),
    (Screen::Run, "3 Write guides"),
    (Screen::Review, "4 Review drafts"),
];

/// Services in the order a person works through them.
pub const GROUPS: [(ServiceState, &str); 4] = [
    (ServiceState::Draft, "Drafts to review on step 4"),
    (ServiceState::Missing, "No guide yet"),
    (ServiceState::Outdated, "Guide may be out of date"),
    (ServiceState::Current, "Guide up to date"),
];

/// What a page key moves in a list.
const PAGE: usize = 10;
/// A rough guide from the first real batches.
pub const COST_PER_SERVICE: f64 = 0.08;

/// What a line of typing is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Typing {
    FlagReason(String),
    Filter,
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
    /// The screens on Choose services, with the services and candidates read
    /// from the repo.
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
            .map(|ids| format!("Accept all {} drafts into the catalog? y or n", ids.len()))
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
            "Next: an answer from the model failed its checks. Step 2 says why. Press x there to ask again."
        } else if !self.drafts().is_empty() {
            "Next: go to step 4, Review drafts, and accept the guides that are right."
        } else if !self.batches.is_empty() {
            "Next: on step 3, press m to ask the model to write the guides."
        } else if self.repo.response_ids().is_ok_and(|ids| !ids.is_empty()) {
            "Next: on step 3, press a to check the model's answers."
        } else if self
            .services
            .iter()
            .any(|row| row.state != ServiceState::Current)
        {
            "Next: choose services on step 2, or press p on step 3 to find every service that needs a guide."
        } else {
            "Every guide is up to date. To make sure, press c on step 3 to recheck their source pages."
        }
    }

    /// What a service's row says beyond its id.
    pub fn service_note(&self, row: &StatusRow) -> String {
        if let Some(failed) = self.failed.iter().find(|failed| failed.id == row.id) {
            return format!("failed its checks: {}", failed.reason);
        }
        if self.waiting.contains(&row.id) {
            return "the model answered. Press a on step 3 to check it".to_owned();
        }
        row.reasons
            .iter()
            .map(|reason| for_people(reason))
            .collect::<Vec<_>>()
            .join("; ")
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
        self.say(&format!(
            "{id}: it will be asked again the next time you press p."
        ));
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
