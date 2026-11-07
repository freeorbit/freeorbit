//! Draws the screens from the app's state. It decides nothing.

use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{
    Block, BorderType, Borders, List, ListItem, ListState, Paragraph, Scrollbar,
    ScrollbarOrientation, ScrollbarState, Tabs, Wrap,
};
use ratatui::Frame;

use crate::status::StatusRow;

use super::app::{App, Page, Pane, Places, Screen, Typing, COST_PER_SERVICE, GROUPS, SCREENS};
use super::scroll::Scroll;

const LOG_LINES: u16 = 7;

/// The detail under a list, with its heading line.
const DETAIL_LINES: u16 = 4;

const HELP: &str = "\
This tool writes the service guides Uplink ships, with a model, and you
review each one before it goes in.

1 Find senders  Read a mail file and list who sends you mail. Tick the
                ones to send. Only their names and domains reach the model.
2 Choose        See every service and why it needs a guide. Space picks
                some; with none picked, step 3 takes all that need one.
3 Write guides  p finds what needs a guide, m asks the model, a checks
                the answers and keeps those that pass as drafts.
                c reloads every cited page and marks changed guides.
4 Review        Read each draft beside the current guide, and accept it.

Keys
1 to 4       Go to a step
Tab          Next step (Shift+Tab goes back)
Up, Down     Move in what holds the keys (j and k too)
PgUp, PgDn   Move a page
Home, End    Go to the start or the end
Left, Right  Review: move between the list and the guides
Enter        Review: read the guide
/            Filter the list as you type. Esc clears it
l            Show the whole log
?            This help
q            Quit

The wheel moves what is under the pointer.
Click a step, a Review pane, or the log.
To select text, hold Shift while you drag.

Esc closes this.";

fn keys(app: &App) -> &'static str {
    match (app.screen, app.pane) {
        (Screen::Services, _) => {
            "Space choose  a choose the group  f flag a wrong guide  x ask again  / filter  l log  ? help  q quit"
        }
        (Screen::Candidates, _) => {
            "s choose a mail file  Space tick to send  a tick all shown  / filter  l log  ? help  q quit"
        }
        (Screen::Run, _) => {
            "p find what needs a guide  m ask the model  a check its answers  c recheck source pages  l log  ? help  q quit"
        }
        (Screen::Review, Pane::Drafts) => {
            "Enter read the draft  PgDn scroll it  a accept into the catalog  A accept all  f flag to redo  ? help  q quit"
        }
        (Screen::Review, _) => {
            "Up Down PgUp PgDn scroll  Left Right switch pane  Esc back to the list  a accept  ? help  q quit"
        }
    }
}

/// Draw the whole screen, and note where each part went for the mouse.
pub fn screen(frame: &mut Frame, app: &App) {
    let [top, next, body, log, foot] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Min(5),
        Constraint::Length(LOG_LINES),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let titles = SCREENS.iter().map(|(_, title)| *title);
    let selected = SCREENS.iter().position(|(screen, _)| *screen == app.screen);
    frame.render_widget(
        Tabs::new(titles)
            .select(selected)
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .block(Block::new().borders(Borders::ALL).title("Catalog")),
        top,
    );
    frame.render_widget(Paragraph::new(app.next_step()), next);
    let mut places = Places {
        tabs: top,
        log,
        ..Places::default()
    };
    match (&app.picker, app.page, app.screen) {
        (Some(picker), _, _) => {
            let title = format!("Choose a file in {}", picker.folder.display());
            let block = framed(title, false);
            list(frame, body, block, picker.entries.clone(), picker.cursor);
        }
        (None, Some(Page::Help), _) => {
            let block = framed("Help".to_owned(), false);
            text_pane(frame, body, block, HELP.to_owned(), &app.page_scroll);
        }
        (None, Some(Page::Log), _) => {
            let block = framed("Log".to_owned(), false);
            text_pane(frame, body, block, app.log.join("\n"), &app.page_scroll);
        }
        (None, None, Screen::Services) => services(frame, app, body),
        (None, None, Screen::Candidates) => candidates(frame, app, body),
        (None, None, Screen::Run) => run(frame, app, body),
        (None, None, Screen::Review) => review(frame, app, body, &mut places),
    }
    app.places.set(places);
    let block = Block::new()
        .borders(Borders::TOP)
        .title("What happened, l shows it all");
    text_pane(frame, log, block, app.log.join("\n"), &app.log_scroll);
    frame.render_widget(Paragraph::new(footer(app)), foot);
}

fn footer(app: &App) -> String {
    match &app.typing {
        Some((Typing::FlagReason(id), text)) => format!("Why flag {id}? {text}_"),
        Some((Typing::Filter, _)) => format!("Filter: {}_", app.filter),
        None if app.question().is_some() => app.question().unwrap_or_default(),
        None if app.page.is_some() => "Up Down PgUp PgDn Home End scroll  Esc close".to_owned(),
        None if app.picker.is_some() => {
            "Enter open or choose  Backspace up a folder  Esc cancel".to_owned()
        }
        None if app.has_work() => "Working…".to_owned(),
        None if !app.filter.is_empty() => {
            format!("Filter: {}  Esc clears it. {}", app.filter, keys(app))
        }
        None => keys(app).to_owned(),
    }
}

/// A box with a title. The one that holds the keys has a heavier line.
fn framed(title: String, holds_keys: bool) -> Block<'static> {
    let border = if holds_keys {
        BorderType::Thick
    } else {
        BorderType::Plain
    };
    Block::new()
        .borders(Borders::ALL)
        .border_type(border)
        .title(title)
}

fn scrollbar(frame: &mut Frame, area: Rect, lines: usize, height: usize, top: usize) {
    if lines > height {
        let mut state = ScrollbarState::new(lines - height)
            .position(top)
            .viewport_content_length(height);
        let bar = Scrollbar::new(ScrollbarOrientation::VerticalRight);
        frame.render_stateful_widget(bar, area, &mut state);
    }
}

/// A list that keeps the cursor mid-window, so the rows around it show.
fn list(frame: &mut Frame, area: Rect, block: Block, rows: Vec<String>, cursor: usize) {
    let height = usize::from(area.height.saturating_sub(2));
    let count = rows.len();
    let top = cursor
        .saturating_sub(height / 2)
        .min(count.saturating_sub(height));
    let items: Vec<ListItem> = rows.into_iter().map(ListItem::new).collect();
    let mut state = ListState::default()
        .with_offset(top)
        .with_selected(Some(cursor));
    frame.render_stateful_widget(
        List::new(items)
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .block(block),
        area,
        &mut state,
    );
    let track = area.inner(Margin::new(0, 1));
    scrollbar(frame, track, count, height, top);
}

/// Wrapped text that scrolls, with a bar when it does not all fit.
fn text_pane(frame: &mut Frame, area: Rect, block: Block, text: String, scroll: &Scroll) {
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [words, bar] = Layout::horizontal([Constraint::Min(1), Constraint::Length(1)]).areas(inner);
    let page = Paragraph::new(text).wrap(Wrap { trim: false });
    let lines = page.line_count(words.width);
    let top = scroll.fit(lines, inner.height);
    frame.render_widget(page.scroll((top, 0)), words);
    scrollbar(
        frame,
        bar,
        lines,
        usize::from(inner.height),
        usize::from(top),
    );
}

/// The whole of the row under the cursor below a list, when there is room.
fn with_detail(frame: &mut Frame, app: &App, area: Rect) -> Rect {
    if area.height < DETAIL_LINES * 2 {
        return area;
    }
    let [rows, detail] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(DETAIL_LINES)]).areas(area);
    frame.render_widget(
        Paragraph::new(app.detail())
            .wrap(Wrap { trim: false })
            .block(Block::new().borders(Borders::TOP).title("Selected")),
        detail,
    );
    rows
}

fn mark(on: bool) -> &'static str {
    if on {
        "[x]"
    } else {
        "[ ]"
    }
}

/// Services under a heading for each state, so the list reads by what is left.
/// The cursor counts services, so the highlight moves past each heading.
fn services(frame: &mut Frame, app: &App, area: Rect) {
    let shown: Vec<&StatusRow> = app
        .shown_services()
        .into_iter()
        .map(|at| &app.services[at])
        .collect();
    let mut rows = Vec::new();
    let mut selected = 0;
    let mut seen = 0;
    for (state, title) in GROUPS {
        let group: Vec<_> = shown.iter().filter(|row| row.state == state).collect();
        if group.is_empty() {
            continue;
        }
        rows.push(format!("{title} ({})", group.len()));
        for row in group {
            if seen == app.cursor {
                selected = rows.len();
            }
            seen += 1;
            rows.push(format!(
                "  {} {} {}",
                mark(app.chosen.contains(&row.id)),
                row.id,
                app.service_note(row)
            ));
        }
    }
    if rows.is_empty() {
        rows.push("Nothing matches.".to_owned());
    }
    let title = format!("Services, {} chosen for step 3", app.chosen.len());
    let area = with_detail(frame, app, area);
    list(frame, area, framed(title, false), rows, selected);
}

fn candidates(frame: &mut Frame, app: &App, area: Rect) {
    let shown = app.shown_candidates();
    let ticked = app.candidates.iter().filter(|item| item.ticked).count();
    let mut rows: Vec<String> = shown
        .iter()
        .map(|at| {
            let item = &app.candidates[*at];
            format!(
                "{} {} {} messages {}",
                mark(item.ticked),
                item.name,
                item.messages,
                item.domains.join(", ")
            )
        })
        .collect();
    if app.candidates.is_empty() {
        rows.push(
            "No mail read yet. Press s to choose a mail file, such as an mbox from Google Takeout."
                .to_owned(),
        );
    } else if rows.is_empty() {
        rows.push("Nothing matches.".to_owned());
    }
    let title = format!(
        "Senders in your mail, {ticked} of {} ticked to send",
        app.candidates.len()
    );
    let area = with_detail(frame, app, area);
    list(frame, area, framed(title, false), rows, app.cursor);
}

fn run(frame: &mut Frame, app: &App, area: Rect) {
    let chosen = if app.chosen.is_empty() {
        "everything missing or outdated".to_owned()
    } else {
        app.chosen.join(", ")
    };
    let waiting: usize = app.batches.iter().map(Vec::len).sum();
    let cost = waiting as f64 * COST_PER_SERVICE;
    let send = if waiting == 0 {
        "nothing to send yet, so press p first.".to_owned()
    } else {
        format!(
            "{waiting} services in {} batches, about ${cost:.2}. Each batch is one prompt. The model reads each service's help pages and writes its guide.",
            app.batches.len()
        )
    };
    let text = format!(
        "1. p  Find what needs a guide: {chosen}. A small model first places services with no category. A newsletter needs no guide, and the rest get one question each, for the tasks their category needs.\n\
         2. m  Ask the model: {send}\n\
         3. a  Check its answers: a guide whose pages load, on the service's own site, with every task, is kept as a draft. The rest are logged with the reason.\n\
         4. Then go to step 4, Review drafts, read each draft beside the guide in the catalog now, and accept it.\n\n\
         Any time: c  Recheck source pages: load every cited page again, with no model, and mark the guides whose pages changed."
    );
    text_pane(
        frame,
        area,
        framed("Write guides".to_owned(), false),
        text,
        &app.run_scroll,
    );
}

/// A draft takes the room of a guide that is not there.
fn review(frame: &mut Frame, app: &App, area: Rect, places: &mut Places) {
    let widths = if app.has_guide() {
        [20, 40, 40]
    } else {
        [20, 80, 0]
    };
    let [drafts, draft, current] =
        Layout::horizontal(widths.map(Constraint::Percentage)).areas(area);
    let rows = app.drafts().iter().map(|row| row.id.clone()).collect();
    let block = framed("Drafts to review".to_owned(), app.pane == Pane::Drafts);
    list(frame, drafts, block, rows, app.cursor);
    let block = framed("Draft guide".to_owned(), app.pane == Pane::Draft);
    text_pane(frame, draft, block, app.draft_text(), &app.draft_scroll);
    places.drafts = drafts;
    places.draft = draft;
    if app.has_guide() {
        let block = framed(
            "Guide in the catalog now".to_owned(),
            app.pane == Pane::Current,
        );
        text_pane(
            frame,
            current,
            block,
            app.current_text(),
            &app.current_scroll,
        );
        places.current = current;
    }
}
