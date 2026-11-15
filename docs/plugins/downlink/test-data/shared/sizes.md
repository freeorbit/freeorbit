# Downlink test data: size profiles

The default seed is `4417`. Today is `2026-05-14`, a Thursday, in `Europe/Berlin`, read as the local day. A dataset that moves today names the new date.

| Profile | Counts | Use |
| --- | --- | --- |
| empty | 0 companies, 0 requests, list v1 of 30 entries | First open |
| small | 1 persona, 12 companies, 16 requests, about 60 history events, list v1 of 30 | Every journey state, and manual runs |
| medium | 1 persona, 60 companies, 90 requests, about 450 events, lists v1 and v2 of 300 each, an Uplink payload of 40 | Overview counts, search, the hand-over, and export |
| large | 1 persona, 500 companies, 1,200 requests, about 10,000 events, a list of 5,000, an Uplink payload of 400, letters up to 20,000 characters | Load, and export size |

The shared rules on state, limits, shipping, trust, workspaces, and evidence, moved here from [core.md](../core.md) on 2026-11-14 to keep it to a screen. They apply to every flow area, as core.md's do.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-30 | Workspaces | craft | The Uplink hand-over is a stand-in payload, never a seeded Uplink store, and no Downlink dataset holds Uplink data | DR-05 | 2026-11-14 |
| R-DR-31 | Trust | safety | Hand-over payload fixtures add mail, status, guide, and address fields that carry canaries; only names and domains may land | DR-05 | 2026-11-14 |
| R-DR-32 | Shipping | safety | The shipped company list and law rows hold no `.test`, `.invalid`, or `example.` address, no `TEST-` value, and no canary; a shipped-catalog check asserts this | DR-03, DR-05 | 2026-11-14 |
| R-DR-33 | Shipping | craft | The test copies of list v1 and v2 are generated fixtures, loaded in place of the shipped list and never written into it | DR-03 | 2026-11-14 |
| R-DR-34 | Evidence and citations | craft | Each letter as sent carries a canary; changing the contact, where I live, or the sent date afterwards leaves the kept copy byte for byte the same | DR-02, DR-04, DR-07, DR-08 | 2026-11-14 |

## Spread, small and up

| Axis | Spread |
| --- | --- |
| Status | Not sent 15%, sent 20%, acknowledged 10%, waiting on ID 5%, extended 5%, answered in full 10%, answered in part 10%, refused 5%, closed done 15%, closed given up 5% |
| Late | 30% of sent, acknowledged, and extended requests are past due on today |
| Kind | Access 50%, erasure 20%, objection 15%, correction 5%, more than one kind 10% |
| Channel | Email 60%, form 30%, post 10% |
| Erasure checks | 1 in 4 erasures closed done has a check date; one falls on today |
| Uplink source | At medium and up, 25% of companies came from Uplink, over two hand-over days |

Not started and Not sent are one status, Not sent (DR-03).
