//! What a change of where I live does to requests not sent yet, and the
//! note it leaves on a letter in my own words (DR-02, DR-07).

use freeorbit_plugin_api::rusqlite::{params, Connection};
use freeorbit_plugin_api::PluginError;
use serde::Serialize;
use specta::Type;

use super::store::{law_of, read, Stored, WrittenUnder, SELECT};
use crate::laws::Law;
use crate::residence::Residence;

/// Where the user lives changed: every request not sent yet takes the new
/// law, or none where the country is not covered, which keeps it by hand
/// with no due date. An unedited letter is drafted again from the template
/// when it is next read. An edited one keeps its text, and remembers the law
/// it was written under so the letter step can say to check it; moving back
/// under that law clears the note. A sent request keeps its own law (DR-02, DR-07).
pub(crate) fn follow_move(conn: &Connection, lives: &Residence) -> Result<(), PluginError> {
    let new_law = lives.law.as_ref();
    let now = new_law.map_or(WrittenUnder::ByHand, |law| {
        WrittenUnder::Law(law.name.clone())
    });
    let unsent: Vec<Stored> = {
        let mut statement = conn.prepare(&format!("{SELECT} WHERE sent_on IS NULL"))?;
        let rows = statement.query_map([], read)?.collect::<Result<_, _>>()?;
        rows
    };
    for row in unsent {
        let own_words = row.edited && row.letter.is_some();
        let moved_from = own_words
            .then(|| {
                row.moved_from.clone().unwrap_or_else(|| {
                    law_of(row.law_id.as_deref()).map_or(WrittenUnder::ByHand, |law| {
                        WrittenUnder::Law(law.name.clone())
                    })
                })
            })
            .filter(|from| *from != now);
        conn.execute(
            "UPDATE request SET law_id = ?2, country = ?3, state = ?4, moved_from = ?5
             WHERE id = ?1 AND sent_on IS NULL",
            params![
                row.id,
                new_law.map(|law| &law.id),
                lives.country,
                lives.state,
                moved_from.as_ref().map(WrittenUnder::as_stored)
            ],
        )?;
    }
    Ok(())
}

/// The note on an unsent letter the user edited before where they live
/// changed: it keeps their words, and says to check them (DR-02).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MoveNote {
    /// Where the user lives now, as it reads in a sentence, such as "the Netherlands".
    pub country: String,
    /// The law the letter was written under. None when it was kept by hand.
    pub from_law: Option<String>,
    /// The law the request is under now. None when it is kept by hand.
    pub law: Option<String>,
}

/// The note for a request, as it stands where the user lives now. Only an
/// unsent letter in the user's own words carries one (DR-02).
pub(super) fn move_note(
    row: &Stored,
    law: Option<&Law>,
    lives: Option<&Residence>,
) -> Option<MoveNote> {
    match (&row.moved_from, row.sent_on, lives) {
        (Some(from), None, Some(lives)) if row.edited => Some(MoveNote {
            country: lives.country_in_sentence.clone(),
            from_law: from.law().map(str::to_owned),
            law: law.map(|law| law.name.clone()),
        }),
        _ => None,
    }
}
