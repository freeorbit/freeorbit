//! The names a user types: a source's, and a manager's for One I already use.

use freeorbit_plugin_api::PluginError;

/// The longest name a source takes, so a pasted paragraph is refused.
pub const SOURCE_NAME_MAX: usize = 80;
/// The longest manager name typed for One I already use.
pub const OWN_NAME_MAX: usize = 60;

/// The name trimmed, or a sentence saying why it cannot be one.
pub(crate) fn clean(name: &str, max: usize, empty: &str) -> Result<String, PluginError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(PluginError::Other(empty.to_owned()));
    }
    if name.chars().count() > max {
        return Err(PluginError::Other(format!(
            "Keep the name to {max} characters."
        )));
    }
    Ok(name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_trimmed_and_held_to_its_limit() {
        // TEST-091: both limits, counted in characters, not bytes.
        for max in [SOURCE_NAME_MAX, OWN_NAME_MAX] {
            assert_eq!(clean("  Ålesund  ", max, "empty").unwrap(), "Ålesund");
            assert!(clean(&"é".repeat(max), max, "empty").is_ok());
            assert!(clean(&"é".repeat(max + 1), max, "empty").is_err());
            assert_eq!(
                clean("   ", max, "Say a name.").unwrap_err().to_string(),
                "Say a name."
            );
        }
    }
}
