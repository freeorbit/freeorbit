//! The steps a key starts on Run and Review, done on the next pass so the
//! screen can say each has begun.

use crate::accept::accept;
use crate::apply::apply;
use crate::categorise::categorise;
use crate::check::check;
use crate::cli::Report;
use crate::dates::today;
use crate::model_step::{run_batch, ModelReport};
use crate::plan::{plan, PlanOptions};

use super::{said, App};

/// Work that waits for the next pass, so the screen can say it has begun.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Work {
    Check,
    Plan,
    Model,
    Apply,
    Accept(Vec<String>),
}

impl App<'_> {
    /// True while a step waits for the next pass.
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
        // Categories first, so each request asks the tasks its category gets.
        let mut said = String::new();
        if let Some(sorter) = self.sorter {
            match categorise(&self.repo, sorter, day) {
                Ok(report) => said.push_str(&report.plain()),
                Err(err) => return err.to_string(),
            }
        }
        let options = PlanOptions {
            only: self.chosen.clone(),
            ..PlanOptions::default()
        };
        match plan(&self.repo, &options, day) {
            Ok(report) => {
                self.batches = report.batches.clone();
                said + &report.plain()
            }
            Err(err) => said + &err.to_string(),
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
            return "Nothing to send yet. Press p first to find what needs a guide.".to_owned();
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
            line.push_str(&format!("\n{} more batches to send.", self.batches.len()));
        }
        line
    }
}
