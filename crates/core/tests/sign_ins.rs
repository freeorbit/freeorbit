//! Remove the saved sign-ins (APP-49).

use std::sync::Arc;

use freeorbit_core::{Core, MemorySecrets, SecretStore, SignIn};
use freeorbit_plugin_api::{Plugin, SecretError};

mod stand_ins;

use stand_ins::Sample;

fn sample() -> Arc<dyn Plugin> {
    Arc::new(Sample::new(
        r#"
        id = "sample"
        name = "Sample"
        version = "0.1.0"
        story_prefix = "SM"
        summary = "A sample plugin."

        [[secrets]]
        id = "mail-password"
        label = "the mail password"
        used_for = "read mail"

        [[secrets]]
        id = "box-password"
        label = "the box password"
        used_for = "copy to the box"
        "#,
    ))
}

/// A keychain that keeps one key whatever is asked, as a locked one would.
#[derive(Default)]
struct Refusing {
    inner: MemorySecrets,
}

impl SecretStore for Refusing {
    fn get(&self, service: &str, key: &str) -> Result<Option<String>, SecretError> {
        self.inner.get(service, key)
    }
    fn set(&self, service: &str, key: &str, value: &str) -> Result<(), SecretError> {
        self.inner.set(service, key, value)
    }
    fn delete(&self, service: &str, key: &str) -> Result<(), SecretError> {
        if key == "box-password" {
            return Err(SecretError::Unavailable("locked".into()));
        }
        self.inner.delete(service, key)
    }
}

fn saved(dir: &std::path::Path, secrets: Arc<dyn SecretStore>) -> Core {
    let core = Core::open(dir, vec![sample()], secrets).unwrap();
    core.install("sample", &[]).unwrap();
    let ctx = core.context("sample").unwrap();
    ctx.set_secret("mail-password", "dlph-test-mail-0001")
        .unwrap();
    ctx.set_secret("box-password", "dlph-test-box-0001")
        .unwrap();
    ctx.set_secret("undeclared", "dlph-test-other-0001")
        .unwrap();
    core
}

fn named(owner: &str, label: &str) -> (String, String) {
    (owner.into(), label.into())
}

fn names(saved: &[SignIn]) -> Vec<(String, String)> {
    saved
        .iter()
        .map(|s| (s.owner.clone(), s.label.clone()))
        .collect()
}

// APP-49.2: each sign-in by name, and what stops until the user signs in again.
#[test]
fn sign_ins_are_named_from_the_manifest_with_what_stops() {
    let dir = tempfile::tempdir().unwrap();
    let core = saved(dir.path(), Arc::new(MemorySecrets::default()));
    let sign_ins = core.sign_ins().unwrap();
    assert_eq!(
        names(&sign_ins.saved),
        vec![
            named("Sample", "the box password"),
            named("Sample", "the mail password"),
            named("Sample", "a saved sign-in"),
        ]
    );
    assert_eq!(
        sign_ins.stops,
        vec!["Sample cannot copy to the box or read mail"]
    );
    let mut ids: Vec<&str> = sign_ins.saved.iter().map(|s| s.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 3, "each has its own id (UI-047)");
}

// APP-49.3: only the entries the app noted go; another app's entry stays.
#[test]
fn remove_all_takes_only_what_the_app_saved() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(MemorySecrets::default());
    store
        .set("another-app", "token", "dlph-test-not-ours-0001")
        .unwrap();
    let core = saved(dir.path(), store.clone());

    let done = core.remove_sign_ins().unwrap();
    assert_eq!(done.removed, 3);
    assert!(done.kept.is_empty());
    assert!(
        core.sign_ins().unwrap().saved.is_empty(),
        "the notes go with the entries"
    );
    assert_eq!(
        store.get("freeorbit.sample", "mail-password").unwrap(),
        None
    );
    assert_eq!(
        store.get("another-app", "token").unwrap().as_deref(),
        Some("dlph-test-not-ours-0001"),
        "nothing else in the keychain is touched"
    );
}

// APP-49.4, APP-49.5: one the keychain keeps is named with why, the others
// still go, and the data stays.
#[test]
fn a_sign_in_the_keychain_keeps_is_named_and_the_rest_go() {
    let dir = tempfile::tempdir().unwrap();
    let core = saved(dir.path(), Arc::new(Refusing::default()));

    let done = core.remove_sign_ins().unwrap();
    assert_eq!(done.removed, 2);
    assert_eq!(done.kept.len(), 1);
    assert_eq!(
        names(std::slice::from_ref(&done.kept[0].sign_in)),
        vec![named("Sample", "the box password")]
    );
    assert!(
        done.kept[0].reason.contains("locked"),
        "{}",
        done.kept[0].reason
    );
    assert_eq!(
        names(&core.sign_ins().unwrap().saved),
        vec![named("Sample", "the box password")]
    );
    assert!(
        core.plugins().unwrap()[0].installed,
        "the plugin and its data stay"
    );
}
