# Crosslink build order

The Crosslink area's chunk notes: what a chunk row in the [build order](../build-order.md) holds, in full, while it is still to build. A done chunk keeps a one-line note. Find one with `npx wf doc:find '### <chunk>'`.

## Chunk notes

### CH-97

The first Crosslink chunk; it was a placeholder for the whole build until Step 3 split it (D-PW-024). Every frame's Reach names one of CH-97 to CH-103.

- A debug build's start setting picks the system the guides are for, so Linux shows the Mac and Windows guides.
- Guides are drafts until the guide reading (Q-171).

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
