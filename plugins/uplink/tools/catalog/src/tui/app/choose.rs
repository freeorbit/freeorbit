//! Choosing services, ticking candidates, flagging, and typing on the
//! Services and Candidates screens. Split out of `app.rs` (MOD-044).

use super::*;

impl App<'_> {
    pub(super) fn service_id(&self) -> Option<String> {
        let at = *self.shown_services().get(self.cursor)?;
        self.services.get(at).map(|row| row.id.clone())
    }

    pub(super) fn choose_service(&mut self) {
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
    pub(super) fn choose_group(&mut self) {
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
    pub(super) fn ask_again(&mut self) {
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

    pub(super) fn start_flag(&mut self, id: Option<String>) {
        if let Some(id) = id {
            self.typing = Some((Typing::FlagReason(id), String::new()));
        }
    }

    /// Tick a candidate. The list is the file, so a command sees it too.
    pub(super) fn tick(&mut self) {
        let Some(at) = self.shown_candidates().get(self.cursor).copied() else {
            return;
        };
        self.candidates[at].ticked = !self.candidates[at].ticked;
        self.save_ticks();
    }

    /// Tick every row that shows, or none if all are ticked.
    pub(super) fn tick_shown(&mut self) {
        let shown = self.shown_candidates();
        let on = !shown.iter().all(|at| self.candidates[*at].ticked);
        for at in shown {
            self.candidates[at].ticked = on;
        }
        self.save_ticks();
    }

    pub(super) fn save_ticks(&mut self) {
        let saved = write_candidates(&self.repo.candidates_file(), &self.candidates);
        self.note_failure(saved.as_ref().err());
        self.refresh();
    }

    pub(super) fn typing_key(&mut self, key: KeyCode) {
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

    pub(super) fn finish_typing(&mut self, purpose: Typing, text: &str) {
        let line = match purpose {
            Typing::FlagReason(id) => said(flag(&self.repo, &id, text)),
            Typing::Filter => return,
        };
        self.say(&line);
        self.refresh();
    }

    pub(super) fn scan(&mut self, path: &Path) {
        let line = said(scan_file(&self.repo, path));
        self.say(&line);
        self.refresh();
    }
}
