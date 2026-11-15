# Downlink test data: hand-over from Uplink

Flows: Hand-over from Uplink
Covers: DR-05, and DR-17's skip-list lines. GM-33 and APP-37 are covered only as the stand-in that delivers the payload.

DR-05 is high risk (outside input). Its input classes are in [formats.md](formats.md#input-classes). The fixtures here are only for a restart, the order of deliveries, and what a remove leaves behind. No dataset seeds an Uplink store (R-DR-30). The app stand-in delivers a payload as if Uplink had approved it.

The hand-over relies on these core and format rules: R-DR-08, R-DR-30, R-DR-31, R-DR-32, R-DR-35, R-DR-58, and R-DR-91.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-65 | State | craft | Hand-over fixtures deliver a payload, the same one again, a larger one, and one after a remove, and count the companies and their from-Uplink marks after each | DR-05 | 2026-11-14 |

## Datasets

### DS-DR-22. Uplink payloads

Covers: DR-05
Starts from: `downlink-four-not-sent`, `downlink-handover-once`, `downlink-handover-removed`, `downlink-handover-no-uplink`, `downlink-lives-gb`, `downlink-large-mix`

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

| | |
| --- | --- |
| Seed and size | `4417`. P1 and P2 at small, 40 services at medium, 400 at large |
| Stand-ins | The app hand-over stand-in, which delivers each payload as approved, and the assistant stub, expecting zero calls |
| Markers | `DLCANARY-D22-n` in every field beyond name and domains (R-DR-31) |
| Checked in | [formats.md](formats.md#input-classes) |

## Journey states

Each state is for `p-uk` on today `2026-05-14`, `Europe/Berlin`, unless its row says otherwise.

| State | What is already done |
| --- | --- |
| `downlink-handover-once` | From `downlink-four-not-sent`: P1 delivered on 2026-05-14 and received |
| `downlink-handover-removed` | From `downlink-handover-once`: Fennimore Games removed. Today is 2026-05-21 |
| `downlink-handover-no-uplink` | From `downlink-lives-gb`, with the app stand-in reporting that Uplink is not installed |

What arrives relies on the `uplink-payload`, `uplink-service-name`, and `uplink-domains` classes in [formats.md](formats.md#input-classes).

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ho-06 | The app quits while receiving the 400: after the first service, and before the last | After a restart nothing from it has landed. Delivered again, all 400 land once | DR-05 | none | stored in `downlink-large-mix`, hand-over |
| ho-14 | P1 again {within one second, after a restart}; then P2 at {23:30, 00:30} local on 2026-05-21 | A repeat adds nothing. P2 adds only its two new services, marked 2026-05-21 at both times | DR-05 | R-DR-65 | date at `downlink-handover-once`, hand-over |
| ho-15 | Pairwise, the removed company's origin × the later service.<br>• Origin: Fennimore Games from Uplink, or Larkspur from the list<br>• Or one typed by hand, as `removed-company` Typed by hand, two domains<br>• Or `Hollowmere Books`, typed with a postal address only<br>• Later service: on one of its registered domains, or a subdomain<br>• Such as `play.fennimore.test`<br>• Or its name on a new domain, or its name with no domain | Skipped when its domain, a subdomain, or its folded name matches the removed company.<br>• Only the R-DR-91 entry is on the skip list<br>• The R-DR-35 scan finds nothing else of it | DR-05, DR-17 | R-DR-35, R-DR-65, R-DR-91 | stored in `downlink-handover-once`, remove, then hand-over |
| ho-17 | Between the remove and P2: {Fennimore Games added again by hand from the list, Remove everything (APP-08)} | Added again: one Fennimore Games row. Remove everything: the skip list is empty, and P2 brings Fennimore Games back | DR-05, DR-17 | R-DR-65, R-DR-91 | stored in `downlink-handover-removed`, then hand-over |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
