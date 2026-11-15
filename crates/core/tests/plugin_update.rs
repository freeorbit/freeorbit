//! A plugin that asks for something new after an update (APP-05), and the
//! allowance for the update check (APP-20).

use std::path::Path;
use std::sync::Arc;

use freeorbit_core::{Core, CoreError, MemorySecrets};

mod stand_ins;

use stand_ins::Sample;

const BASE: &str = r#"
    id = "sample"
    name = "Sample"
    version = "0.1.0"
    story_prefix = "SM"
    summary = "A sample plugin."

    [[accounts]]
    id = "source"
    label = "Source mailbox"
    access = "read-only"

    [[hosts]]
    id = "server"
    reason = "Copy mail into the server you enter."
    user_entered = true
"#;

const NEW_HOST: &str = r#"
    [[hosts]]
    id = "calendar"
    reason = "Read your calendar server."
    user_entered = true
"#;

fn open_with(dir: &Path, toml: &str) -> Core {
    let plugin = Arc::new(Sample::new(toml));
    Core::open(dir, vec![plugin], Arc::new(MemorySecrets::default())).unwrap()
}

fn summary(core: &Core) -> freeorbit_core::PluginSummary {
    core.plugins().unwrap().remove(0)
}

fn updated() -> String {
    format!("{BASE}{NEW_HOST}").replace("0.1.0", "0.2.0")
}

#[test]
fn an_update_with_no_new_line_leaves_the_plugin_on() {
    let dir = tempfile::tempdir().unwrap();
    open_with(dir.path(), BASE).install("sample", &[]).unwrap();

    let core = open_with(dir.path(), &BASE.replace("0.1.0", "0.2.0"));
    let plugin = summary(&core);
    assert!(plugin.enabled);
    assert!(plugin.new_lines.is_empty());
}

#[test]
fn a_new_line_keeps_the_plugin_off_until_it_is_accepted() {
    let dir = tempfile::tempdir().unwrap();
    open_with(dir.path(), BASE).install("sample", &[]).unwrap();

    let core = open_with(dir.path(), &updated());
    let plugin = summary(&core);
    assert!(plugin.installed);
    assert!(!plugin.enabled);
    assert_eq!(plugin.new_lines, ["Network: Read your calendar server."]);
    assert!(core.context("sample").is_err());
    match core.set_enabled("sample", true) {
        Err(CoreError::Refused(text)) => assert!(text.contains("Accept"), "{text}"),
        other => panic!("expected a refusal, got {other:?}"),
    }

    drop(core);
    let core = open_with(dir.path(), &updated());
    assert!(!summary(&core).enabled, "refusing lasts across a restart");
    assert_eq!(summary(&core).new_lines.len(), 1);

    core.accept_new_lines("sample").unwrap();
    let plugin = summary(&core);
    assert!(plugin.enabled);
    assert!(plugin.new_lines.is_empty());

    drop(core);
    assert!(summary(&open_with(dir.path(), &updated())).enabled);
}

#[test]
fn wider_access_on_an_account_counts_as_new() {
    let dir = tempfile::tempdir().unwrap();
    open_with(dir.path(), BASE).install("sample", &[]).unwrap();

    let core = open_with(dir.path(), &BASE.replace("read-only", "read-write"));
    let plugin = summary(&core);
    assert!(!plugin.enabled);
    assert_eq!(plugin.new_lines, ["Account: Source mailbox, read-write"]);
}

#[test]
fn a_plugin_installed_before_lines_were_kept_is_not_held_back() {
    let dir = tempfile::tempdir().unwrap();
    open_with(dir.path(), BASE).install("sample", &[]).unwrap();
    let db = rusqlite::Connection::open(dir.path().join("app.sqlite")).unwrap();
    db.execute_batch("DELETE FROM approved_line; UPDATE plugin_state SET lines_recorded = 0;")
        .unwrap();
    drop(db);

    let core = open_with(dir.path(), &updated());
    assert!(summary(&core).enabled);
    assert!(summary(&core).new_lines.is_empty());
}

#[test]
fn a_plugin_that_is_not_installed_shows_no_new_lines() {
    let dir = tempfile::tempdir().unwrap();
    let core = open_with(dir.path(), BASE);
    assert!(summary(&core).new_lines.is_empty());
}

#[test]
fn the_update_check_is_off_until_the_user_allows_it() {
    // APP-01.4: with every default left, nothing calls out until the user turns it on.
    let dir = tempfile::tempdir().unwrap();
    let core = open_with(dir.path(), BASE);
    assert!(!core.update_check_allowed().unwrap());
    assert_eq!(core.last_update_check().unwrap(), None);

    core.set_update_check(true).unwrap();
    core.note_update_check().unwrap();
    drop(core);
    let core = open_with(dir.path(), BASE);
    assert!(core.update_check_allowed().unwrap());
    assert!(core.last_update_check().unwrap().is_some());
}

#[test]
fn a_new_hand_over_line_holds_the_plugin_until_it_is_accepted() {
    let dir = tempfile::tempdir().unwrap();
    open_with(dir.path(), BASE).install("sample", &[]).unwrap();

    let takes = "\n[[takes]]\nkind = \"services\"\nlabel = \"Services from Uplink\"\nfields = [\"name\"]\nfrom = [\"uplink\"]\n";
    let core = open_with(
        dir.path(),
        &format!("{BASE}{takes}").replace("0.1.0", "0.2.0"),
    );
    let plugin = summary(&core);
    assert!(!plugin.enabled);
    assert_eq!(plugin.new_lines, ["Takes: Services from Uplink"]);
    core.accept_new_lines("sample").unwrap();
    assert!(summary(&core).enabled);
}

/// `sample` with `toml`, beside a second plugin `other` that never changes.
fn open_two(dir: &Path, toml: &str) -> Core {
    let other = BASE
        .replace("\"sample\"", "\"other\"")
        .replace("\"Sample\"", "\"Other\"");
    let plugins: Vec<Arc<dyn freeorbit_plugin_api::Plugin>> =
        vec![Arc::new(Sample::new(toml)), Arc::new(Sample::new(&other))];
    Core::open(dir, plugins, Arc::new(MemorySecrets::default())).unwrap()
}

#[test]
fn launch_offers_the_last_used_journey_first_and_lists_the_other() {
    // APP-11.4, APP-11.5
    use freeorbit_core::PluginReady;
    let dir = tempfile::tempdir().unwrap();
    let core = open_two(dir.path(), BASE);
    core.install("sample", &[]).unwrap();
    core.install("other", &[]).unwrap();
    core.set_journey_place("sample", "prepare", "connect")
        .unwrap();
    core.set_journey_place("other", "ask", "").unwrap();
    let order = |core: &Core| -> Vec<(String, PluginReady)> {
        core.paused_journeys()
            .unwrap()
            .into_iter()
            .map(|j| (j.place.plugin_id, j.state))
            .collect()
    };
    assert_eq!(
        order(&core),
        [
            ("other".into(), PluginReady::On),
            ("sample".into(), PluginReady::On)
        ]
    );
    core.set_journey_place("sample", "prepare", "mail").unwrap();
    assert_eq!(
        order(&core)[0].0,
        "sample",
        "the last used is offered first"
    );
    assert_eq!(core.journey_place().unwrap().unwrap().item, "mail");

    core.set_enabled("sample", false).unwrap();
    assert_eq!(
        order(&core),
        [
            ("sample".into(), PluginReady::Off),
            ("other".into(), PluginReady::On)
        ]
    );
    assert_eq!(
        core.journey_place().unwrap().unwrap().plugin_id,
        "other",
        "Resume opens only a plugin that is on"
    );

    drop(core);
    let core = open_two(dir.path(), &updated());
    assert_eq!(order(&core)[0], ("sample".into(), PluginReady::Waiting));

    core.uninstall("sample", false).unwrap();
    assert_eq!(order(&core), [("other".into(), PluginReady::On)]);
}

#[test]
fn a_journey_of_a_plugin_this_build_does_not_ship_is_skipped() {
    // ERR-062: a folder from a build with another plugin still opens.
    let dir = tempfile::tempdir().unwrap();
    let core = open_two(dir.path(), BASE);
    core.install("sample", &[]).unwrap();
    core.install("other", &[]).unwrap();
    core.set_journey_place("other", "ask", "").unwrap();
    core.set_enabled("other", false).unwrap();
    core.set_journey_place("sample", "prepare", "").unwrap();
    drop(core);
    let core = open_with(dir.path(), BASE);
    let paused = core.paused_journeys().unwrap();
    assert_eq!(paused.len(), 1);
    assert_eq!(paused[0].place.plugin_id, "sample");
    assert_eq!(core.journey_place().unwrap().unwrap().plugin_id, "sample");
}
