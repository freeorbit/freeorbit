//! The companies on the user's list, stored in the plugin's database:
//! picked from the shipped list (DR-03), or added by the user (DR-04).

use freeorbit_plugin_api::rusqlite::{params, Connection, OptionalExtension};
use freeorbit_plugin_api::{PluginContext, PluginError};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::list::{CompanyList, ListedCompany};
use super::own::{blank_to_none, check_own, OwnCompany, OwnProblems};
use super::{contact_domains, fold, Existing};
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
    /// The domains it arrived with from Uplink (DR-05). Empty for others.
    pub domains: Vec<String>,
    /// It takes its contact from the shipped list (DR-03, DR-05).
    pub matched: bool,
    /// The user can edit its name and contact: one they added, or one from
    /// Uplink that matched nothing in the list (DR-04, DR-05).
    pub editable: bool,
}

/// What saving an own company did.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum OwnSaved {
    /// It was added, or edited. `listed` names the list entry a new name
    /// matched, which it now uses with the contact typed (DR-04).
    Saved {
        company: MyCompany,
        listed: Option<String>,
    },
    /// A company of that name is already on the list, so it opens instead.
    Existing { company: MyCompany },
    /// Something needs fixing first.
    Problems { problems: OwnProblems },
}

fn read_company(
    row: &freeorbit_plugin_api::rusqlite::Row<'_>,
) -> freeorbit_plugin_api::rusqlite::Result<MyCompany> {
    let origin = Origin::parse(&row.get::<_, String>(5)?);
    let matched = row.get::<_, Option<String>>(8)?.is_some();
    Ok(MyCompany {
        id: row.get(0)?,
        name: row.get(1)?,
        contact: Contact {
            email: row.get(2)?,
            form: row.get(3)?,
            postal: row.get(4)?,
        },
        origin,
        checked: row.get(6)?,
        domains: row
            .get::<_, String>(7)?
            .lines()
            .map(str::to_owned)
            .collect(),
        matched,
        editable: is_editable(origin, matched),
    })
}

/// The one rule for which companies the user can edit (MOD-082). The SQL in
/// `save_own` holds the same rule, so an edit cannot get past it.
fn is_editable(origin: Origin, matched: bool) -> bool {
    match origin {
        Origin::Own => true,
        Origin::Uplink => !matched,
        Origin::List => false,
    }
}

const SELECT: &str =
    "SELECT id, name, email, form, postal, origin, checked, domains, slug FROM company";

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
    let list = ctx.with_db(|conn| Ok(super::list::current(conn)))?;
    ctx.with_db(|conn| {
        let tx = conn.unchecked_transaction()?;
        let mut existing = Existing::read(&tx)?;
        for slug in slugs {
            let Some(company) = list.get(slug) else {
                return Err(PluginError::Other(
                    "That company is no longer in the list. Search again.".into(),
                ));
            };
            if existing.has(&company.name, Some(slug), &[]) {
                continue;
            }
            existing.add(&company.name, Some(slug), &[]);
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
    // Its registered domains, so a later hand-over finds it (DR-04, DR-05).
    let domains = contact_domains(contact.0.as_deref(), contact.1.as_deref()).join("\n");
    let list = ctx.with_db(|conn| Ok(super::list::current(conn)))?;
    let list = &*list;
    let saved = ctx.with_db(|conn| {
        if let Some(existing) = by_name(conn, &name, id)? {
            return Ok(Err(existing));
        }
        // A new name that matches a list entry uses that entry, with the
        // contact typed. A known domain alone does not match (DR-04).
        let listed = match id {
            None => listed_by_name(list, &name)
                .filter(|entry| !Existing::read(conn).is_ok_and(|e| e.slugs.contains(&entry.slug))),
            Some(_) => None,
        };
        let id = match id {
            Some(id) => {
                let changed = conn.execute(
                    "UPDATE company SET name = ?2, email = ?3, form = ?4, postal = ?5, domains = ?6
                     WHERE id = ?1
                       AND (origin = 'own' OR (origin = 'uplink' AND slug IS NULL))",
                    params![id, name, contact.0, contact.1, contact.2, domains],
                )?;
                if changed == 0 {
                    return Err(PluginError::Other(
                        "Only a company you added, or one from Uplink with no list contact, can be edited here.".into(),
                    ));
                }
                id
            }
            None => {
                conn.execute(
                    "INSERT INTO company
                        (name, email, form, postal, origin, slug, checked, domains, added)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![
                        name,
                        contact.0,
                        contact.1,
                        contact.2,
                        Origin::Own.as_str(),
                        listed.map(|entry| entry.slug.as_str()),
                        listed.map(|_| list.imported.as_str()),
                        domains,
                        today.to_string()
                    ],
                )?;
                u32::try_from(conn.last_insert_rowid())
                    .map_err(|_| PluginError::Other("The list is too long to add more.".into()))?
            }
        };
        Ok(Ok((id, listed.map(|entry| entry.name.clone()))))
    })?;
    Ok(match saved {
        Err(existing) => OwnSaved::Existing { company: existing },
        Ok((id, listed)) => OwnSaved::Saved {
            company: company(ctx, id)?.ok_or_else(|| {
                PluginError::Other("The company was not saved. Try again.".into())
            })?,
            listed,
        },
    })
}

/// The list entry whose name, or a name it runs, folds to the same text.
fn listed_by_name<'a>(list: &'a CompanyList, name: &str) -> Option<&'a ListedCompany> {
    let wanted = fold(name.trim());
    list.companies.iter().find(|entry| {
        std::iter::once(&entry.name)
            .chain(&entry.runs)
            .any(|known| fold(known.trim()) == wanted)
    })
}

fn company(ctx: &PluginContext, id: u32) -> Result<Option<MyCompany>, PluginError> {
    ctx.with_db(|conn| {
        Ok(conn
            .query_row(&format!("{SELECT} WHERE id = ?1"), [id], read_company)
            .optional()?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::companies::list::shipped;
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
        // C-DR-126, C-DR-128
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let OwnSaved::Saved { company, .. } = save_own(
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
        let OwnSaved::Saved {
            company: edited, ..
        } = edited
        else {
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
        let target = crate::Target::Company { id: company.id };
        assert_eq!(crate::removal(&ctx, target).unwrap().requests, 0);
        crate::remove(&ctx, target).unwrap();
        assert!(my_companies(&ctx).unwrap().is_empty());
    }

    /// The `company-name` classes of the test data's `prepare/by-hand.md`
    /// that matching on my list decides (DR-04, R-DR-54, R-DR-63): typed with Moss
    /// & Pike on my list, the name opens it, or is added as a new company.
    #[test]
    fn each_company_name_class_opens_or_adds_as_its_row_says() {
        let rows: [(&str, &str, bool); 5] = [
            ("Same as one on my list", "MOSS & PIKE", true),
            ("Same as one on my list", "  Moss & Pike\t", true),
            ("Same as one on my list", "\u{a0}Moss & Pike\u{3000}", true),
            ("Not the same name", "Moss  & Pike", false),
            ("Not the same name", "Moss & Pike\u{feff}", false),
        ];
        for (class, typed, opens) in rows {
            let (_dir, core) = installed();
            let ctx = core.context(ID).unwrap();
            let first = save_own(
                &ctx,
                None,
                &own("Moss & Pike", "privacy@mosspike.test", "", ""),
                today(),
            )
            .unwrap();
            assert!(matches!(first, OwnSaved::Saved { .. }));
            let again = save_own(
                &ctx,
                None,
                &own(typed, "privacy@mosspike.test", "", ""),
                today(),
            )
            .unwrap();
            assert_eq!(
                matches!(again, OwnSaved::Existing { .. }),
                opens,
                "{class}: {typed:?}"
            );
            assert_eq!(
                matches!(again, OwnSaved::Saved { .. }),
                !opens,
                "{class}: {typed:?}"
            );
        }
    }

    #[test]
    fn picking_adds_each_company_once_and_a_listed_one_cannot_be_edited_as_own() {
        // C-DR-139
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

    /// DR-04: a typed name that matches a list entry not on my list uses that
    /// entry, with the contact typed, and says so. A known domain alone does not.
    #[test]
    fn a_typed_name_on_the_list_uses_that_entry_with_the_contact_typed() {
        let (_dir, core) = installed();
        let ctx = core.context(ID).unwrap();
        let entry = &shipped().companies[0];
        let typed = own(&entry.name.to_uppercase(), "me@typed.test", "", "");
        let OwnSaved::Saved { company, listed } = save_own(&ctx, None, &typed, today()).unwrap()
        else {
            panic!("not saved")
        };
        assert_eq!(listed.as_deref(), Some(entry.name.as_str()));
        assert!(company.matched && company.checked.is_some());
        assert_eq!(company.contact.email.as_deref(), Some("me@typed.test"));
        let OwnSaved::Saved { listed, .. } = save_own(
            &ctx,
            None,
            &own("Someone New", "privacy@typed.test", "", ""),
            today(),
        )
        .unwrap() else {
            panic!("not saved")
        };
        assert_eq!(listed, None, "a known domain alone is not a match");
    }
}
