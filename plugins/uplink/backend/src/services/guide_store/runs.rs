//! The Guides tab's run types: how a run and each of its services stand,
//! and what a run does (GM-36, GM-37). Their rows are the Guides part's, in
//! `store.rs` (MOD-267).

use serde::{Deserialize, Serialize};
use specta::Type;

/// How one service's part in a run stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum ServiceState {
    Waiting,
    Searching,
    Done,
    LeftOut,
    Failed,
}

impl ServiceState {
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Searching => "searching",
            Self::Done => "done",
            Self::LeftOut => "left-out",
            Self::Failed => "failed",
        }
    }

    pub(super) fn parse(id: &str) -> Self {
        match id {
            "searching" => Self::Searching,
            "done" => Self::Done,
            "left-out" => Self::LeftOut,
            "failed" => Self::Failed,
            _ => Self::Waiting,
        }
    }
}

/// How a run ended, or that it still goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum RunState {
    Running,
    Finished,
    /// The next service's estimate would have passed the cap (GM-37.13).
    AtCap,
    /// Stop, closing the app, AI off, or Claude disconnected (GM-37.4, GM-37.12, GM-37.14).
    Stopped,
    /// Claude refused the account (GM-37.8).
    Refused,
}

impl RunState {
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Finished => "finished",
            Self::AtCap => "at-cap",
            Self::Stopped => "stopped",
            Self::Refused => "refused",
        }
    }

    pub(super) fn parse(id: &str) -> Self {
        match id {
            "finished" => Self::Finished,
            "at-cap" => Self::AtCap,
            "stopped" => Self::Stopped,
            "refused" => Self::Refused,
            _ => Self::Running,
        }
    }
}

/// What a run does: find guides for services with none, or check existing
/// ones for newer steps (GM-39).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum RunKind {
    Find,
    Check,
}

impl RunKind {
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Find => "find",
            Self::Check => "check",
        }
    }

    pub(super) fn parse(id: &str) -> Self {
        match id {
            "check" => Self::Check,
            _ => Self::Find,
        }
    }
}

/// One service in a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunService {
    pub organization: String,
    pub state: ServiceState,
    pub reason: Option<String>,
    pub estimate_cents: u32,
    pub cost_micros: u64,
}

/// A run and its services, in the order they run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub id: i64,
    pub kind: RunKind,
    /// The user saw how it ended and went back to the list.
    pub seen: bool,
    pub started: String,
    pub cap_cents: u32,
    pub spent_micros: u64,
    pub state: RunState,
    /// Claude's own words, when it refused the account.
    pub said: Option<String>,
    pub services: Vec<RunService>,
}
