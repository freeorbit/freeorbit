//! The companies on the user's list, stored in the plugin's database:
//! picked from the shipped list (DR-03), or added by the user (DR-04).

use std::collections::HashSet;

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension};
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::fold;
use super::list::shipped;
use super::own::{blank_to_none, check_own, OwnCompany, OwnProblems};
use crate::dates::Date;

/// Where a company on the list came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum Origin {
    List,
    Own,
    Uplink,
}

impl Origin {
    fn as_str(self) -> &'static str {
        match self {
            Origin::List => "list",
            Origin::Own => "own",
            Origin::Uplink => "uplink",
        }
    }

    fn parse(text: &str) -> Self {
        match text {
            "own" => Origin::Own,
            "uplink" => Origin::Uplink,
            _ => Origin::List,
        }
    }
}

/// A way to reach a company's privacy team. At least one is set.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    pub email: Option<String>,
    pub form: Option<String>,
    pub postal: Option<String>,
}

/// A company on the user's list.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MyCompany {
    pub id: u32,
    pub name: String,
    pub contact: Contact,
    pub origin: Origin,
    /// When the list entry was checked, for a company from the list.
    pub checked: Option<String>,
}

/// What saving an own company did.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum OwnSaved {
    /// It was added, or edited.
    Saved { company: MyCompany },
    /// A company of that name is already on the list, so it opens instead.
    Existing { company: MyCompany },
    /// Something needs fixing first.
    Problems { problems: OwnProblems },
}

fn read_company(
    row: &freeorbit_plugin_api::rusqlite::Row<'_>,
) -> freeorbit_plugin_api::rusqlite::Result<MyCompany> {
    let origin: String = row.get(5)?;
    Ok(MyCompany {
        id: row.get(0)?,
        name: row.get(1)?,
        contact: Contact {
            email: row.get(2)?,
            form: row.get(3)?,
            postal: row.get(4)?,
        },
        origin: Origin::parse(&origin),
        checked: row.get(6)?,
    })
}

const SELECT: &str = "SELECT id, name, email, form, postal, origin, checked FROM company";

/// The companies on the user's list, in name order (DR-03, DR-04).
pub fn my_companies(ctx: &PluginContext) -> Result<Vec<MyCompany>, PluginError> {
    ctx.with_db(|conn| {
        let mut statement = conn.prepare(&format!("{SELECT} ORDER BY name COLLATE NOCASE, id"))?;
        let rows = statement.query_map([], read_company)?;
        Ok(rows.collect::<Result<_, _>>()?)
    })
}

/// One company on the user's list, by id.
pub fn my_company(ctx: &PluginContext, id: u32) -> Result<MyCompany, PluginError> {
    ctx.with_db(|conn| {
        conn.query_row(&format!("{SELECT} WHERE id = ?1"), [id], read_company)
            .optional()?
            .ok_or_else(|| PluginError::Other("That company is no longer on your list.".into()))
    })
}

fn by_name(
    conn: &Connection,
    name: &str,
    except: Option<u32>,
) -> Result<Option<MyCompany>, PluginError> {
    let wanted = fold(name.trim());
    let mut statement = conn.prepare(&format!("{SELECT} ORDER BY id"))?;
    let rows = statement.query_map([], read_company)?;
    for company in rows {
        let company = company?;
        if Some(company.id) != except && fold(company.name.trim()) == wanted {
            return Ok(Some(company));
        }
    }
    Ok(None)
}

/// Add companies from the shipped list (DR-03). One already on the list,
/// by slug or by name, is left as it is. Returns the list after.
pub fn pick(
    ctx: &PluginContext,
    slugs: &[String],
    today: Date,
) -> Result<Vec<MyCompany>, PluginError> {
    let list = shipped();
    ctx.with_db(|conn| {
        let tx = conn.unchecked_transaction()?;
        // What is on the list already, read once for the whole pick (MOD-056).
        let (mut have_slugs, mut have_names) = (HashSet::new(), HashSet::new());
        {
            let mut statement = tx.prepare("SELECT slug, name FROM company")?;
            let rows = statement.query_map([], |row| {
                Ok((row.get::<_, Option<String>>(0)?, row.get::<_, String>(1)?))
            })?;
            for row in rows {
                let (slug, name) = row?;
                have_slugs.extend(slug);
                have_names.insert(fold(name.trim()));
            }
        }
        for slug in slugs {
            let Some(company) = list.get(slug) else {
                return Err(PluginError::Other(
                    "That company is no longer in the list. Search again.".into(),
                ));
            };
            let name = fold(company.name.trim());
            if have_slugs.contains(slug) || have_names.contains(&name) {
                continue;
            }
            have_slugs.insert(slug.clone());
            have_names.insert(name);
            tx.execute(
                "INSERT INTO company (name, email, form, postal, origin, slug, checked, added)
                 VALUES (?1, ?2, ?3, ?4, 'list', ?5, ?6, ?7)",
                params![
                    company.name,
                    company.email,
                    company.form,
                    company.postal,
                    company.slug,
                    list.imported,
                    today.to_string()
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    })?;
    my_companies(ctx)
}

/// Add a company of the user's own, or edit one they added (DR-04).
/// A name already on the list opens that company instead.
pub fn save_own(
    ctx: &PluginContext,
    id: Option<u32>,
    input: &OwnCompany,
    today: Date,
) -> Result<OwnSaved, PluginError> {
    let problems = check_own(input);
    if !problems.is_clear() {
        return Ok(OwnSaved::Problems { problems });
    }
    let name = input.name.trim().to_owned();
    let contact = (
        blank_to_none(&input.email),
        blank_to_none(&input.form),
        blank_to_none(&input.postal),
    );
    let saved = ctx.with_db(|conn| {
        if let Some(existing) = by_name(conn, &name, id)? {
            return Ok(Err(existing));
        }
        let id = match id {
            Some(id) => {
                let changed = conn.execute(
                    "UPDATE company SET name = ?2, email = ?3, form = ?4, postal = ?5
                     WHERE id = ?1 AND origin = 'own'",
                    params![id, name, contact.0, contact.1, contact.2],
                )?;
                if changed == 0 {
                    return Err(PluginError::Other(
                        "Only a company you added can be edited here.".into(),
                    ));
                }
                id
            }
            None => {
                conn.execute(
                    "INSERT INTO company (name, email, form, postal, origin, added)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        name,
                        contact.0,
                        contact.1,
                        contact.2,
                        Origin::Own.as_str(),
                        today.to_string()
                    ],
                )?;
                u32::try_from(conn.last_insert_rowid())
                    .map_err(|_| PluginError::Other("The list is too long to add more.".into()))?
            }
        };
        Ok(Ok(id))
    })?;
    Ok(match saved {
        Err(existing) => OwnSaved::Existing { company: existing },
        Ok(id) => OwnSaved::Saved {
            company: company(ctx, id)?.ok_or_else(|| {
                PluginError::Other("The company was not saved. Try again.".into())
            })?,
        },
    })
}

fn company(ctx: &PluginContext, id: u32) -> Result<Option<MyCompany>, PluginError> {
    ctx.with_db(|conn| {
        Ok(conn
            .query_row(&format!("{SELECT} WHERE id = ?1"), [id], read_company)
            .optional()?)
    })
}

/// How many requests go with a company if it is removed, for the dialog (DR-04, DR-17).
pub fn requests_for(ctx: &PluginContext, id: u32) -> Result<u32, PluginError> {
    ctx.with_db(|conn| {
        Ok(conn.query_row(
            "SELECT COUNT(*) FROM request WHERE company_id = ?1",
            [id],
            |row| row.get(0),
        )?)
    })
}

/// Remove a company and its requests from this computer (DR-04, DR-17).
pub fn remove_company(ctx: &PluginContext, id: u32) -> Result<Vec<MyCompany>, PluginError> {
    ctx.with_db(|conn| {
        let tx = conn.unchecked_transaction()?;
        tx.execute("DELETE FROM request WHERE company_id = ?1", [id])?;
        tx.execute("DELETE FROM company WHERE id = ?1", [id])?;
        tx.commit()?;
        Ok(())
    })?;
    my_companies(ctx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{installed, ID};

    fn today() -> Date {
        "2026-11-05".parse().unwrap()
    }

    fn own(name: &str, email: &str, form: &str, postal: &str) -> OwnCompany {
        OwnCompany {
            name: name.into(),
            email: email.into(),
            form: form.into(),
            postal: postal.into(),
        }
    }

    #[test]
    fn adding_editing_and_removing_an_own_company() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let OwnSaved::Saved { company } = save_own(
            &ctx,
            None,
            &own(" Halcyon Gym ", "privacy@halcyongym.example", "", ""),
            today(),
        )
        .unwrap() else {
            panic!("not saved");
        };
        assert_eq!(
            (company.name.as_str(), company.origin),
            ("Halcyon Gym", Origin::Own)
        );
        // The same name, ignoring case and spaces, opens the one already there.
        let again = save_own(
            &ctx,
            None,
            &own("  halcyon GYM", "x@y.example", "", ""),
            today(),
        )
        .unwrap();
        assert!(
            matches!(again, OwnSaved::Existing { company: ref found } if found.id == company.id)
        );
        // A refused save changes nothing.
        let refused = save_own(
            &ctx,
            Some(company.id),
            &own("Halcyon Gym", "nope", "", ""),
            today(),
        )
        .unwrap();
        assert!(matches!(refused, OwnSaved::Problems { .. }));
        let edited = save_own(
            &ctx,
            Some(company.id),
            &own("Halcyon Gym", "", "", "1 Test Street"),
            today(),
        )
        .unwrap();
        let OwnSaved::Saved { company: edited } = edited else {
            panic!("not edited")
        };
        assert_eq!(
            edited.contact,
            Contact {
                email: None,
                form: None,
                postal: Some("1 Test Street".into())
            }
        );
        assert_eq!(requests_for(&ctx, company.id).unwrap(), 0);
        assert!(remove_company(&ctx, company.id).unwrap().is_empty());
    }

    #[test]
    fn picking_adds_each_company_once_and_a_listed_one_cannot_be_edited_as_own() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let slugs: Vec<String> = shipped()
            .companies
            .iter()
            .take(2)
            .map(|company| company.slug.clone())
            .collect();
        let doubled = [slugs.clone(), slugs.clone()].concat();
        let mine = pick(&ctx, &doubled, today()).unwrap();
        assert_eq!(mine.len(), 2);
        assert!(mine
            .iter()
            .all(|company| company.origin == Origin::List && company.checked.is_some()));
        let first = &shipped().companies[0];
        crate::set_residence(&ctx, "GB", None).unwrap();
        let found = crate::companies::search::search(&ctx, &first.name).unwrap();
        assert!(found
            .matches
            .iter()
            .any(|item| item.slug == first.slug && item.on_list));
        let edit = save_own(
            &ctx,
            Some(mine[0].id),
            &own("Something Else", "a@b.example", "", ""),
            today(),
        );
        assert!(edit.is_err());
        assert!(pick(&ctx, &["no-such-slug".to_owned()], today()).is_err());
    }
}
