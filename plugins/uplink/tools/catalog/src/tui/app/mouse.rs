//! The wheel and clicks, placed by where the last drawing put each part.

use crossterm::event::{KeyCode, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};

use super::{App, Page, Pane, Screen, SCREENS};
use crate::tui::scroll::{Move, Scroll};

/// Lines of text a notch of the wheel moves.
const WHEEL: usize = 3;

/// Where the last drawing put things, for the mouse.
#[derive(Debug, Clone, Copy, Default)]
pub struct Places {
    pub tabs: Rect,
    pub log: Rect,
    pub drafts: Rect,
    pub draft: Rect,
    pub current: Rect,
}

impl App<'_> {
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
}
