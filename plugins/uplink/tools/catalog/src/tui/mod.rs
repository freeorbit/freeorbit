//! The screens a person uses. Every action calls the library's functions, as a
//! command does, so the two leave the same files. See `catalog-tool.md`.

pub mod app;
mod draw;
mod guide;
pub mod scroll;

use std::io::{self, IsTerminal};
use std::time::Duration;

use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind};
use crossterm::execute;

use crate::error::{CatalogError, Result};
use crate::model_step::ClaudeCode;
use crate::pages::HttpPages;
use crate::repo::Repo;

use self::app::App;
pub use self::draw::screen as draw_screen;

/// The terminal sends the wheel and clicks here while this lives, even through
/// a panic.
struct MouseCapture;

impl MouseCapture {
    fn start() -> Self {
        // Without a mouse, the keys still do everything.
        let _ = execute!(io::stdout(), EnableMouseCapture);
        Self
    }
}

impl Drop for MouseCapture {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), DisableMouseCapture);
    }
}

/// True when a person is at a terminal.
pub fn can_open() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// Draw and answer keys until the person quits.
pub fn open(repo: Repo) -> Result<()> {
    let pages = HttpPages::default();
    let model = ClaudeCode::WRITE;
    let sorter = ClaudeCode::SORT;
    let mut app = App::new(repo, &pages, &model).with_sorter(&sorter);
    let mut terminal = ratatui::init();
    let mouse = MouseCapture::start();
    let failed = |_| CatalogError::new("The terminal stopped answering.");
    let result = (|| {
        while !app.quit {
            terminal
                .draw(|frame| draw::screen(frame, &app))
                .map_err(failed)?;
            if app.has_work() {
                app.work();
                continue;
            }
            if event::poll(Duration::from_millis(250)).map_err(failed)? {
                match event::read().map_err(failed)? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => app.key(key.code),
                    Event::Mouse(mouse) => app.mouse(mouse),
                    _ => {}
                }
            }
        }
        Ok(())
    })();
    drop(mouse);
    ratatui::restore();
    result
}
