# Downlink test data: hand-over datasets

### D22. Uplink payloads

Covers: DR-05
Starts from: `downlink-four-not-sent`, `downlink-handover-once`, `downlink-handover-removed`, `downlink-handover-no-uplink`, `downlink-lives-gb`, `downlink-large-mix`

| | |
| --- | --- |
| Seed and size | `4417`. P1 and P2 at small, 40 services at medium, 400 at large |
| Stand-ins | The app hand-over stand-in, which delivers each payload as approved, and the assistant stub, expecting zero calls |
| Markers | `DLCANARY-D22-n` in every field beyond name and domains (R-31) |
| Checked in | [payload.md](payload.md), [matching.md](matching.md), [repeat.md](repeat.md), [formats.md](../formats.md#input-classes) |

P1 is delivered on 2026-05-14. P2 is P1 plus Fjordlys (`fjordlys.test`) and Pellucid Notes (`pellucid.test`), delivered on 2026-05-21.

| Service in P1 | Domains | Expect at `downlink-four-not-sent` |
| --- | --- | --- |
| Netflix | `netflix.com`, `help.netflix.com` | Matches `c-netflix` by domain |
| Bright Kettle Mail | `mail.brightkettle.test` | Already on my list, as Bright Kettle |
| Buecher | `XN--BCHER-KVA.TEST` | Matches Bücherwurm by domain |
| Larkspur | `larkspurrail.test` | Already on my list, not added twice |
| Fennimore Games | `fennimore.test` | Added with no contact; asks for one |
| quillon bank | `quillonbank-mail.test` | No domain match; matches Quillon Bank by name |
| Alder Pages | `a.github.io` | No match with Birch Pages (`b.github.io`) |
| Moss & Pike | `mosspike.test` | Already on my list, by registered domain `mosspike.test` (DR-04), not added twice |
