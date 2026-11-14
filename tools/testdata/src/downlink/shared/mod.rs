//! The shared spec of `docs/plugins/downlink/test-data/shared/`: the seed,
//! today, the four personas, the test company list, the size profiles, and
//! the journey states more than one flow area starts from. Every state is
//! built through core and plugin calls, never raw SQL.

pub mod companies;
pub mod sizes;
pub(crate) mod states;

use freeorbit_core::{Core, CoreError};
use freeorbit_downlink as downlink;
use freeorbit_plugin_api::PluginError;

use downlink::{CloseOutcome, Date, Details, EventKind, RightId, SentBy};

use self::companies::Entry;

pub(crate) const DOWNLINK: &str = downlink::ID;

/// The spec's default seed (R-DR-16).
pub const SEED: u64 = 4417;
/// Today in every dataset unless a state names another (R-DR-20).
pub const TODAY: &str = "2026-05-14";
/// The time zone today is read in (R-DR-60).
pub const TIME_ZONE: &str = "Europe/Berlin";

/// The spec's seed when the caller gives the crate's default.
pub fn seed_or_default(seed: u64) -> u64 {
    if seed == crate::DEFAULT_SEED {
        SEED
    } else {
        seed
    }
}

/// One persona of `shared/personas.md`.
pub struct Persona {
    pub id: &'static str,
    pub name: &'static str,
    pub country: &'static str,
    pub state: Option<&'static str>,
    pub email: &'static str,
    pub shop_email: Option<&'static str>,
    pub reference: &'static str,
}

pub const P_UK: Persona = Persona {
    id: "p-uk",
    name: "Rhea Marlow",
    country: "GB",
    state: None,
    email: "rhea.marlow@example.com",
    shop_email: Some("rhea.marlow+shop@example.com"),
    reference: "TEST-RM-0417",
};
pub const P_EU: Persona = Persona {
    id: "p-eu",
    name: "Małgorzata Kühn-Wiśniewska",
    country: "DE",
    state: Some("DE-BY"),
    email: "malgorzata.kuehn@example.org",
    shop_email: Some("m.kuehn+shop@example.org"),
    reference: "TEST-MK-0001",
};
pub const P_EEA: Persona = Persona {
    id: "p-eea",
    name: "Ingrid Ødegård",
    country: "NO",
    state: None,
    email: "ingrid.odegard@example.net",
    shop_email: None,
    reference: "TEST-IO-0002",
};
pub const P_OUT: Persona = Persona {
    id: "p-out",
    name: "Lukas Brändli",
    country: "CH",
    state: None,
    email: "lukas.braendli@example.com",
    shop_email: None,
    reference: "",
};

/// Fixture `sh-names` of `shared/personas.md`: my name and typed company names.
pub const SH_NAMES: [(&str, &str); 10] = [
    ("Greek", "Ελένη Καραγιάννη"),
    ("Irish", "Aoife Ní Bhraonáin"),
    ("Right to left", "نور الهدى"),
    ("Combining marks, NFD", "Ku\u{308}hn"),
    ("CJK", "山田 花子"),
    ("Emoji", "Bright Kettle ☕"),
    ("Formula start =", "=Moss & Pike"),
    ("Formula start +", "+Pike"),
    ("Formula start -", "-Pike"),
    ("Formula start @", "@Pike"),
];

/// `sh-names` as fixture values.
pub fn sh_names() -> serde_json::Value {
    SH_NAMES
        .iter()
        .map(|(variant, value)| serde_json::json!({ "variant": variant, "value": value }))
        .collect()
}

/// A persona's details for a letter, with no reference.
pub fn details(persona: &Persona) -> Details {
    Details {
        name: persona.name.into(),
        account: persona.email.into(),
        reference: String::new(),
    }
}

/// A fixed date from the spec.
pub fn day(text: &str) -> Date {
    text.parse().expect("a fixed date")
}

pub(crate) fn other(message: impl Into<String>) -> CoreError {
    PluginError::Other(message.into()).into()
}

/// Downlink installed, the privacy promise accepted, nothing else. Uplink is
/// installed too, untouched, as the built-in a real install has, so the
/// sidebar lists it above Downlink as every frame draws it (D-DR-056).
pub fn fresh(core: &Core) -> Result<(), CoreError> {
    crate::scenarios::fresh(core)?;
    core.install(freeorbit_uplink::ID, &[])?;
    core.install(DOWNLINK, &[])
}

/// Where a persona lives set, on Prepare.
pub fn live_as(core: &Core, persona: &Persona) -> Result<(), CoreError> {
    fresh(core)?;
    let ctx = core.context(DOWNLINK)?;
    ctx.start_journey()?;
    downlink::set_residence(&ctx, persona.country, persona.state)?;
    core.set_journey_place(DOWNLINK, "prepare", "")?;
    Ok(())
}

/// Open the app on the Requests list.
pub fn on_requests(core: &Core) -> Result<(), CoreError> {
    core.set_journey_place(DOWNLINK, "requests", "")?;
    Ok(())
}

/// Put a test-list entry on my list, as my own company with the list's
/// contact: the plugin cannot load the test list in place of the shipped one.
pub fn add(core: &Core, entry: &Entry) -> Result<u32, CoreError> {
    add_own(
        core,
        entry.name,
        entry.email.unwrap_or_default(),
        entry.form.unwrap_or_default(),
        entry.postal.unwrap_or_default(),
    )
}

/// Add a company of my own and return its id; one of that name already there is reused.
pub fn add_own(
    core: &Core,
    name: &str,
    email: &str,
    form: &str,
    postal: &str,
) -> Result<u32, CoreError> {
    let own = downlink::OwnCompany {
        name: name.into(),
        email: email.into(),
        form: form.into(),
        postal: postal.into(),
    };
    match downlink::save_own(&core.context(DOWNLINK)?, None, &own, day(TODAY))? {
        downlink::OwnSaved::Saved { company, .. } | downlink::OwnSaved::Existing { company } => {
            Ok(company.id)
        }
        downlink::OwnSaved::Problems { problems } => Err(other(format!("{name}: {problems:?}"))),
    }
}

/// The id of the company of this name on my list.
pub fn company_id(core: &Core, name: &str) -> Result<u32, CoreError> {
    downlink::my_companies(&core.context(DOWNLINK)?)?
        .into_iter()
        .find(|company| company.name == name)
        .map(|company| company.id)
        .ok_or_else(|| other(format!("{name} is not on the list")))
}

/// The id of the latest request to the company of this name.
pub fn request_of(core: &Core, name: &str) -> Result<u32, CoreError> {
    downlink::requests(&core.context(DOWNLINK)?, day(TODAY))?
        .into_iter()
        .filter(|row| row.company.name == name)
        .filter_map(|row| row.request)
        .max()
        .ok_or_else(|| other(format!("{name} has no request")))
}

/// One thing the company did, or I did, after the letter went.
pub struct Mark {
    pub kind: EventKind,
    pub on: &'static str,
    pub note: String,
    pub value: Option<String>,
    /// For Answered: the ticks, or None for every item.
    pub ticks: Option<Vec<u32>>,
    pub letter: Option<String>,
}

/// A mark of `kind` on a day, with nothing else.
pub fn at(kind: EventKind, on: &'static str) -> Mark {
    Mark {
        kind,
        on,
        note: String::new(),
        value: None,
        ticks: None,
        letter: None,
    }
}

impl Mark {
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn ticks(mut self, ticks: &[u32]) -> Self {
        self.ticks = Some(ticks.to_vec());
        self
    }

    pub fn letter(mut self, letter: impl Into<String>) -> Self {
        self.letter = Some(letter.into());
        self
    }
}

/// One request as far as a state takes it.
pub struct Ask {
    pub rights: Vec<RightId>,
    pub correction: String,
    /// None leaves the details blank.
    pub details: Option<Details>,
    /// Text added under the template, which makes the letter edited.
    pub added: Option<String>,
    /// The whole letter in my own words.
    pub letter: Option<String>,
    /// The day the letter was written, when it is not sent.
    pub written: &'static str,
    pub sent: Option<(&'static str, SentBy)>,
    pub received: Option<&'static str>,
    pub marks: Vec<Mark>,
    /// Closed on a day, with a note and the check for an erasure.
    pub close: Option<(CloseOutcome, &'static str, String, Option<&'static str>)>,
}

/// An access request for `persona` sent by `by` on `sent`.
pub fn sent(persona: &Persona, on: &'static str, by: SentBy) -> Ask {
    Ask {
        sent: Some((on, by)),
        written: on,
        ..drafted(persona)
    }
}

/// An access request for `persona`, its letter drafted today, not sent.
pub fn drafted(persona: &Persona) -> Ask {
    Ask {
        rights: vec![RightId::Access],
        correction: String::new(),
        details: Some(details(persona)),
        added: None,
        letter: None,
        written: TODAY,
        sent: None,
        received: None,
        marks: Vec::new(),
        close: None,
    }
}

impl Ask {
    pub fn rights(mut self, rights: &[RightId]) -> Self {
        self.rights = rights.to_vec();
        self
    }

    pub fn added(mut self, text: impl Into<String>) -> Self {
        self.added = Some(text.into());
        self
    }

    pub fn mark(mut self, mark: Mark) -> Self {
        self.marks.push(mark);
        self
    }

    pub fn close(
        mut self,
        outcome: CloseOutcome,
        on: &'static str,
        note: impl Into<String>,
        check: Option<&'static str>,
    ) -> Self {
        self.close = Some((outcome, on, note.into(), check));
        self
    }
}

/// Make the request on a company and take it as far as `ask` says. Returns its id.
pub fn ask(core: &Core, company: u32, ask: Ask) -> Result<u32, CoreError> {
    let ctx = core.context(DOWNLINK)?;
    let today = day(TODAY);
    let written = day(ask.written);
    let id = downlink::start_request(&ctx, company, written)?;
    downlink::set_rights(&ctx, id, &ask.rights, &ask.correction, written)?;
    if let Some(details) = &ask.details {
        downlink::set_details(&ctx, id, details, written)?;
    }
    if let Some(added) = &ask.added {
        let template = downlink::request(&ctx, id, written)?.letter;
        downlink::set_letter(&ctx, id, Some(&format!("{template}\n{added}")), written)?;
    }
    if let Some(letter) = &ask.letter {
        downlink::set_letter(&ctx, id, Some(letter), written)?;
    }
    let Some((on, by)) = ask.sent else {
        return Ok(id);
    };
    downlink::mark_sent(&ctx, id, day(on), by, today)?;
    if let Some(received) = ask.received {
        downlink::set_dates(&ctx, id, day(on), Some(day(received)), today)?;
    }
    for one in ask.marks {
        record(core, id, one)?;
    }
    if let Some((outcome, on, note, check)) = ask.close {
        downlink::close(&ctx, id, outcome, &note, check.map(day), day(on))?;
    }
    Ok(id)
}

/// Record one mark on a sent request, on today.
pub fn record(core: &Core, id: u32, one: Mark) -> Result<(), CoreError> {
    let ctx = core.context(DOWNLINK)?;
    let today = day(TODAY);
    let ticks = match one.ticks {
        Some(ticks) => ticks,
        None if one.kind != EventKind::Answered => Vec::new(),
        None => {
            let items = downlink::request(&ctx, id, today)?.answer_items.len();
            (0..items as u32).collect()
        }
    };
    let mark = downlink::RequestMark {
        kind: one.kind,
        on: day(one.on),
        note: one.note,
        value: one.value,
        ticks,
        letter: one.letter,
    };
    // An extension is recorded as of its own day, as the user entered it
    // then: its date is after that day, though past by now (DR-10).
    let as_of = if mark.kind == EventKind::Extended {
        mark.on
    } else {
        today
    };
    downlink::mark(&ctx, id, &mark, as_of)?;
    Ok(())
}

/// A letter of exactly `chars` characters, starting with `head`.
pub fn long_text(head: &str, chars: usize) -> String {
    let filler = "SYNTHETIC filler for a long letter, with ☕ and مرحبا. ";
    let mut text = format!("{head}\n");
    while text.chars().count() < chars {
        text.push_str(filler);
    }
    text.chars().take(chars).collect()
}

#[cfg(test)]
mod tests;
