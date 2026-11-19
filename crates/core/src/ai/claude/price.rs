//! What a Claude reply cost, from its usage and the app's price table (APP-44,
//! D-APP-046). The table changes only with an app update; Settings says the
//! Claude console holds the true bill.

use super::messages::Usage;

/// Claude Sonnet 5.5's prices, in tenths of a millionth of a dollar per token,
/// so a price of $2.50 per million tokens is 25. From Anthropic's pricing page,
/// 2026-11-16.
const INPUT: u64 = 20;
const CACHE_WRITE: u64 = 25;
const CACHE_READ: u64 = 1;
const OUTPUT: u64 = 100;
/// $10 per 1,000 searches, in millionths of a dollar. A fetch costs only tokens.
const SEARCH_MICROS: u64 = 10_000;

/// A reply's cost in millionths of a dollar.
pub(crate) fn cost_micros(usage: &Usage) -> u64 {
    let tenths = usage.input_tokens * INPUT
        + usage.cache_creation_input_tokens * CACHE_WRITE
        + usage.cache_read_input_tokens * CACHE_READ
        + usage.output_tokens * OUTPUT;
    tenths.div_ceil(10) + usage.server_tool_use.web_search_requests * SEARCH_MICROS
}

/// About this many characters make a token, for an estimate.
pub(crate) const CHARS_PER_TOKEN: usize = 4;

/// The most a reply with no usage could have cost: its request read in full,
/// every search it allowed run, and a full reply. Kept marked as an estimate.
pub(crate) fn estimate_micros(request_chars: usize, max_searches: u32, max_tokens: u32) -> u64 {
    let input = request_chars.div_ceil(CHARS_PER_TOKEN) as u64;
    (input * INPUT + u64::from(max_tokens) * OUTPUT).div_ceil(10)
        + u64::from(max_searches) * SEARCH_MICROS
}

/// How many reply tokens fit in `micros`, at the output price.
pub(crate) fn output_tokens_within(micros: u64) -> u64 {
    micros * 10 / OUTPUT
}

#[cfg(test)]
mod tests {
    use super::super::messages::ServerToolUse;
    use super::*;

    #[test]
    fn the_real_call_costs_what_the_price_page_says() {
        // The real call of 2026-11-16: about $0.046, $0.01 of it the search.
        let usage = Usage {
            input_tokens: 111,
            cache_creation_input_tokens: 9364,
            cache_read_input_tokens: 35517,
            output_tokens: 854,
            server_tool_use: ServerToolUse {
                web_search_requests: 1,
                web_fetch_requests: 1,
            },
        };
        assert_eq!(cost_micros(&usage), 45_724);
    }

    #[test]
    fn an_estimate_counts_every_search_it_allowed() {
        assert_eq!(estimate_micros(0, 3, 0), 30_000);
        assert_eq!(estimate_micros(4, 0, 10), 102);
    }
}
