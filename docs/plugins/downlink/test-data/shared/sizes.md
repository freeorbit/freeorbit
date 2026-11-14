# Downlink test data: size profiles

The default seed is `4417` (R-DR-16). Today is `2026-05-14`, a Thursday, in `Europe/Berlin`, read as the local day (R-DR-20, R-DR-60). A dataset that moves today names the new date.

| Profile | Counts | Use |
| --- | --- | --- |
| empty | 0 companies, 0 requests, list v1 of 30 entries | First open |
| small | 1 persona, 12 companies, 16 requests, about 60 history events, list v1 of 30 | Every journey state, and manual runs |
| medium | 1 persona, 60 companies, 90 requests, about 450 events, lists v1 and v2 of 300 each, an Uplink payload of 40 | Overview counts, search, the hand-over, and export |
| large | 1 persona, 500 companies, 1,200 requests, about 10,000 events, a list of 5,000, an Uplink payload of 400, letters up to 20,000 characters | Load, and export size |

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
