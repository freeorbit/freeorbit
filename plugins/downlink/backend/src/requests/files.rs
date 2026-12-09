//! The letter, a reminder, or a complaint saved to a file the user picked,
//! to print and post (DR-08, DR-13).

use std::path::PathBuf;

use freeorbit_plugin_api::{PluginContext, PluginError};

use super::letter::{compose_by, letter_due, long_date};
use super::store::{details_for, keep_saved_letter, stored};
use super::view::letter_of;
use super::SentBy;
use crate::companies::mine::my_company;
use crate::dates::Date;
use crate::laws::law_of;

/// The save target the user picks for "Save the letter" (DR-08).
pub const LETTER_FILE: &str = "letter-file";

/// The file a letter, reminder, or complaint is saved to: a `.txt` file,
/// with `.txt` added to a name that has no extension. Any other kind is
/// refused, since the path comes from the page and the text may too (SEC-130).
pub fn letter_path(path: &str) -> Result<PathBuf, PluginError> {
    let path = PathBuf::from(path);
    match path.extension().and_then(|kind| kind.to_str()) {
        None => Ok(path.with_extension("txt")),
        Some(kind) if kind.eq_ignore_ascii_case("txt") => Ok(path),
        Some(_) => Err(PluginError::Other(
            "Save the letter as a text file, ending in .txt.".into(),
        )),
    }
}

/// Write the letter, as it goes by post, to the file the user picked under
/// [`LETTER_FILE`], and keep it so it is not drafted again (D-DR-085).
pub fn save_letter_file(ctx: &PluginContext, id: u32, today: Date) -> Result<(), PluginError> {
    save_follow_file(ctx, &keep_letter_for_post(ctx, id, today)?)
}

/// The letter as it goes by post, kept so it is not drafted again: the
/// template names the due date from the day it should arrive, and an edit
/// that names the email date gets the post date in its place (DR-07, D-DR-075).
pub(super) fn keep_letter_for_post(
    ctx: &PluginContext,
    id: u32,
    today: Date,
) -> Result<String, PluginError> {
    let (row, details) = ctx.with_db(|conn| {
        let row = stored(conn, id)?;
        let details = details_for(conn, row.company_id)?;
        Ok((row, details))
    })?;
    let company = my_company(ctx, row.company_id)?;
    let law = law_of(row.law_id.as_deref());
    // A sent letter, or one under no law, is kept as it is (ERR-110).
    let Some(law) = law.filter(|_| row.sent_on.is_none()) else {
        return Ok(letter_of(law, &company.name, &row, &details, today).text);
    };
    let text = match (&row.letter, row.edited) {
        (Some(own), true) => own.replace(
            &long_date(letter_due(law, today, None)),
            &long_date(letter_due(law, today, Some(SentBy::Post))),
        ),
        (Some(saved), false) => saved.clone(),
        (None, _) => {
            compose_by(
                law,
                &company.name,
                &row.rights,
                &row.correction,
                &details,
                today,
                Some(SentBy::Post),
            )
            .text
        }
    };
    ctx.with_db(|conn| keep_saved_letter(conn, id, &text))?;
    Ok(text)
}

/// Write a reminder or complaint, as the user has it, to the file they picked, to print and post (DR-13).
pub fn save_follow_file(ctx: &PluginContext, text: &str) -> Result<(), PluginError> {
    use std::io::Write;
    ctx.save_file(LETTER_FILE, |out| {
        out.write_all(text.as_bytes())?;
        Ok(out.write_all(b"\n")?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_is_saved_only_as_a_text_file() {
        // SEC-130
        assert_eq!(
            letter_path("/home/a/Letter.TXT").unwrap(),
            PathBuf::from("/home/a/Letter.TXT")
        );
        assert_eq!(
            letter_path("/home/a/Letter").unwrap(),
            PathBuf::from("/home/a/Letter.txt")
        );
        assert_eq!(
            letter_path("/home/a/.bashrc").unwrap(),
            PathBuf::from("/home/a/.bashrc.txt")
        );
        assert!(letter_path("/home/a/.config/autostart/x.desktop").is_err());
        assert!(letter_path("/home/a/run.sh").is_err());
    }
}
