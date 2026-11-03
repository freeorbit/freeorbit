//! What a catalog holds: a service, its category, and its guide (GM-14,
//! GM-16, APP-24).

use serde::{Deserialize, Serialize};
use specta::Type;

/// One place a service can sit. Unsorted is the miss. The suggested order
/// lives with the checklist, not in this declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    Finance,
    Shopping,
    Social,
    Work,
    Subscriptions,
    Newsletters,
    Government,
    Health,
    Unsorted,
}

impl Category {
    /// Finance, then Government, then Health, then the unranked middle, then
    /// Shopping and Newsletters, then Unsorted. The frame marks Finance as
    /// suggested first.
    pub const SUGGESTED: [Category; 9] = [
        Category::Finance,
        Category::Government,
        Category::Health,
        Category::Subscriptions,
        Category::Social,
        Category::Work,
        Category::Shopping,
        Category::Newsletters,
        Category::Unsorted,
    ];

    /// The category with this id.
    pub fn parse(value: &str) -> Option<Self> {
        Self::SUGGESTED
            .into_iter()
            .find(|category| category.id() == value)
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Finance => "finance",
            Self::Shopping => "shopping",
            Self::Social => "social",
            Self::Work => "work",
            Self::Subscriptions => "subscriptions",
            Self::Newsletters => "newsletters",
            Self::Government => "government",
            Self::Health => "health",
            Self::Unsorted => "unsorted",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Finance => "Finance",
            Self::Shopping => "Shopping",
            Self::Social => "Social",
            Self::Work => "Work",
            Self::Subscriptions => "Subscriptions",
            Self::Newsletters => "Newsletters",
            Self::Government => "Government",
            Self::Health => "Health",
            Self::Unsorted => "Unsorted",
        }
    }

    pub fn position(self) -> u32 {
        Self::SUGGESTED
            .iter()
            .position(|category| *category == self)
            .unwrap_or(0) as u32
    }
}

/// A link button. The address is `http` or `https`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GuideLink {
    pub label: String,
    pub address: String,
}

/// A section's text: one paragraph, or steps shown numbered (APP-24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "form", rename_all = "kebab-case")]
pub enum GuideBody {
    Paragraph { text: String },
    Steps { steps: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GuideSection {
    pub heading: String,
    pub body: GuideBody,
    pub links: Vec<GuideLink>,
}

/// A page a guide came from. It sits outside the sections, so a new source
/// does not read as "Our guide was updated" (GM-31).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GuideSource {
    pub label: String,
    pub address: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    pub id: String,
    pub name: String,
    pub category: Category,
    pub domains: Vec<String>,
    pub addresses: Vec<String>,
    pub sections: Vec<GuideSection>,
    /// The pages the guide came from (APP-24).
    pub sources: Vec<GuideSource>,
    /// `YYYY-MM-DD`, the day the guide was last checked against them.
    pub checked: Option<String>,
}
