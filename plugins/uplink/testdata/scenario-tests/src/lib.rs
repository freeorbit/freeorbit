//! Tests that run the Uplink plugin against its synthetic test data, on a real
//! Core (D-APP-184). The data and its generator are in
//! `freeorbit-testdata-uplink`; this crate holds no data and ships nothing.

#[cfg(test)]
mod assistant;
#[cfg(test)]
mod copy;
#[cfg(test)]
mod finish;
#[cfg(test)]
mod gmail_imap;
#[cfg(test)]
mod gmail_imap_speed;
#[cfg(test)]
mod guide_proposal;
#[cfg(test)]
mod mine_over_ours;
#[cfg(test)]
mod moving;
#[cfg(test)]
mod scan;
#[cfg(test)]
mod tell;
#[cfg(test)]
mod tool_stub;
