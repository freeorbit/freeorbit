//! The shipped law data: one file per law in `data/laws/`, and the country
//! list in `data/countries.toml` (DR-02). A country no law names is not
//! covered.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use specta::Type;

include!(concat!(env!("OUT_DIR"), "/law_files.rs"));

const COUNTRIES: &str = include_str!("../../data/countries.toml");

/// How a law counts its deadline, in numbers and in words.
#[derive(Debug, Clone, Deserialize, Serialize, Type)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub months: u32,
    pub extension_months: u32,
    pub post_days: u32,
    pub id_rule: IdRule,
    /// Days after a reminder before Follow up turns to the complaint (DR-12, D-DR-079).
    pub complaint_wait_days: u32,
    pub words: String,
    pub extension_words: String,
    /// What the reminder's help says comes next, and in the UK that it is a
    /// complaint to the company too (DR-12, D-DR-079).
    pub reminder_words: String,
}

/// What proof of identity does to the deadline (DR-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum IdRule {
    /// A new period starts from the day the proof reaches the company (UK GDPR Art. 12A(2)).
    Restart,
    /// The clock stops while the company waits for proof, and the days left
    /// resume when it arrives (EDPB 01/2022 para. 159, D-DR-074).
    Pause,
}

/// Where a complaint goes, for one country or one German state.
#[derive(Debug, Clone, Deserialize, Serialize, Type)]
#[serde(deny_unknown_fields)]
pub struct Regulator {
    pub country: String,
    pub state: Option<String>,
    pub state_name: Option<String>,
    pub name: String,
    pub complaint_page: String,
    pub address: Option<String>,
    /// The language the regulator takes complaints in, when it takes no
    /// other, such as "Polish" (DR-13, D-DR-080).
    pub complaint_language: Option<String>,
    /// The datarequests.org record it was drafted from.
    pub source: String,
}

/// What a request asks for (DR-06).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize, Type,
)]
#[serde(rename_all = "kebab-case")]
pub enum RightId {
    Access,
    Erasure,
    Objection,
    Correction,
}

impl RightId {
    /// Every right, in the order a letter names them.
    pub const ALL: [RightId; 4] = [
        RightId::Access,
        RightId::Erasure,
        RightId::Objection,
        RightId::Correction,
    ];

    /// The word stored for it.
    pub fn as_str(self) -> &'static str {
        match self {
            RightId::Access => "access",
            RightId::Erasure => "erasure",
            RightId::Objection => "objection",
            RightId::Correction => "correction",
        }
    }

    /// The right in plain words, as a message names it.
    pub fn plain(self) -> &'static str {
        match self {
            RightId::Access => "a copy of your data",
            RightId::Erasure => "deleting your data",
            RightId::Objection => "stopping a use of your data",
            RightId::Correction => "correcting your data",
        }
    }

    /// The right a stored word names.
    pub fn parse(text: &str) -> Option<Self> {
        RightId::ALL
            .into_iter()
            .find(|right| right.as_str() == text)
    }
}

/// One right as the law file gives it: what it gets, what it does not, and its part of a letter.
#[derive(Debug, Clone, Deserialize, Serialize, Type)]
#[serde(deny_unknown_fields)]
pub struct Right {
    pub id: RightId,
    pub label: String,
    /// What was asked, as a letter says it after "for", such as "a copy of the personal data you hold about me".
    pub asked: String,
    /// The same, as a complaint to the regulator says it after "my request for",
    /// such as "a copy of my personal data" (E2E-009).
    pub complained: String,
    pub gets: String,
    pub does_not: String,
    pub article: String,
    /// What a full answer to this right contains, which the user ticks (DR-10).
    pub answer: Vec<String>,
    pub part: String,
}

/// The fixed parts of a request letter, with named blanks in braces.
#[derive(Debug, Clone, Deserialize, Serialize, Type)]
#[serde(deny_unknown_fields)]
pub struct LetterParts {
    pub opening: String,
    pub details: String,
    pub reference: String,
    /// The same line in a complaint, naming the company to the regulator (MOD-076).
    pub reference_regulator: String,
    pub closing: String,
    pub sign_off: String,
    /// The reply when a company asks for more proof than it needs (DR-11).
    pub id_reply: String,
    /// The ID reply's `{id_basis}` for a request sent by email (D-DR-078).
    pub id_basis_email: String,
    /// The same for a request sent by post or a web form.
    pub id_basis_other: String,
    /// The reminder to a late or part answer (DR-12).
    pub reminder: String,
    /// The complaint to the regulator (DR-13).
    pub complaint: String,
}

/// One law file.
#[derive(Debug, Clone, Deserialize, Serialize, Type)]
#[serde(deny_unknown_fields)]
pub struct Law {
    pub id: String,
    pub name: String,
    pub full_name: String,
    pub checked: String,
    pub rule: Rule,
    pub letter: LetterParts,
    #[serde(rename = "right")]
    pub rights: Vec<Right>,
    #[serde(rename = "regulator")]
    pub regulators: Vec<Regulator>,
}

#[derive(Debug, Deserialize)]
struct CountryFile {
    country: Vec<Country>,
}

/// A country the user can pick.
#[derive(Debug, Clone, Deserialize, Serialize, Type)]
#[serde(deny_unknown_fields)]
pub struct Country {
    pub code: String,
    pub name: String,
    /// The name takes "the" in a sentence, as "the Netherlands" does.
    #[serde(default)]
    pub the: bool,
}

impl Country {
    /// The name as a sentence says it, "the Netherlands" where it takes "the".
    pub fn in_sentence(&self) -> String {
        if self.the {
            format!("the {}", self.name)
        } else {
            self.name.clone()
        }
    }
}

/// Every law, every country, and which law covers each country.
#[derive(Debug)]
pub struct Laws {
    pub laws: Vec<Law>,
    pub countries: Vec<Country>,
    by_country: BTreeMap<String, usize>,
}

impl Laws {
    /// Read law files and a country list, checking that they agree.
    pub(crate) fn parse(files: &[(&str, &str)], countries: &str) -> Result<Self, String> {
        let mut laws = Vec::new();
        for (name, text) in files {
            let law: Law = toml::from_str(text).map_err(|err| format!("{name}: {err}"))?;
            laws.push(law);
        }
        let countries = toml::from_str::<CountryFile>(countries)
            .map_err(|err| format!("countries.toml: {err}"))?
            .country;
        let mut by_country = BTreeMap::new();
        for law in &laws {
            check_rights(&law.id, law.rights.iter().map(|right| right.id))?;
        }
        for (index, law) in laws.iter().enumerate() {
            for regulator in &law.regulators {
                if !countries
                    .iter()
                    .any(|country| country.code == regulator.country)
                {
                    return Err(format!("{}: no country {}", law.id, regulator.country));
                }
                if let Some(other) = by_country.insert(regulator.country.clone(), index) {
                    if other != index {
                        return Err(format!("{} is in two laws", regulator.country));
                    }
                }
            }
        }
        Ok(Self {
            laws,
            countries,
            by_country,
        })
    }

    /// The law that covers a country, if any.
    pub fn law_for(&self, country: &str) -> Option<&Law> {
        self.by_country.get(country).map(|&index| &self.laws[index])
    }

    /// The law with this id, for a request that keeps the law it was made under.
    pub fn law(&self, id: &str) -> Option<&Law> {
        self.laws.iter().find(|law| law.id == id)
    }

    /// The country with this code.
    pub fn country(&self, code: &str) -> Option<&Country> {
        self.countries.iter().find(|country| country.code == code)
    }

    /// The states a country is split into for its regulators, in file order.
    /// Empty for a country with one regulator.
    pub fn states(&self, country: &str) -> Vec<&Regulator> {
        self.regulators(country)
            .filter(|regulator| regulator.state.is_some())
            .collect()
    }

    /// The regulator for a country, and for its state where it has states.
    pub fn regulator(&self, country: &str, state: Option<&str>) -> Option<&Regulator> {
        self.regulators(country)
            .find(|regulator| regulator.state.as_deref() == state)
    }

    fn regulators(&self, country: &str) -> std::vec::IntoIter<&Regulator> {
        let regulators: Vec<&Regulator> = self
            .law_for(country)
            .into_iter()
            .flat_map(|law| law.regulators.iter())
            .filter(|regulator| regulator.country == country)
            .collect();
        regulators.into_iter()
    }
}

/// A law file and the plain letter each give every right once, in the order
/// a letter names them.
fn check_rights(file: &str, ids: impl Iterator<Item = RightId>) -> Result<(), String> {
    if ids.collect::<Vec<_>>() != RightId::ALL {
        return Err(format!(
            "{file}: the rights must be access, erasure, objection, correction"
        ));
    }
    Ok(())
}

/// One thing a plain letter asks for, with no article (DR-07).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlainRight {
    pub id: RightId,
    /// What was asked, as the reminder says it after "for".
    pub asked: String,
    pub part: String,
}

/// The letter and reminder for a request kept by hand: no law, no article,
/// no due date, and no complaint (DR-02, DR-07).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plain {
    pub opening: String,
    pub details: String,
    pub reference: String,
    pub closing: String,
    pub sign_off: String,
    pub reminder: String,
    #[serde(rename = "right")]
    pub rights: Vec<PlainRight>,
}

impl Plain {
    fn parse(text: &str) -> Result<Self, String> {
        let plain: Plain = toml::from_str(text).map_err(|err| format!("plain.toml: {err}"))?;
        check_rights("plain.toml", plain.rights.iter().map(|right| right.id))?;
        Ok(plain)
    }
}

/// The plain letter that ships with the plugin.
pub fn plain() -> &'static Plain {
    static PLAIN: OnceLock<Plain> = OnceLock::new();
    PLAIN.get_or_init(|| {
        Plain::parse(include_str!("../../data/plain.toml"))
            .expect("the shipped plain letter is valid")
    })
}

/// The law data that ships with the plugin.
pub fn shipped() -> &'static Laws {
    static LAWS: OnceLock<Laws> = OnceLock::new();
    LAWS.get_or_init(|| Laws::parse(LAW_FILES, COUNTRIES).expect("the shipped law data is valid"))
}

/// The shipped law with this id, or None for a request kept by hand or a
/// law this build no longer ships (MOD-257).
pub(crate) fn law_of(law_id: Option<&str>) -> Option<&'static Law> {
    law_id.and_then(|id| shipped().law(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EU: [&str; 30] = [
        "AT", "BE", "BG", "HR", "CY", "CZ", "DK", "EE", "FI", "FR", "DE", "GR", "HU", "IE", "IT",
        "LV", "LT", "LU", "MT", "NL", "PL", "PT", "RO", "SK", "SI", "ES", "SE", "IS", "LI", "NO",
    ];

    #[test]
    fn every_eu_and_eea_country_and_the_uk_has_a_law_and_a_regulator() {
        let laws = shipped();
        for code in EU {
            assert_eq!(
                laws.law_for(code).map(|law| law.id.as_str()),
                Some("gdpr"),
                "{code}"
            );
            if code != "DE" {
                assert!(laws.regulator(code, None).is_some(), "{code}");
            }
        }
        assert_eq!(
            laws.law_for("GB").map(|law| law.name.as_str()),
            Some("UK GDPR")
        );
        assert!(laws.regulator("GB", None).is_some());
    }

    #[test]
    fn germany_has_a_regulator_per_state_and_none_for_the_country() {
        let laws = shipped();
        let states = laws.states("DE");
        assert_eq!(states.len(), 16);
        assert!(laws.regulator("DE", None).is_none());
        let bavaria = laws.regulator("DE", Some("DE-BY")).unwrap();
        assert_eq!(bavaria.state_name.as_deref(), Some("Bavaria"));
        let mut names: Vec<&str> = states.iter().map(|state| state.name.as_str()).collect();
        names.dedup();
        assert_eq!(names.len(), 16);
        assert!(laws.states("NL").is_empty());
    }

    #[test]
    fn a_country_with_no_law_is_listed_but_not_covered() {
        let laws = shipped();
        assert_eq!(laws.countries.len(), 249);
        for code in ["CA", "CH", "US"] {
            assert!(laws.country(code).is_some(), "{code}");
            assert!(laws.law_for(code).is_none(), "{code}");
        }
    }

    #[test]
    fn the_gdpr_pauses_for_proof_and_the_uk_restarts_and_waits_a_month() {
        // DR-11.8, DR-12.4, DR-12.10
        let gdpr = shipped().law("gdpr").unwrap();
        let uk = shipped().law("uk-gdpr").unwrap();
        assert_eq!(gdpr.rule.id_rule, IdRule::Pause);
        assert_eq!(uk.rule.id_rule, IdRule::Restart);
        assert_eq!(gdpr.rule.complaint_wait_days, 14);
        assert_eq!(uk.rule.complaint_wait_days, 30);
        assert!(uk.letter.reminder.contains("section 164A"));
        assert!(!gdpr.letter.reminder.contains("164A"));
    }

    #[test]
    fn four_regulators_take_complaints_in_their_own_language_only() {
        let languages: Vec<(&str, &str)> = shipped()
            .laws
            .iter()
            .flat_map(|law| law.regulators.iter())
            .filter_map(|regulator| {
                regulator
                    .complaint_language
                    .as_deref()
                    .map(|language| (regulator.country.as_str(), language))
            })
            .collect();
        assert_eq!(
            languages,
            [
                ("BG", "Bulgarian"),
                ("HU", "Hungarian"),
                ("LT", "Lithuanian"),
                ("PL", "Polish")
            ]
        );
    }

    #[test]
    fn every_complaint_page_is_https() {
        for law in &shipped().laws {
            for regulator in &law.regulators {
                let page = &regulator.complaint_page;
                assert!(page.starts_with("https://"), "{page}");
            }
        }
    }

    #[test]
    fn every_law_has_the_four_rights_and_a_letter_with_its_blanks() {
        for law in &shipped().laws {
            let ids: Vec<RightId> = law.rights.iter().map(|right| right.id).collect();
            assert_eq!(ids, RightId::ALL, "{}", law.id);
            assert!(
                law.letter.details.contains("{name}") && law.letter.details.contains("{account}")
            );
            assert!(law.letter.closing.contains("{due_date}"), "{}", law.id);
            let correction = law
                .rights
                .iter()
                .find(|right| right.id == RightId::Correction)
                .unwrap();
            assert!(correction.part.contains("{correction}"));
            assert!(
                law.rights
                    .iter()
                    .all(|right| right.part.contains(&law.name)),
                "{}",
                law.id
            );
            let access = law
                .rights
                .iter()
                .find(|right| right.id == RightId::Access)
                .unwrap();
            assert_eq!(
                access.answer.len(),
                6,
                "a full answer to access has six things"
            );
            assert!(law.rights.iter().all(|right| !right.answer.is_empty()));
            assert!(
                law.letter.reference.contains("{reference}")
                    && law.letter.reference_regulator.contains("{reference}")
                    && law.letter.reference_regulator.contains("{company}"),
                "{} reference lines",
                law.id
            );
            assert!(
                law.letter.id_reply.contains("{sent_date}")
                    && law.letter.id_reply.contains("{name}")
                    && law.letter.id_reply.contains("{id_basis}")
            );
            for blank in [
                "{company}",
                "{sent_date}",
                "{articles}",
                "{asked}",
                "{problem}",
                "{name}",
                "{reference_line}",
            ] {
                assert!(
                    law.letter.reminder.contains(blank),
                    "{} reminder {blank}",
                    law.id
                );
            }
            for blank in [
                "{regulator}",
                "{company}",
                "{complained}",
                "{wrong}",
                "{history}",
                "{account}",
                "{company_reference_line}",
            ] {
                assert!(
                    law.letter.complaint.contains(blank),
                    "{} complaint {blank}",
                    law.id
                );
            }
        }
        assert_eq!(
            shipped().law("uk-gdpr").map(|law| law.name.as_str()),
            Some("UK GDPR")
        );
    }

    #[test]
    fn a_country_in_two_law_files_is_refused() {
        let rights: String = ["access", "erasure", "objection", "correction"]
            .iter()
            .map(|id| {
                format!(
                    "[[right]]\nid = \"{id}\"\nlabel = \"x\"\nasked = \"x\"\ncomplained = \"x\"\ngets = \"x\"\ndoes_not = \"x\"\narticle = \"1\"\nanswer = [\"x\"]\npart = \"x\"\n"
                )
            })
            .collect();
        let law = |id: &str| {
            format!(
                "id = \"{id}\"\nname = \"x\"\nfull_name = \"x\"\nchecked = \"2026-11-04\"\n\
                 [rule]\nmonths = 1\nextension_months = 2\npost_days = 3\nid_rule = \"restart\"\ncomplaint_wait_days = 14\n\
                 words = \"x\"\nextension_words = \"x\"\nreminder_words = \"x\"\n\
                 [letter]\nopening = \"x\"\ndetails = \"x\"\nreference = \"x\"\nreference_regulator = \"x\"\nclosing = \"x\"\nsign_off = \"x\"\nid_reply = \"x\"\nid_basis_email = \"x\"\nid_basis_other = \"x\"\nreminder = \"x\"\ncomplaint = \"x\"\n\
                 {rights}\
                 [[regulator]]\ncountry = \"NL\"\nname = \"x\"\ncomplaint_page = \"https://x.test\"\nsource = \"x\"\n"
            )
        };
        let (a, b) = (law("a"), law("b"));
        let countries = "[[country]]\ncode = \"NL\"\nname = \"Netherlands\"\n";
        let err = Laws::parse(&[("a.toml", &a), ("b.toml", &b)], countries).unwrap_err();
        assert_eq!(err, "NL is in two laws");
    }
}
