//! The manager, its set-up, and where codes go (PW-03, PW-04, PW-11). One
//! row, written at the first pick. Nothing is picked for the user.

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension};
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::Serialize;
use specta::Type;

use crate::day::check_day;
use crate::names::{self, OWN_NAME_MAX};
use crate::shipped;

/// "One I already use" (PW-03.4).
pub const OWN: &str = "own";
/// The manager's own codes, in place of a separate authenticator (PW-11.1).
pub const MANAGER_CODES: &str = "manager";

/// What the user picked. Each part is None until picked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "CrosslinkChoice")]
pub struct Choice {
    /// A shipped manager's id, or "own".
    pub manager_id: Option<String>,
    /// The name typed for "own".
    pub own_manager_name: Option<String>,
    /// The day the user marked the manager set up (PW-04.4).
    pub set_up_on: Option<String>,
    /// An authenticator's id, or "manager".
    pub codes_to: Option<String>,
}

impl Choice {
    /// The picked manager's name, shipped or typed.
    pub fn manager_name(&self) -> Option<String> {
        match self.manager_id.as_deref()? {
            OWN => self.own_manager_name.clone(),
            id => shipped::manager(id).map(|m| m.name.clone()),
        }
    }

    /// The picked manager can hold codes: a shipped one that says so, or one
    /// the user already uses, which Crosslink cannot know about.
    pub fn manager_holds_codes(&self) -> bool {
        match self.manager_id.as_deref() {
            Some(OWN) => true,
            Some(id) => shipped::manager(id).is_some_and(|m| m.holds_codes),
            None => false,
        }
    }
}

/// The current picks.
pub fn choice(ctx: &PluginContext) -> Result<Choice, PluginError> {
    ctx.with_db(read)
}

pub(crate) fn read(conn: &Connection) -> Result<Choice, PluginError> {
    Ok(conn
        .query_row(
            "SELECT manager_id, own_manager_name, set_up_on, codes_to FROM choice WHERE id = 1",
            [],
            |row| {
                Ok(Choice {
                    manager_id: row.get(0)?,
                    own_manager_name: row.get(1)?,
                    set_up_on: row.get(2)?,
                    codes_to: row.get(3)?,
                })
            },
        )
        .optional()?
        .unwrap_or_default())
}

fn write(conn: &Connection, c: &Choice) -> Result<(), PluginError> {
    conn.execute(
        "INSERT INTO choice (id, manager_id, own_manager_name, set_up_on, codes_to) VALUES (1, ?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET manager_id = ?1, own_manager_name = ?2, set_up_on = ?3, codes_to = ?4,
           updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')",
        params![c.manager_id, c.own_manager_name, c.set_up_on, c.codes_to],
    )?;
    Ok(())
}

/// Pick a manager, or "own" with its typed name (PW-03.4, PW-03.5). A new
/// manager needs setting up, so the set-up mark goes; so do the manager's
/// codes when the new one cannot hold them (PW-03.6).
pub fn pick_manager(
    ctx: &PluginContext,
    manager_id: &str,
    own_name: Option<&str>,
) -> Result<Choice, PluginError> {
    let own_name = if manager_id == OWN {
        Some(names::clean(
            own_name.unwrap_or_default(),
            OWN_NAME_MAX,
            "Type the name of the manager you use.",
        )?)
    } else if shipped::manager(manager_id).is_some() {
        None
    } else {
        return Err(PluginError::Other(format!(
            "Crosslink does not know the manager `{manager_id}`."
        )));
    };
    ctx.with_tx(|conn| {
        let mut c = read(conn)?;
        let same = c.manager_id.as_deref() == Some(manager_id) && c.own_manager_name == own_name;
        c.manager_id = Some(manager_id.to_owned());
        c.own_manager_name = own_name;
        if !same {
            c.set_up_on = None;
        }
        if c.codes_to.as_deref() == Some(MANAGER_CODES) && !c.manager_holds_codes() {
            c.codes_to = None;
        }
        write(conn, &c)?;
        Ok(c)
    })
}

/// Mark the manager set up, or not (PW-04.4). Crosslink cannot check it.
pub fn mark_set_up(ctx: &PluginContext, day: Option<&str>) -> Result<Choice, PluginError> {
    if let Some(day) = day {
        check_day(day)?;
    }
    ctx.with_tx(|conn| {
        let mut c = read(conn)?;
        if c.manager_id.is_none() {
            return Err(PluginError::Other("Choose a manager first.".into()));
        }
        c.set_up_on = day.map(str::to_owned);
        write(conn, &c)?;
        Ok(c)
    })
}

/// Choose where codes go: an authenticator, or the manager's own (PW-11.1).
pub fn pick_codes(ctx: &PluginContext, codes_to: &str) -> Result<Choice, PluginError> {
    ctx.with_tx(|conn| {
        let mut c = read(conn)?;
        if codes_to == MANAGER_CODES {
            if !c.manager_holds_codes() {
                return Err(PluginError::Other(
                    "Your manager does not hold two-factor codes. Choose an authenticator.".into(),
                ));
            }
        } else if !shipped::authenticators().iter().any(|a| a.id == codes_to) {
            return Err(PluginError::Other(format!(
                "Crosslink does not know the authenticator `{codes_to}`."
            )));
        }
        c.codes_to = Some(codes_to.to_owned());
        write(conn, &c)?;
        Ok(c)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::installed;

    #[test]
    fn nothing_is_picked_until_the_user_picks() {
        // PW-03.5
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        assert_eq!(choice(&ctx).unwrap(), Choice::default());
    }

    #[test]
    fn a_new_manager_needs_setting_up_again_and_drops_codes_it_cannot_hold() {
        // PW-03.6, PW-04.4, PW-11.5
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        assert!(
            mark_set_up(&ctx, Some("2026-12-16")).is_err(),
            "no manager yet"
        );
        pick_manager(&ctx, "keepassxc", None).unwrap();
        mark_set_up(&ctx, Some("2026-12-16")).unwrap();
        pick_codes(&ctx, MANAGER_CODES).unwrap();
        // The same pick again keeps the set-up mark.
        let same = pick_manager(&ctx, "keepassxc", None).unwrap();
        assert_eq!(same.set_up_on.as_deref(), Some("2026-12-16"));
        let own = pick_manager(&ctx, OWN, Some(" 1Password ")).unwrap();
        assert_eq!(
            (own.manager_name().as_deref(), own.set_up_on),
            (Some("1Password"), None)
        );
        assert_eq!(
            own.codes_to.as_deref(),
            Some(MANAGER_CODES),
            "one I already use may hold codes"
        );
        pick_codes(&ctx, "ente-auth").unwrap();
        let unmarked = mark_set_up(&ctx, None).unwrap();
        assert_eq!(unmarked.set_up_on, None);
    }

    #[test]
    fn a_manager_without_codes_cannot_take_them_and_unknown_ids_are_refused() {
        // PW-11.1, PW-11.4
        let (_dir, core) = installed();
        let ctx = core.context(crate::ID).unwrap();
        assert!(pick_manager(&ctx, "lastpass", None).is_err());
        assert!(pick_manager(&ctx, OWN, Some("  ")).is_err());
        assert!(pick_codes(&ctx, MANAGER_CODES).is_err(), "no manager yet");
        assert!(
            pick_codes(&ctx, "authy").is_err(),
            "not an authenticator Crosslink offers"
        );
        for m in shipped::managers() {
            pick_manager(&ctx, &m.id, None).unwrap();
            assert_eq!(
                pick_codes(&ctx, MANAGER_CODES).is_ok(),
                m.holds_codes,
                "{}",
                m.id
            );
        }
    }
}
