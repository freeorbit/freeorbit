//! Reading a streamed reply's `data:` lines within one set of limits, so a bad
//! server cannot fill memory, whichever format the lines are in: the
//! OpenAI-compatible chat or Claude's events.

use std::io::{BufRead, Read};
use std::time::Duration;

/// How long one reply may run. A slow computer can take minutes.
pub(crate) const REPLY_LIMIT: Duration = Duration::from_secs(10 * 60);
/// Longest line read from a reply.
const MAX_REPLY_LINE: u64 = 1024 * 1024;
/// Longest reply kept, far past any real answer.
pub(crate) const MAX_REPLY_BYTES: usize = 256 * 1024;
pub(crate) const STOPPED: &str = "The reply stopped early.";

/// Hand each `data:` line's text to `each` until the stream ends or `each`
/// says to stop. A line past the limit, or a read that fails, stops early.
pub(crate) fn read_data_lines(
    mut reader: impl BufRead,
    each: &mut dyn FnMut(&str) -> Result<bool, String>,
) -> Result<(), String> {
    let mut line = Vec::new();
    loop {
        line.clear();
        let read = Read::take(&mut reader, MAX_REPLY_LINE)
            .read_until(b'\n', &mut line)
            .map_err(|_| STOPPED.to_owned())?;
        if read == 0 {
            return Ok(());
        }
        let text = String::from_utf8_lossy(&line);
        if let Some(data) = text.trim().strip_prefix("data:") {
            if !each(data.trim())? {
                return Ok(());
            }
        }
    }
}
