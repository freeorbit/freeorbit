# Crosslink build order

The Crosslink area's chunk notes: what a chunk row in the [build order](../build-order.md) holds, in full, while it is still to build. A done chunk keeps a one-line note. Find one with `npx wf doc:find '### <chunk>'`.

## Chunk notes

### CH-97

The first Crosslink chunk; it was a placeholder for the whole build until Step 3 split it (D-PW-024). Every frame's Reach names one of CH-97 to CH-103.

- A debug build's start setting picks the system the guides are for, so Linux shows the Mac and Windows guides.
- Guides are drafts until the guide reading (Q-171).
- Chunk start 2026-12-16: Crosslink in debug builds only until CH-103 (D-PW-037); Coming later names it (D-PW-038); three frames' Reach moved (D-PW-039).
- The shipped manager and authenticator facts were checked on 2026-12-16 against the vendors' pages. Proton Pass's passkey import is unconfirmed, so it reads "Not yet".
- The system start setting moves to CH-98, whose export guides are the first to differ by system.
- `choice` gains `set_up_on` for PW-04.4, which the Step 3 model left out.
- The test-data journeys that start from an export (`pw-exported` and on, `pw-off-mac`) are built in CH-98.
- pw-overview-start stays unaccepted: its frame draws Move, Clean up, and Strengthen with an Open the app disables until their pages exist; CH-98 enables Move's and accepts the screen.
- Debug-build catalog screens show a Crosslink card the frames lack until CH-103 (D-PW-041).

### CH-98

- The synthetic exports in every shape, with the edge fixtures, come from `plugins/crosslink/testdata/`.
- The reader is fuzzed on full reviews, as Uplink's archive readers are.

### CH-99

- Core's `approved_file` gains `file_id` and `modified_at` in its next migration, and `DeleteFile` joins `CoreStep`.
- The manifest's file key is marked deletable, and the permission prompt says so.

### CH-102

- The importer `plugins/crosslink/tools/sites` reads 2fa.directory and its passkeys list at a commit; About credits both (D-PW-019).

### CH-103

- Downlink's manifest `takes` line adds `crosslink`, so Downlink's update waits for the user to accept it (D-PW-020).
