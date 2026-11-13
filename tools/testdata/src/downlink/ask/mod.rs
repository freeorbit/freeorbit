//! D23, kinds and the letter, and D24, send and mark sent, from `ask/`
//! (DR-06 to DR-08), with the `d23-` and `d24-` fixtures. The draft limit
//! is measured on the whole encoded `mailto:` URI (R-69).

pub(crate) mod states;

use serde_json::{json, Value};

use super::manifest::{fx, Dataset, Fx};
use super::shared::companies::MOSS;
use super::shared::{long_text, sh_names, P_UK};

pub(crate) use states::all;

fn d23() -> Value {
    json!({
        "persona": P_UK.id,
        "details": { "name": P_UK.name, "account": P_UK.shop_email, "reference": P_UK.reference },
        "asks": [["access"], ["access", "erasure"], ["correction"]],
        "correction": "SYNTHETIC: DLCANARY-D23-1",
        "sh-names": sh_names(),
        "markers": ["DLCANARY-D23-1", "DLCANARY-D23-2", "DLCANARY-D23-3", "DLCANARY-D23-4", "DLCANARY-D23-5", "DLCANARY-D23-6", "DLCANARY-D23-7", "DLCANARY-D23-8"],
    })
}

fn d24() -> Value {
    json!({
        "ways": {
            "Bright Kettle": ["email"], "Larkspur Rail": ["form"],
            "Hollin & Daughters": ["post"], "Quillon Bank": ["email", "form", "post"],
            "Moss & Pike": ["email"],
        },
        "draft_limit": 1800,
        "markers": ["DLCANARY-D24-1", "DLCANARY-D24-2", "DLCANARY-D24-3", "DLCANARY-D24-4", "DLCANARY-D24-5"],
        "local_times": ["23:30", "00:30"],
    })
}

pub const DATASETS: [Dataset; 2] = [
    Dataset {
        id: "D23",
        title: "Kinds and the letter",
        covers: &["DR-06", "DR-07"],
        starts_from: &[
            "downlink-four-not-sent",
            "downlink-gb-in-flight",
            "downlink-gb-closed-set",
            "downlink-ask-details-kept",
            "downlink-ask-moved-de-by",
            "downlink-ch-hand-kept",
            "downlink-ask-hand-edited",
            "downlink-ch-hand-kept-empty",
        ],
        data: d23,
    },
    Dataset {
        id: "D24",
        title: "Send and mark sent",
        covers: &["DR-08"],
        starts_from: &["downlink-ask-four-drafted", "downlink-gb-in-flight"],
        data: d24,
    },
];

/// Percent-encode for a `mailto:` header value (RFC 6068): all but the unreserved set.
pub fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.replace("\r\n", "\n").replace('\n', "\r\n").bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

const SUBJECT: &str = "Request for a copy of my personal data";

/// The whole `mailto:` URI for a body.
pub fn mailto(body: &str) -> String {
    format!(
        "mailto:{}?subject={}&body={}",
        MOSS.email.unwrap_or_default(),
        encode(SUBJECT),
        encode(body)
    )
}

/// A body whose whole URI is exactly `length` characters, from repeats of `unit`.
fn body_for(length: usize, unit: &str) -> String {
    let mut body = String::from("Dear Moss & Pike,\n");
    let mut units = unit.chars().cycle();
    loop {
        let next = units.next().unwrap_or('x');
        let mut longer = body.clone();
        longer.push(next);
        if mailto(&longer).len() > length {
            break;
        }
        body = longer;
    }
    // Pad with single ASCII letters to land on the length exactly.
    while mailto(&body).len() < length {
        body.push('x');
    }
    body
}

fn draft(length: usize, unit: &str) -> Value {
    let body = body_for(length, unit);
    json!({ "uri_chars": mailto(&body).len(), "body_chars": body.chars().count(), "subject": SUBJECT, "body": body })
}

/// The `d23-` and `d24-` fixtures.
pub fn fixtures() -> Vec<Fx> {
    let kept = "downlink-ask-details-kept";
    let drafted = "downlink-ask-four-drafted";
    let names: String = super::shared::SH_NAMES
        .iter()
        .map(|(_, v)| *v)
        .collect::<Vec<_>>()
        .join(" ");
    let blank_edit = format!(
        "{}\n[your name]",
        long_text("SYNTHETIC: my own long letter.", 20_000 - 12)
    );
    vec![
        fx("d23-names", "D23", "typed", kept, "fill details", "Kept and shown as typed; NFD not folded; right-to-left text stays in its own run")
            .stories(&["DR-07"]).rules(&["R-11", "R-50"]).values(json!({ "names": sh_names() })),
        fx("d23-blank", "D23", "typed", kept, "fill details", "Counts as blank; the letter names the blank")
            .stories(&["DR-07"]).rules(&["R-54"]).values(json!({ "names": ["   ", "\t", "\u{a0}"] })),
        fx("d23-huge", "D23", "typed", kept, "edit letter", "Kept whole; the letter opens")
            .stories(&["DR-07"]).rules(&["R-50"])
            .values(json!({
                "account": long_text("rhea.marlow+DLCANARY-D23-2@example.com", 5000),
                "letter": long_text("SYNTHETIC: my edit. DLCANARY-D23-3", 20_000),
            })),
        fx("d23-markup", "D23", "typed", kept, "fill details", "Plain text in the letter and in the draft")
            .stories(&["DR-07"]).rules(&["R-58"])
            .values(json!({ "references": ["TEST-<b>RM</b>-0417", "TEST-\u{202e}7140-MR", "TEST-[ref](javascript:alert(1)) DLCANARY-D23-4"] })),
        fx("d23-not-picked", "D23", "stored", kept, "open draft", "Only a picked detail lands; an unpicked one reaches neither the letter nor a draft")
            .stories(&["DR-07"]).rules(&["R-68"])
            .values(json!({ "offered": { "name": P_UK.name, "account": P_UK.shop_email, "reference": P_UK.reference }, "picks": [["name"], ["account"], ["reference"], ["name", "account", "reference"], []] })),
        fx("d23-moved-twice", "D23", "stored", "downlink-ask-moved-de-by", "change where I live", "Unsent letters end on UK GDPR; the sent one never changes; the DLCANARY-D23-5 edit is kept")
            .stories(&["DR-02", "DR-07"]).rules(&["R-34"]).values(json!({ "moves": [["DE", "DE-BY"], ["GB", null]] })),
        fx("d23-bracket", "D23", "stored", kept, "copy letter", "Each template blank left in is named before copy, draft, or form; other brackets are left alone")
            .stories(&["DR-07"]).rules(&["R-90", "R-50"])
            .values(json!({
                "left_in": "[your name]", "end_of_huge_edit": blank_edit,
                "by_hand": ["[customer number]", "[sic]", "[1]"],
                "full_width": "［your name］", "unclosed": "[your name",
            })),
        fx("d24-draft-limit", "D24", "stored", drafted, "open draft", "1,800 opens whole; 1,801 opens with the subject only and says to paste; the clipboard already holds the whole letter")
            .stories(&["DR-08"]).rules(&["R-41", "R-69", "R-70"])
            .values(json!({
                "to": MOSS.email, "ascii_1800": draft(1800, "SYNTHETIC letter text "),
                "ascii_1801": draft(1801, "SYNTHETIC letter text "),
                "names_1800": draft(1800, &names), "names_1801": draft(1801, &names),
            })),
        fx("d24-draft-chars", "D24", "stored", drafted, "open draft", "The fake mail app decodes the letter back byte for byte")
            .stories(&["DR-08"]).rules(&["R-41", "R-50"])
            .values({
                let subject = "Data & you? 100% #1 ☕";
                let body = "Line one & two?\r\n100% sure #hash\nEmoji 🚀 and مرحبا\nDLCANARY-D24-5";
                json!({ "subject": subject, "body": body, "encoded_subject": encode(subject), "encoded_body": encode(body) })
            }),
        fx("d24-day-edge", "D24", "date", drafted, "mark sent", "The default date is the local day both times")
            .stories(&["DR-08"]).rules(&["R-60"])
            .values(json!({ "local": ["2026-05-13T23:30", "2026-05-14T00:30"], "utc": ["2026-05-13T21:30Z", "2026-05-13T22:30Z"], "default": ["2026-05-13", "2026-05-14"] })),
        fx("d24-date-edge", "D24", "typed", drafted, "mark sent", "Past dates kept as entered; 2026-05-15 refused with the reason")
            .stories(&["DR-08", "DR-10"]).rules(&["R-46"])
            .values(json!({ "kept": ["2025-12-31", "2026-01-31", "2026-03-29"], "refused": ["2026-05-15"] })),
        fx("d24-after-event", "D24", "typed", "downlink-gb-in-flight", "correct sent date", "The first two kept; 2026-04-23, after the acknowledgement, refused with the reason")
            .stories(&["DR-08"]).rules(&["R-34"])
            .values(json!({ "company": MOSS.name, "kept": ["2026-04-19", "2026-04-22"], "refused": ["2026-04-23"], "acknowledged": "2026-04-22" })),
        fx("d24-twice", "D24", "stored", drafted, "mark sent", "One sent event; after a restart, sent or not sent, never half")
            .stories(&["DR-08"]).rules(&["R-34"])
            .values(json!({ "steps": ["Mark Bright Kettle sent twice", "Quit between the dialog and its save, then restart"] })),
        fx("d24-bad-form", "D24", "unit", "", "open form", "The fake browser gets no call")
            .stories(&["DR-08"]).rules(&["R-43"])
            .values(json!({ "forms": ["http://larkspurrail.test/privacy/request", "javascript:alert(1)", "larkspurrail.test/privacy/request"] })),
    ]
}

#[cfg(test)]
mod tests;
