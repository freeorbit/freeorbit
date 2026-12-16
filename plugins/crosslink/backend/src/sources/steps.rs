//! The steps a source reaches, one enum, so a step name is checked when the
//! code compiles (MOD-434). The schema's check lists the same names.

use serde::Serialize;
use specta::Type;

/// One step of a source's journey, in the order the journey takes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
#[serde(rename = "CrosslinkStep")]
pub enum Step {
    Exported,
    Imported,
    Checked,
    Passkeys,
    ExportDeleted,
    Codes,
    Removed,
    Ended,
}

impl Step {
    pub const ALL: [Step; 8] = [
        Step::Exported,
        Step::Imported,
        Step::Checked,
        Step::Passkeys,
        Step::ExportDeleted,
        Step::Codes,
        Step::Removed,
        Step::Ended,
    ];

    /// The name the schema stores.
    pub fn as_str(self) -> &'static str {
        match self {
            Step::Exported => "exported",
            Step::Imported => "imported",
            Step::Checked => "checked",
            Step::Passkeys => "passkeys",
            Step::ExportDeleted => "export-deleted",
            Step::Codes => "codes",
            Step::Removed => "removed",
            Step::Ended => "ended",
        }
    }

    /// The step a stored name is, or None for a name the schema never holds.
    pub fn parse(name: &str) -> Option<Step> {
        Step::ALL.into_iter().find(|s| s.as_str() == name)
    }
}

#[cfg(test)]
mod tests {
    use super::Step;

    #[test]
    fn every_step_reads_back_from_its_name_and_the_schema_lists_each() {
        let schema = include_str!("../../migrations/0001-schema.sql");
        for step in Step::ALL {
            assert_eq!(Step::parse(step.as_str()), Some(step));
            assert!(schema.contains(&format!("'{}'", step.as_str())), "{step:?}");
        }
        assert_eq!(Step::parse("exportdeleted"), None);
    }
}
