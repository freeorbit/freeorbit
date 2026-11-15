//! The hand-over between two plugins (APP-37).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use freeorbit_core::{Core, CoreError, HandoverApproved, MemorySecrets, PermissionError};
use freeorbit_plugin_api::{
    HandoverFields, HandoverItem, HandoverReceipt, Manifest, Plugin, PluginContext, PluginError,
};

/// Sends two items, each with a field the receiver did not declare.
struct Sender(Manifest);

/// Keeps every copy it is given.
struct Receiver(Manifest, Mutex<Vec<(String, Vec<HandoverFields>)>>);

fn fields(pairs: &[(&str, &[&str])]) -> HandoverFields {
    pairs
        .iter()
        .map(|(key, values)| {
            (
                key.to_string(),
                values.iter().map(|v| v.to_string()).collect(),
            )
        })
        .collect::<BTreeMap<_, _>>()
}

impl Plugin for Sender {
    fn manifest(&self) -> &Manifest {
        &self.0
    }

    fn handover_offer(
        &self,
        _ctx: &PluginContext,
        _kind: &str,
    ) -> Result<Vec<HandoverItem>, PluginError> {
        Ok(vec![
            HandoverItem {
                key: "a".into(),
                fields: fields(&[
                    ("name", &["Alpha"]),
                    ("domains", &["alpha.test"]),
                    ("status", &["done"]),
                ]),
                ticked: true,
                note: None,
            },
            HandoverItem {
                key: "b".into(),
                fields: fields(&[
                    ("name", &["Beta"]),
                    ("domains", &[]),
                    ("status", &["skipped"]),
                ]),
                ticked: false,
                note: Some("skipped".into()),
            },
        ])
    }
}

impl Plugin for Receiver {
    fn manifest(&self) -> &Manifest {
        &self.0
    }

    fn handover_receive(
        &self,
        _ctx: &PluginContext,
        _kind: &str,
        from: &str,
        _day: &str,
        items: &[HandoverFields],
    ) -> Result<HandoverReceipt, PluginError> {
        self.1
            .lock()
            .unwrap()
            .push((from.to_owned(), items.to_vec()));
        Ok(HandoverReceipt {
            added: items.len() as u32,
            already: 0,
        })
    }
}

fn manifest(id: &str, extra: &str) -> Manifest {
    Manifest::from_toml(&format!(
        "id = \"{id}\"\nname = \"{id} name\"\nversion = \"0.1.0\"\nstory_prefix = \"SM\"\nsummary = \"s\"\n{extra}"
    ))
    .unwrap()
}

const DAY: &str = "2026-11-04";

const SENDS: &str = "[[hands_over]]\nkind = \"services\"\nlabel = \"Services\"\nfields = [\"name\", \"domains\", \"status\"]\n";
const RECEIVES: &str =
    "[[takes]]\nkind = \"services\"\nlabel = \"Services\"\nfields = [\"domains\", \"name\"]\n";

/// What the dialog shows for each key, as the offer gives it.
fn approve(core: &Core, keys: &[&str]) -> Vec<HandoverApproved> {
    core.handover_offer("from", "to", "services")
        .unwrap()
        .items
        .into_iter()
        .filter(|item| keys.contains(&item.key.as_str()))
        .map(|item| HandoverApproved {
            key: item.key,
            fields: item.fields,
        })
        .collect()
}

/// An item as a forged page might send it.
fn forged(key: &str) -> HandoverApproved {
    HandoverApproved {
        key: key.into(),
        fields: fields(&[("name", &["Alpha"]), ("domains", &["alpha.test"])]),
    }
}

fn open(dir: &std::path::Path, receives: &str) -> (Core, Arc<Receiver>) {
    let receiver = Arc::new(Receiver(manifest("to", receives), Mutex::default()));
    let plugins: Vec<Arc<dyn Plugin>> =
        vec![Arc::new(Sender(manifest("from", SENDS))), receiver.clone()];
    let core = Core::open(dir, plugins, Arc::new(MemorySecrets::default())).unwrap();
    (core, receiver)
}

#[test]
fn the_receiver_gets_only_ticked_items_and_shared_fields_once() {
    // APP-37.4, R-APP-36: one copy, only what was ticked and shown.
    let dir = tempfile::tempdir().unwrap();
    let (core, receiver) = open(dir.path(), RECEIVES);
    core.install("from", &[]).unwrap();
    core.install("to", &[]).unwrap();

    let targets = core.handover_targets("from").unwrap();
    assert_eq!(targets.len(), 1);
    assert_eq!(
        (targets[0].to.as_str(), targets[0].kind.as_str()),
        ("to", "services")
    );

    let offer = core.handover_offer("from", "to", "services").unwrap();
    assert_eq!(offer.fields, ["name", "domains"]);
    assert!(offer
        .items
        .iter()
        .all(|item| !item.fields.contains_key("status")));
    assert!(!offer.items[1].ticked);

    let sent = core
        .handover_send("from", "to", "services", &approve(&core, &["a"]), DAY)
        .unwrap();
    assert_eq!(sent.sent, 1);
    let got = receiver.1.lock().unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].0, "from");
    assert_eq!(
        got[0].1,
        vec![fields(&[
            ("name", &["Alpha"]),
            ("domains", &["alpha.test"])
        ])]
    );
}

#[test]
fn a_receiver_that_is_off_or_missing_is_no_target() {
    let dir = tempfile::tempdir().unwrap();
    let (core, receiver) = open(dir.path(), RECEIVES);
    core.install("from", &[]).unwrap();
    assert!(core.handover_targets("from").unwrap().is_empty());
    assert!(core
        .handover_send("from", "to", "services", &[forged("a")], DAY)
        .is_err());

    core.install("to", &[]).unwrap();
    core.set_enabled("to", false).unwrap();
    assert!(core.handover_targets("from").unwrap().is_empty());
    assert!(matches!(
        core.handover_offer("from", "to", "services"),
        Err(CoreError::Permission(PermissionError::TurnedOff(_)))
    ));
    assert!(receiver.1.lock().unwrap().is_empty());
}

#[test]
fn a_receiver_turned_off_or_uninstalled_after_the_preview_gets_nothing() {
    // APP-37.8
    for uninstall in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let (core, receiver) = open(dir.path(), RECEIVES);
        core.install("from", &[]).unwrap();
        core.install("to", &[]).unwrap();
        let approved = approve(&core, &["a"]);
        if uninstall {
            core.uninstall("to", false).unwrap();
        } else {
            core.set_enabled("to", false).unwrap();
        }
        assert!(
            core.handover_send("from", "to", "services", &approved, DAY)
                .is_err(),
            "uninstalled: {uninstall}"
        );
        assert!(receiver.1.lock().unwrap().is_empty(), "nothing passes");
    }
}

#[test]
fn a_kind_outside_both_declarations_is_refused() {
    // APP-37.5
    let dir = tempfile::tempdir().unwrap();
    let (core, receiver) = open(dir.path(), "");
    core.install("from", &[]).unwrap();
    core.install("to", &[]).unwrap();
    assert!(core.handover_targets("from").unwrap().is_empty());
    for result in [
        core.handover_offer("from", "to", "services").map(|_| ()),
        core.handover_send("from", "to", "services", &[forged("a")], DAY)
            .map(|_| ()),
        core.handover_send("from", "to", "contacts", &[forged("a")], DAY)
            .map(|_| ()),
        core.handover_send("to", "from", "services", &[forged("a")], DAY)
            .map(|_| ()),
    ] {
        assert!(matches!(
            result,
            Err(CoreError::Permission(
                PermissionError::HandoverNotDeclared { .. }
            ))
        ));
    }
    assert!(receiver.1.lock().unwrap().is_empty());
}

#[test]
fn a_key_the_sender_does_not_offer_refuses_the_whole_send() {
    let dir = tempfile::tempdir().unwrap();
    let (core, receiver) = open(dir.path(), RECEIVES);
    core.install("from", &[]).unwrap();
    core.install("to", &[]).unwrap();
    let result = core.handover_send(
        "from",
        "to",
        "services",
        &[forged("a"), forged("forged")],
        DAY,
    );
    assert!(matches!(result, Err(CoreError::Refused(_))));
    assert!(matches!(
        core.handover_send("from", "to", "services", &[], DAY),
        Err(CoreError::Refused(_))
    ));
    assert!(matches!(
        core.handover_send("from", "to", "services", &[forged("a")], "4 Nov"),
        Err(CoreError::Refused(_))
    ));
    assert!(receiver.1.lock().unwrap().is_empty());
}

#[test]
fn fields_other_than_the_user_saw_refuse_the_send() {
    // APP-37.2, R-APP-36: nothing passes but what was shown and approved.
    let dir = tempfile::tempdir().unwrap();
    let (core, receiver) = open(dir.path(), RECEIVES);
    core.install("from", &[]).unwrap();
    core.install("to", &[]).unwrap();
    let mut seen = approve(&core, &["a"]);
    seen[0]
        .fields
        .insert("domains".into(), vec!["other.test".into()]);
    assert!(matches!(
        core.handover_send("from", "to", "services", &seen, DAY),
        Err(CoreError::Refused(_))
    ));
    assert!(receiver.1.lock().unwrap().is_empty());
}

#[test]
fn a_pair_with_no_shared_field_or_another_sender_is_no_target() {
    for takes in [
        "[[takes]]\nkind = \"services\"\nlabel = \"S\"\nfields = [\"note\"]\n",
        "[[takes]]\nkind = \"services\"\nlabel = \"S\"\nfields = [\"name\"]\nfrom = [\"someone-else\"]\n",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (core, _receiver) = open(dir.path(), takes);
        core.install("from", &[]).unwrap();
        core.install("to", &[]).unwrap();
        assert!(core.handover_targets("from").unwrap().is_empty(), "{takes}");
        assert!(matches!(
            core.handover_offer("from", "to", "services"),
            Err(CoreError::Permission(PermissionError::HandoverNotDeclared { .. }))
        ));
    }
}

#[test]
fn a_named_sender_is_a_target() {
    let dir = tempfile::tempdir().unwrap();
    let takes =
        "[[takes]]\nkind = \"services\"\nlabel = \"S\"\nfields = [\"name\"]\nfrom = [\"from\"]\n";
    let (core, _receiver) = open(dir.path(), takes);
    core.install("from", &[]).unwrap();
    core.install("to", &[]).unwrap();
    assert_eq!(core.handover_targets("from").unwrap().len(), 1);
}
