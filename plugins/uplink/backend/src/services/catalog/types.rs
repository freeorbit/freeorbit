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

    /// The categories the suggested order puts first, whose group is marked
    /// "Suggested first" (GM-15, MOD-329).
    pub const LEADS: [Category; 3] = [Category::Finance, Category::Government, Category::Health];

    /// Whether its services are key: counted in the Guides tab's "to find"
    /// and the checklist's progress line, and ticked first (D-GM-236,
    /// D-GM-237). The six whose guides also cover Other emails (GM-36.4).
    pub fn is_key(self) -> bool {
        matches!(
            self,
            Self::Finance
                | Self::Government
                | Self::Health
                | Self::Work
                | Self::Social
                | Self::Subscriptions
        )
    }

    /// The category with this id.
    pub fn parse(value: &str) -> Option<Self> {
        Self::SUGGESTED
            .into_iter()
            .find(|category| category.id() == value)
    }

    /// The category's id, as files and settings name it.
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

    /// The category's name, as the checklist shows it.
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

    /// The category's place in the suggested order, Finance first.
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

/// One of a guide's four tasks, shown as a tab in this order (GM-16).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Type,
)]
#[serde(rename_all = "kebab-case")]
pub enum TaskId {
    ChangeEmail,
    OtherEmails,
    Unsubscribe,
    DeleteAccount,
}

impl TaskId {
    pub const ALL: [TaskId; 4] = [
        TaskId::ChangeEmail,
        TaskId::OtherEmails,
        TaskId::Unsubscribe,
        TaskId::DeleteAccount,
    ];

    /// The task's id, as files and settings name it.
    pub fn id(self) -> &'static str {
        match self {
            Self::ChangeEmail => "change-email",
            Self::OtherEmails => "other-emails",
            Self::Unsubscribe => "unsubscribe",
            Self::DeleteAccount => "delete-account",
        }
    }

    /// The task's name, as its tab shows it.
    pub fn label(self) -> &'static str {
        match self {
            Self::ChangeEmail => "Change email",
            Self::OtherEmails => "Other emails",
            Self::Unsubscribe => "Unsubscribe",
            Self::DeleteAccount => "Delete account",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|task| task.id() == value)
    }

    /// Only these two are ever suggested (GM-34).
    pub fn can_be_suggested(self) -> bool {
        matches!(self, Self::ChangeEmail | Self::Unsubscribe)
    }
}

/// What our guide holds for one task besides Change email (GM-16).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskGuide {
    /// Sections from pages that cover the task, with their sources.
    Covered {
        sections: Vec<GuideSection>,
        sources: Vec<GuideSource>,
        checked: Option<String>,
    },
    /// The pages behind the guide do not cover this task.
    NotCovered,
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
    /// Our guide for the other three tasks, where the file has one. The
    /// sections above are the Change email task.
    pub tasks: Vec<(TaskId, TaskGuide)>,
    /// The task the guide names as suggested, when it may be (GM-34).
    pub suggested: Option<TaskId>,
    /// The service's help page, for a task our sources do not cover.
    pub help: Option<String>,
}

impl Service {
    /// Our guide for a task other than Change email. None when we have none.
    pub fn task(&self, task: TaskId) -> Option<&TaskGuide> {
        self.tasks
            .iter()
            .find(|(id, _)| *id == task)
            .map(|(_, guide)| guide)
    }
}

#[cfg(test)]
mod tests {
    use super::Category;

    // D-GM-236: the six categories whose guides cover Other emails are key.
    #[test]
    fn key_categories_are_the_six_that_ask_other_emails() {
        let key: Vec<&str> = Category::SUGGESTED
            .into_iter()
            .filter(|category| category.is_key())
            .map(Category::id)
            .collect();
        assert_eq!(
            key,
            [
                "finance",
                "government",
                "health",
                "subscriptions",
                "social",
                "work"
            ]
        );
    }
}
