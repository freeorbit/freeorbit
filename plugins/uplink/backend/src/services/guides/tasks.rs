//! What a Guides run asks for one service, and what it is estimated to cost
//! (GM-36, D-GM-057, D-GM-121).

use crate::services::catalog::{Category, TaskId};

/// The tasks a category asks: Change email for all but Newsletters, and Other
/// emails for the categories where addresses kept apart matter (GM-36.4).
pub fn tasks_for(category: Category) -> Vec<TaskId> {
    match category {
        Category::Newsletters => Vec::new(),
        Category::Finance
        | Category::Government
        | Category::Health
        | Category::Work
        | Category::Social
        | Category::Subscriptions => vec![TaskId::ChangeEmail, TaskId::OtherEmails],
        Category::Shopping | Category::Unsorted => vec![TaskId::ChangeEmail],
    }
}

/// A Find new service's estimate in cents: 6, plus 2 for each task past the
/// first (D-GM-121). The user's own average replaces it after 10 services.
pub fn fixed_estimate_cents(tasks: usize) -> u32 {
    match tasks {
        0 => 0,
        n => 6 + 2 * (n as u32 - 1),
    }
}

/// The estimate once the user's runs hold this many services.
pub const OWN_AVERAGE_AFTER: usize = 10;

#[cfg(test)]
mod tests {
    use super::*;

    // GM-36.4: which tasks each category asks.
    #[test]
    fn each_category_asks_its_tasks() {
        for (category, tasks) in [
            (Category::Newsletters, 0),
            (Category::Shopping, 1),
            (Category::Unsorted, 1),
            (Category::Finance, 2),
            (Category::Government, 2),
            (Category::Health, 2),
            (Category::Work, 2),
            (Category::Social, 2),
            (Category::Subscriptions, 2),
        ] {
            assert_eq!(tasks_for(category).len(), tasks, "{category:?}");
        }
        assert_eq!(tasks_for(Category::Finance)[0], TaskId::ChangeEmail);
    }

    // D-GM-121: 6 cents, plus 2 a task past one.
    #[test]
    fn the_fixed_estimate_grows_by_task() {
        assert_eq!(fixed_estimate_cents(0), 0);
        assert_eq!(fixed_estimate_cents(1), 6);
        assert_eq!(fixed_estimate_cents(2), 8);
        assert_eq!(fixed_estimate_cents(3), 10);
    }
}
