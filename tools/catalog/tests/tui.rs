//! The TUI drives the same functions as a command, so fixed keys must leave the
//! same files. The terminal is a test backend, and nothing reaches the network.

mod support;

use std::cell::RefCell;

use crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use dealphabet_catalog::error::CatalogError;
use dealphabet_catalog::flag::flag;
use dealphabet_catalog::model_step::{batch_prompt, ModelStep, INSTRUCTIONS};
use dealphabet_catalog::plan::{plan, PlanOptions};
use dealphabet_catalog::scan::{read_candidates, write_candidates, Candidate};
use dealphabet_catalog::tui::app::{App, Page, Pane, Picker, Screen};
use dealphabet_catalog::tui::draw_screen;
use ratatui::backend::TestBackend;
use ratatui::Terminal;
use support::{good_response, serve_guide_pages, PageServer, TestRepo};

#[derive(Default)]
struct StandIn {
    prompts: RefCell<Vec<String>>,
    reply: String,
    fails: bool,
}

impl ModelStep for StandIn {
    fn ask(&self, prompt: &str) -> Result<String, CatalogError> {
        self.prompts.borrow_mut().push(prompt.to_owned());
        if self.fails {
            return Err(CatalogError::new("It stopped."));
        }
        Ok(self.reply.clone())
    }
}

fn press(app: &mut App, keys: &[KeyCode]) {
    for key in keys {
        app.key(*key);
        while app.has_work() {
            app.work();
        }
    }
}

fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        app.key(KeyCode::Char(c));
    }
    app.key(KeyCode::Enter);
}

fn to(app: &mut App, screen: Screen) {
    while app.screen != screen {
        app.key(KeyCode::Tab);
    }
}

#[test]
fn a_flag_by_keys_leaves_the_same_files_as_the_command() {
    let (keys, command) = (TestRepo::new(), TestRepo::new());
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = App::new(keys.repo.clone(), &pages, &model);
    let id = app.services[0].id.clone();
    app.key(KeyCode::Char('f'));
    type_text(&mut app, "needs a look");
    flag(&command.repo, &id, "needs a look").unwrap();
    assert_eq!(keys.files(), command.files());
}

#[test]
fn a_plan_by_keys_takes_the_chosen_services_and_the_model_runs_each_batch() {
    let (keys, command) = (TestRepo::new(), TestRepo::new());
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = App::new(keys.repo.clone(), &pages, &model);
    let id = app.services[0].id.clone();
    app.key(KeyCode::Char(' '));
    to(&mut app, Screen::Run);
    press(&mut app, &[KeyCode::Char('p'), KeyCode::Char('m')]);

    let options = PlanOptions {
        only: vec![id.clone()],
        ..PlanOptions::default()
    };
    plan(&command.repo, &options, &dealphabet_catalog::dates::today()).unwrap();
    assert_eq!(keys.files(), command.files());
    assert_eq!(model.prompts.borrow().len(), 1);
    assert!(model.prompts.borrow()[0].contains(&format!("\"{id}\"")));
}

#[test]
fn a_model_step_that_stops_says_why_and_a_batch_is_not_run_twice() {
    let test = TestRepo::new();
    let server = PageServer::start();
    let model = StandIn {
        fails: true,
        ..StandIn::default()
    };
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    to(&mut app, Screen::Run);
    press(&mut app, &[KeyCode::Char('p'), KeyCode::Char('m')]);
    assert!(app.log.iter().any(|line| line.contains("It stopped.")));
    press(&mut app, &[KeyCode::Char('m')]);
    assert_eq!(model.prompts.borrow().len(), 1);
}

#[test]
fn the_list_is_grouped_with_drafts_first() {
    let test = TestRepo::new();
    let server = PageServer::start();
    serve_guide_pages(&server, "quill");
    plan(&test.repo, &PlanOptions::default(), support::TODAY).unwrap();
    test.respond("quill", &good_response("quill"));
    let model = StandIn::default();
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    to(&mut app, Screen::Run);
    press(&mut app, &[KeyCode::Char('a')]);
    assert_eq!(app.services[0].id, "quill");
    assert!(app.next_step().contains("Review"));
}

#[test]
fn the_picker_shows_folders_and_mail_files_and_scans_a_choice() {
    let test = TestRepo::new();
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("archives")).unwrap();
    std::fs::write(folder.path().join("notes.txt"), "no").unwrap();
    std::fs::write(folder.path().join("Takeout.zip"), "no").unwrap();
    std::fs::write(folder.path().join(".hidden.zip"), "no").unwrap();
    let picker = Picker::open(folder.path().to_path_buf());
    assert_eq!(picker.entries, ["archives/", "Takeout.zip"]);

    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    app.picker = Some(picker);
    press(&mut app, &[KeyCode::Down, KeyCode::Enter]);
    assert!(app.picker.is_none());
    assert!(!app.log.is_empty(), "a bad archive says why in the log");
}

fn shown(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| draw_screen(frame, app)).unwrap();
    terminal.backend().to_string()
}

fn mouse(app: &mut App, kind: MouseEventKind, column: u16, row: u16) {
    app.mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
}

/// A repo with one draft, and an app already on Review.
fn on_review<'a>(
    test: &TestRepo,
    server: &PageServer,
    pages: &'a dyn dealphabet_catalog::pages::Pages,
    model: &'a StandIn,
) -> App<'a> {
    serve_guide_pages(server, "harbor");
    plan(&test.repo, &PlanOptions::default(), support::TODAY).unwrap();
    test.respond("harbor", &good_response("harbor"));
    let mut app = App::new(test.repo.clone(), pages, model);
    to(&mut app, Screen::Run);
    press(&mut app, &[KeyCode::Char('a')]);
    to(&mut app, Screen::Review);
    app
}

fn with_candidates(test: &TestRepo, count: usize) {
    let list: Vec<Candidate> = (0..count)
        .map(|n| {
            toml::from_str(&format!(
                "organization = \"s{n}.test\"\nname = \"Service {n}\"\nmessages = 3\n\
                 domains = [\"s{n}.test\"]\naddresses = []\nticked = false\n"
            ))
            .unwrap()
        })
        .collect();
    write_candidates(&test.repo.candidates_file(), &list).unwrap();
}

#[test]
fn page_keys_and_home_and_end_move_through_a_long_list() {
    let test = TestRepo::new();
    with_candidates(&test, 35);
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    app.key(KeyCode::Char('1'));
    assert_eq!(app.screen, Screen::Candidates);
    app.key(KeyCode::PageDown);
    assert_eq!(app.cursor, 10);
    app.key(KeyCode::End);
    assert_eq!(app.cursor, 34);
    app.key(KeyCode::PageDown);
    assert_eq!(app.cursor, 34);
    app.key(KeyCode::PageUp);
    assert_eq!(app.cursor, 24);
    app.key(KeyCode::Home);
    assert_eq!(app.cursor, 0);
    app.key(KeyCode::BackTab);
    assert_eq!(app.screen, Screen::Review);
}

#[test]
fn a_filter_narrows_the_list_and_a_tick_lands_on_the_row_shown() {
    let test = TestRepo::new();
    with_candidates(&test, 12);
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    app.key(KeyCode::Char('1'));
    app.key(KeyCode::Char('/'));
    type_text(&mut app, "s11");
    assert_eq!(app.shown_candidates().len(), 1);
    app.key(KeyCode::Char(' '));
    let list = read_candidates(&test.repo.candidates_file()).unwrap();
    assert_eq!(list.iter().filter(|item| item.ticked).count(), 1);
    assert!(
        list.iter()
            .find(|item| item.name == "Service 11")
            .unwrap()
            .ticked
    );
    app.key(KeyCode::Esc);
    assert_eq!(app.shown_candidates().len(), 12);
}

#[test]
fn a_failed_response_shows_on_its_row_and_x_asks_again() {
    let test = TestRepo::new();
    let server = PageServer::start();
    plan(&test.repo, &PlanOptions::default(), support::TODAY).unwrap();
    test.respond(
        "harbor",
        &serde_json::json!({ "id": "harbor", "wrong": true }),
    );
    let model = StandIn::default();
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    to(&mut app, Screen::Run);
    press(&mut app, &[KeyCode::Char('a')]);
    assert_eq!(app.failed[0].id, "harbor");
    assert!(app.next_step().contains("failed"));

    app.key(KeyCode::Char('2'));
    let at = app
        .shown_services()
        .iter()
        .position(|n| app.services[*n].id == "harbor");
    for _ in 0..at.unwrap() {
        app.key(KeyCode::Down);
    }
    app.key(KeyCode::Char('x'));
    assert!(!test.repo.response_file("harbor").exists());
    assert!(app.failed.is_empty());
    assert_eq!(app.chosen, ["harbor"]);
}

#[test]
fn accept_all_asks_first() {
    let test = TestRepo::new();
    let server = PageServer::start();
    serve_guide_pages(&server, "harbor");
    plan(&test.repo, &PlanOptions::default(), support::TODAY).unwrap();
    test.respond("harbor", &good_response("harbor"));
    let model = StandIn::default();
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    to(&mut app, Screen::Run);
    press(&mut app, &[KeyCode::Char('a')]);
    to(&mut app, Screen::Review);
    press(&mut app, &[KeyCode::Char('A'), KeyCode::Char('n')]);
    assert_eq!(app.drafts().len(), 1);
    assert!(app.question().is_none());
    press(&mut app, &[KeyCode::Char('A'), KeyCode::Char('y')]);
    assert!(app.drafts().is_empty());
}

#[test]
fn each_batch_shows_as_it_goes() {
    let test = TestRepo::new();
    let server = PageServer::start();
    let model = StandIn {
        reply: "[]".to_owned(),
        ..StandIn::default()
    };
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    to(&mut app, Screen::Run);
    press(&mut app, &[KeyCode::Char('p')]);
    let batches = app.batches.len();
    app.key(KeyCode::Char('m'));
    app.work();
    assert_eq!(app.batches.len(), batches - 1);
    while app.has_work() {
        app.work();
    }
    assert_eq!(model.prompts.borrow().len(), batches);
}

#[test]
fn a_guide_scrolls_by_keys_and_stops_at_its_end() {
    let test = TestRepo::new();
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = on_review(&test, &server, &pages, &model);
    shown(&app, 40, 20);
    app.key(KeyCode::Down);
    assert_eq!(app.draft_scroll.at(), 0, "the list holds the keys first");
    app.key(KeyCode::Enter);
    assert_eq!(app.pane, Pane::Draft);
    app.key(KeyCode::Down);
    assert_eq!(app.draft_scroll.at(), 1);
    app.key(KeyCode::End);
    let last = app.draft_scroll.at();
    assert!(last > 1);
    assert!(shown(&app, 40, 20).contains("Sources"));
    press(&mut app, &[KeyCode::PageDown, KeyCode::Down]);
    assert_eq!(app.draft_scroll.at(), last);
    app.key(KeyCode::Esc);
    assert_eq!(app.pane, Pane::Drafts);
}

#[test]
fn page_keys_scroll_the_guide_from_the_list() {
    let test = TestRepo::new();
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = on_review(&test, &server, &pages, &model);
    shown(&app, 40, 20);
    app.key(KeyCode::PageDown);
    assert!(app.draft_scroll.at() > 0);
}

#[test]
fn the_wheel_moves_what_it_is_over_and_a_click_changes_step() {
    let test = TestRepo::new();
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = on_review(&test, &server, &pages, &model);
    shown(&app, 40, 20);
    let draft = app.places.get().draft;
    mouse(
        &mut app,
        MouseEventKind::ScrollDown,
        draft.x + 2,
        draft.y + 2,
    );
    assert!(app.draft_scroll.at() > 0);
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        draft.x + 2,
        draft.y + 2,
    );
    assert_eq!(app.pane, Pane::Draft);

    let tabs = app.places.get().tabs;
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        tabs.x + 3,
        tabs.y + 1,
    );
    assert_eq!(app.screen, Screen::Candidates);
    let log = app.places.get().log;
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        log.x + 1,
        log.y + 1,
    );
    assert_eq!(app.page, Some(Page::Log));
}

#[test]
fn the_log_shows_its_newest_line_and_opens_whole() {
    let test = TestRepo::new();
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    app.log = (0..30).map(|n| format!("old line {n}")).collect();
    app.key(KeyCode::Char('x'));
    shown(&app, 80, 30);
    assert!(shown(&app, 80, 30).contains("nothing to ask again"));
    app.key(KeyCode::Char('l'));
    shown(&app, 80, 30);
    app.key(KeyCode::Home);
    assert!(shown(&app, 80, 30).contains("old line 0"));
    app.key(KeyCode::Char('q'));
    assert_eq!(app.page, None);
    assert!(!app.quit, "q closes a page before it quits");
}

#[test]
fn a_list_keeps_rows_on_both_sides_of_the_cursor() {
    let test = TestRepo::new();
    with_candidates(&test, 40);
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    to(&mut app, Screen::Candidates);
    for _ in 0..20 {
        app.key(KeyCode::Down);
    }
    let text = shown(&app, 70, 34);
    assert!(text.contains("Service 18 "));
    assert!(text.contains("Service 22 "));
    assert!(text.contains("Service 20, 3 messages: s20.test"), "{text}");
}

#[test]
fn run_scrolls_when_the_terminal_is_short() {
    let test = TestRepo::new();
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    to(&mut app, Screen::Run);
    shown(&app, 40, 16);
    app.key(KeyCode::End);
    assert!(app.run_scroll.at() > 0);
    assert!(shown(&app, 40, 16).contains("Check the cited"));
}

#[test]
fn a_tick_saves_to_the_list_a_command_reads() {
    let test = TestRepo::new();
    let path = test.repo.candidates_file();
    let candidate: Candidate = toml::from_str(
        "organization = \"quay.test\"\nname = \"Quay\"\nmessages = 3\n\
         domains = [\"quay.test\"]\naddresses = []\nticked = false\n",
    )
    .unwrap();
    write_candidates(&path, &[candidate]).unwrap();
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    to(&mut app, Screen::Candidates);
    press(&mut app, &[KeyCode::Char(' ')]);
    assert!(read_candidates(&path).unwrap()[0].ticked);
}

#[test]
fn a_draft_is_accepted_by_keys_and_nothing_ships_before_that() {
    let test = TestRepo::new();
    let server = PageServer::start();
    serve_guide_pages(&server, "harbor");
    plan(&test.repo, &PlanOptions::default(), support::TODAY).unwrap();
    test.respond("harbor", &good_response("harbor"));
    let before = std::fs::read(test.repo.service_file("harbor")).unwrap();
    let model = StandIn::default();
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    to(&mut app, Screen::Run);
    press(&mut app, &[KeyCode::Char('a')]);
    assert_eq!(
        std::fs::read(test.repo.service_file("harbor")).unwrap(),
        before
    );

    to(&mut app, Screen::Review);
    assert_eq!(app.drafts().len(), 1);
    assert!(app.draft_text().contains("harbor"));
    press(&mut app, &[KeyCode::Char('a')]);
    assert_ne!(
        std::fs::read(test.repo.service_file("harbor")).unwrap(),
        before
    );
    assert!(app.drafts().is_empty());
}

#[test]
fn every_screen_draws_in_a_small_terminal() {
    let test = TestRepo::new();
    let (server, model) = (PageServer::start(), StandIn::default());
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    let mut terminal = Terminal::new(TestBackend::new(60, 16)).unwrap();
    for _ in 0..4 {
        terminal.draw(|frame| draw_screen(frame, &app)).unwrap();
        app.key(KeyCode::Char('?'));
        terminal.draw(|frame| draw_screen(frame, &app)).unwrap();
        app.key(KeyCode::Esc);
        app.key(KeyCode::Tab);
    }
}

#[test]
fn a_reply_writes_only_the_batch_and_never_a_path_it_names() {
    let test = TestRepo::new();
    let server = PageServer::start();
    let model = StandIn {
        reply: r#"Here you go. [{"id":"harbor"},{"id":"../../escape"},{"id":"other"}]"#.to_owned(),
        ..StandIn::default()
    };
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    to(&mut app, Screen::Run);
    press(&mut app, &[KeyCode::Char('p'), KeyCode::Char('m')]);
    assert!(test.repo.response_file("harbor").is_file());
    assert!(!test.repo.response_file("other").exists());
    assert!(app
        .log
        .iter()
        .any(|line| line.contains("left this out: Here you go.")));
}

#[test]
fn a_reply_with_no_list_says_so() {
    let test = TestRepo::new();
    let server = PageServer::start();
    let model = StandIn {
        reply: "I could not do that.".to_owned(),
        ..StandIn::default()
    };
    let pages = server.pages();
    let mut app = App::new(test.repo.clone(), &pages, &model);
    to(&mut app, Screen::Run);
    press(&mut app, &[KeyCode::Char('p'), KeyCode::Char('m')]);
    assert!(app.log.iter().any(|line| line.contains("no list")));
}

#[test]
fn the_prompt_holds_the_requests_and_the_system_prompt_holds_the_rules() {
    let test = TestRepo::new();
    plan(&test.repo, &PlanOptions::default(), support::TODAY).unwrap();
    let text = batch_prompt(&test.repo, &["harbor".to_owned()]).unwrap();
    assert!(text.contains("\"harbor\""));
    assert!(!text.contains("Reply with one JSON array"));
    assert!(INSTRUCTIONS.contains("Reply with one JSON array"));
}
