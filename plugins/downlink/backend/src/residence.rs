//! Where the user lives, which picks the law, the deadline rule, and the
//! regulator (DR-02). A country no law covers is kept too, for records kept
//! by hand with no due date.

use freeorbit_plugin_api::rusqlite::{params, OptionalExtension};
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use crate::laws::{shipped, Law, Laws, Regulator};

/// What the Where you live step says about a law.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LawView {
    pub id: String,
    pub name: String,
    pub full_name: String,
    pub rule_words: String,
    pub extension_words: String,
}

/// A regulator, as the step shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RegulatorView {
    pub name: String,
    pub complaint_page: String,
    /// For a complaint by post, where the law file gives one (DR-13).
    pub address: Option<String>,
}

/// A state of a country that has a regulator per state.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StateView {
    pub code: String,
    pub name: String,
    pub regulator: RegulatorView,
}

/// One country in the picker, with what picking it would mean.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CountryChoice {
    pub code: String,
    pub name: String,
    /// The name as it reads in a sentence, such as "the Netherlands".
    pub in_sentence: String,
    /// The heading it sits under in the picker: "Covered: GDPR", or "Other countries".
    pub group: String,
    /// None when this version does not cover the country.
    pub law: Option<LawView>,
    /// None for a country not covered, or one that has states.
    pub regulator: Option<RegulatorView>,
    pub states: Vec<StateView>,
}

/// Where the user said they live.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Residence {
    pub country: String,
    pub country_name: String,
    /// The name as it reads in a sentence, such as "the United Kingdom".
    pub country_in_sentence: String,
    pub state: Option<String>,
    pub state_name: Option<String>,
    /// None when the country is not covered: records by hand, no due date.
    pub law: Option<LawView>,
    pub regulator: Option<RegulatorView>,
}

fn law_view(law: &Law) -> LawView {
    LawView {
        id: law.id.clone(),
        name: law.name.clone(),
        full_name: law.full_name.clone(),
        rule_words: law.rule.words.clone(),
        extension_words: law.rule.extension_words.clone(),
    }
}

fn regulator_view(regulator: &Regulator) -> RegulatorView {
    RegulatorView {
        name: regulator.name.clone(),
        complaint_page: regulator.complaint_page.clone(),
        address: regulator.address.clone(),
    }
}

/// Every country the user can pick: those each law covers, law by law in the
/// order of the law files, then the rest. Each group is in name order, as the
/// country list is.
pub fn country_choices() -> Vec<CountryChoice> {
    choices_in(shipped())
}

fn choices_in(laws: &Laws) -> Vec<CountryChoice> {
    let rank = |code: &str| {
        laws.law_for(code)
            .and_then(|law| laws.laws.iter().position(|each| each.id == law.id))
            .unwrap_or(laws.laws.len())
    };
    let mut countries: Vec<_> = laws.countries.iter().collect();
    // A stable sort keeps the file's name order inside each group.
    countries.sort_by_key(|country| rank(&country.code));
    countries
        .into_iter()
        .map(|country| CountryChoice {
            code: country.code.clone(),
            name: country.name.clone(),
            in_sentence: if country.the {
                format!("the {}", country.name)
            } else {
                country.name.clone()
            },
            group: match laws.law_for(&country.code) {
                Some(law) => format!("Covered: {}", law.name),
                None => "Other countries".to_owned(),
            },
            law: laws.law_for(&country.code).map(law_view),
            regulator: laws.regulator(&country.code, None).map(regulator_view),
            states: laws
                .states(&country.code)
                .into_iter()
                .filter_map(|regulator| {
                    Some(StateView {
                        code: regulator.state.clone()?,
                        name: regulator.state_name.clone()?,
                        regulator: regulator_view(regulator),
                    })
                })
                .collect(),
        })
        .collect()
}

/// Where the user lives, or None before they say.
pub fn residence(ctx: &PluginContext) -> Result<Option<Residence>, PluginError> {
    let stored: Option<(String, Option<String>)> = ctx.with_db(|conn| {
        Ok(conn
            .query_row(
                "SELECT country, state FROM residence WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?)
    })?;
    Ok(stored.and_then(|(country, state)| view(shipped(), &country, state.as_deref())))
}

/// The view of a stored place. None when a newer law file no longer lists
/// the country or the state, so the user is asked again.
fn view(laws: &Laws, country: &str, state: Option<&str>) -> Option<Residence> {
    let named = laws.country(country)?;
    let law = laws.law_for(country);
    let regulator = match law {
        Some(_) => Some(laws.regulator(country, state)?),
        None => None,
    };
    Some(Residence {
        country: named.code.clone(),
        country_name: named.name.clone(),
        country_in_sentence: if named.the {
            format!("the {}", named.name)
        } else {
            named.name.clone()
        },
        state: regulator.and_then(|regulator| regulator.state.clone()),
        state_name: regulator.and_then(|regulator| regulator.state_name.clone()),
        law: law.map(law_view),
        regulator: regulator.map(regulator_view),
    })
}

/// Say where the user lives (DR-02). A country with states needs one, and
/// any other country takes none. A request already sent keeps the law it
/// was sent under, because each request stores its own. One not sent yet
/// takes the new law, or is kept by hand where the country is not covered.
pub fn set_residence(
    ctx: &PluginContext,
    country: &str,
    state: Option<&str>,
) -> Result<Residence, PluginError> {
    let residence = check(shipped(), country, state)?;
    // The place and the unsent requests that follow it change together, or
    // neither does.
    ctx.with_db(|conn| {
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO residence (id, country, state) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET country = excluded.country, state = excluded.state",
            params![residence.country, residence.state],
        )?;
        crate::requests::follow_move(&tx, &residence)?;
        tx.commit()?;
        Ok(())
    })?;
    Ok(residence)
}

fn check(laws: &Laws, country: &str, state: Option<&str>) -> Result<Residence, PluginError> {
    let named = laws
        .country(country)
        .ok_or_else(|| PluginError::Other("Pick a country from the list.".to_owned()))?;
    let has_states = !laws.states(country).is_empty();
    let state = state.filter(|state| !state.trim().is_empty());
    match (has_states, state) {
        (true, None) => {
            return Err(PluginError::Other(format!(
                "Pick your state in {}.",
                named.name
            )));
        }
        (false, Some(_)) => {
            return Err(PluginError::Other(format!(
                "{} has no states to pick.",
                named.name
            )));
        }
        _ => {}
    }
    view(laws, country, state).ok_or_else(|| {
        PluginError::Other(format!("Pick a state from the list for {}.", named.name))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_covered_country_names_its_law_rule_and_regulator() {
        // DR-02.1
        let nl = check(shipped(), "NL", None).unwrap();
        let law = nl.law.unwrap();
        assert_eq!(law.name, "GDPR");
        assert!(law
            .rule_words
            .starts_with("One month from the day the company gets your request."));
        assert!(nl
            .regulator
            .unwrap()
            .name
            .starts_with("Autoriteit Persoonsgegevens"));
        let gb = check(shipped(), "GB", None).unwrap();
        assert_eq!(gb.law.unwrap().name, "UK GDPR");
    }

    #[test]
    fn germany_needs_a_state_and_names_its_regulator() {
        // DR-02.2
        let err = check(shipped(), "DE", None).unwrap_err();
        assert_eq!(err.to_string(), "Pick your state in Germany.");
        assert!(check(shipped(), "DE", Some("  ")).is_err());
        assert!(check(shipped(), "DE", Some("DE-XX")).is_err());
        let bavaria = check(shipped(), "DE", Some("DE-BY")).unwrap();
        assert_eq!(bavaria.state_name.as_deref(), Some("Bavaria"));
        assert!(bavaria
            .regulator
            .unwrap()
            .name
            .starts_with("Bayerisches Landesamt"));
        let berlin = check(shipped(), "DE", Some("DE-BE")).unwrap();
        assert!(berlin
            .regulator
            .unwrap()
            .name
            .starts_with("Berliner Beauftragte"));
    }

    #[test]
    fn a_state_is_refused_where_a_country_has_none() {
        let err = check(shipped(), "NL", Some("DE-BY")).unwrap_err();
        assert_eq!(err.to_string(), "Netherlands has no states to pick.");
    }

    #[test]
    fn a_country_not_covered_is_kept_with_no_law_or_regulator() {
        let canada = check(shipped(), "CA", None).unwrap();
        assert_eq!(canada.country_name, "Canada");
        assert!(canada.law.is_none());
        assert!(canada.regulator.is_none());
        assert!(check(shipped(), "XX", None).is_err());
    }

    #[test]
    fn the_picker_lists_every_country_and_germany_s_states() {
        let choices = country_choices();
        assert_eq!(choices.len(), 249);
        let germany = choices.iter().find(|choice| choice.code == "DE").unwrap();
        assert_eq!(germany.states.len(), 16);
        assert!(germany.regulator.is_none());
        let canada = choices.iter().find(|choice| choice.code == "CA").unwrap();
        assert!(canada.law.is_none() && canada.states.is_empty());
        let netherlands = choices.iter().find(|choice| choice.code == "NL").unwrap();
        assert_eq!(netherlands.in_sentence, "the Netherlands");
        assert_eq!(netherlands.group, "Covered: GDPR");
        assert_eq!(canada.group, "Other countries");
        assert_eq!(germany.in_sentence, "Germany");
    }

    #[test]
    fn the_picker_lists_each_law_s_countries_first_then_the_rest() {
        let choices = country_choices();
        let groups: Vec<&str> = choices.iter().map(|choice| choice.group.as_str()).collect();
        let mut order = groups.clone();
        order.dedup();
        assert_eq!(
            order,
            ["Covered: GDPR", "Covered: UK GDPR", "Other countries"]
        );
        assert_eq!(
            groups
                .iter()
                .filter(|group| **group == "Covered: GDPR")
                .count(),
            30
        );
        let first: Vec<&str> = choices
            .iter()
            .take(3)
            .map(|choice| choice.name.as_str())
            .collect();
        assert_eq!(first, ["Austria", "Belgium", "Bulgaria"]);
        let uk = choices
            .iter()
            .position(|choice| choice.code == "GB")
            .unwrap();
        assert_eq!(choices[uk + 1].name, "Afghanistan");
    }
}
