//! How far a page of text has moved. Only the drawing knows how long the page
//! is once wrapped, so it sets the limit each pass, through a shared reference.

use std::cell::Cell;

use crossterm::event::KeyCode;

/// A step through a list or a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
}

impl Move {
    /// The step a key asks for, or none for a key that does not move.
    pub fn from_key(key: KeyCode) -> Option<Self> {
        match key {
            KeyCode::Up | KeyCode::Char('k') => Some(Self::Up),
            KeyCode::Down | KeyCode::Char('j') => Some(Self::Down),
            KeyCode::PageUp => Some(Self::PageUp),
            KeyCode::PageDown => Some(Self::PageDown),
            KeyCode::Home => Some(Self::Home),
            KeyCode::End => Some(Self::End),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Scroll {
    at: Cell<u16>,
    last: Cell<u16>,
    page: Cell<u16>,
}

impl Default for Scroll {
    fn default() -> Self {
        Self {
            at: Cell::new(0),
            last: Cell::new(u16::MAX),
            page: Cell::new(10),
        }
    }
}

impl Scroll {
    pub fn at(&self) -> u16 {
        self.at.get()
    }

    /// Move by one step, and stop at the top and at the end the drawing set.
    pub fn go(&self, step: Move) {
        let at = self.at.get();
        let to = match step {
            Move::Up => at.saturating_sub(1),
            Move::Down => at.saturating_add(1),
            Move::PageUp => at.saturating_sub(self.page.get()),
            Move::PageDown => at.saturating_add(self.page.get()),
            Move::Home => 0,
            Move::End => u16::MAX,
        };
        self.at.set(to.min(self.last.get()));
    }

    pub fn reset(&self) {
        self.at.set(0);
    }

    /// Stay at the end, however long the page grows before the next drawing.
    pub fn follow_end(&self) {
        self.at.set(u16::MAX);
    }

    /// Set the limit for a page of `lines` in `height` rows, and say where to
    /// start drawing.
    pub fn fit(&self, lines: usize, height: u16) -> u16 {
        let last = u16::try_from(lines)
            .unwrap_or(u16::MAX)
            .saturating_sub(height);
        self.last.set(last);
        self.page.set(height.saturating_sub(1).max(1));
        self.at.set(self.at.get().min(last));
        self.at.get()
    }
}

#[cfg(test)]
mod tests {
    use super::{Move, Scroll};

    #[test]
    fn a_page_stops_at_its_last_full_screen() {
        let scroll = Scroll::default();
        scroll.fit(30, 10);
        scroll.go(Move::PageDown);
        assert_eq!(scroll.at(), 9);
        scroll.go(Move::End);
        scroll.go(Move::Down);
        assert_eq!(scroll.at(), 20);
    }

    #[test]
    fn a_page_that_fits_does_not_move() {
        let scroll = Scroll::default();
        scroll.fit(5, 10);
        scroll.go(Move::Down);
        assert_eq!(scroll.at(), 0);
    }

    #[test]
    fn following_the_end_survives_a_longer_page() {
        let scroll = Scroll::default();
        scroll.fit(30, 10);
        scroll.follow_end();
        assert_eq!(scroll.fit(50, 10), 40);
    }
}
