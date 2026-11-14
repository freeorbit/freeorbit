//! The letter, a reminder, or a complaint saved to a file the user picked,
//! to print and post (DR-08, DR-13).

use freeorbit_plugin_api::{PluginContext, PluginError};

use super::view::request;
use crate::dates::Date;

/// The save target the user picks for "Save the letter" (DR-08).
pub const LETTER_FILE: &str = "letter-file";

/// Write the letter, as it is now, to the file the user picked under [`LETTER_FILE`].
pub fn save_letter_file(ctx: &PluginContext, id: u32, today: Date) -> Result<(), PluginError> {
    use std::io::Write;
    let view = request(ctx, id, today)?;
    ctx.save_file(LETTER_FILE, |out| {
        out.write_all(view.letter.as_bytes())?;
        Ok(out.write_all(b"\n")?)
    })
}

/// Write a reminder or complaint, as the user has it, to the file they picked, to print and post (DR-13).
pub fn save_follow_file(ctx: &PluginContext, text: &str) -> Result<(), PluginError> {
    use std::io::Write;
    ctx.save_file(LETTER_FILE, |out| {
        out.write_all(text.as_bytes())?;
        Ok(out.write_all(b"\n")?)
    })
}
