# Downlink test data: hand-over from Uplink

Flows: Hand-over from Uplink
Covers: DR-05, and DR-17's skip-list lines. GM-33 and APP-37 are covered only as the stand-in that delivers the payload.

DR-05 is high risk (outside input). Its input classes are in [formats.md](formats.md#input-classes). The fixtures here are only for a restart, the order of deliveries, and what a remove leaves behind. No dataset seeds an Uplink store (R-DR-30). The app stand-in delivers a payload as if Uplink had approved it.

The hand-over relies on these core and format rules: R-DR-08, R-DR-22, R-DR-24, R-DR-26, R-DR-30, R-DR-31, R-DR-32, R-DR-35, R-DR-44, R-DR-45, R-DR-51, R-DR-52, R-DR-54, R-DR-58, R-DR-59, R-DR-60, R-DR-63, and R-DR-91.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-DR-65 | State | Hand-over fixtures deliver a payload, the same one again, a larger one, and one after a remove, and count the companies and their from-Uplink marks after each | DR-05 | 2026-11-14 |
| R-DR-66 | Trust | Payload fixtures hold malformed services: no name, no domain, a blank domain, a URL, an IP address, a trailing dot, and a duplicated domain | DR-05 | 2026-11-14 |
| R-DR-87 | Input shape | A service keeps its first 20 usable domains, in payload order, after the dropped ones go and trailing dots are removed | DR-05 | 2026-11-14 |
| R-DR-92 | State | Remove-then-hand-over fixtures remove a company from each origin.<br>• Uplink, the list, typed with domains, and typed with no domain | DR-05, DR-17 | 2026-11-14 |
| R-DR-93 | Input shape | Hand-over input classes run against the shipped test list with my list empty (`downlink-lives-gb`).<br>• One test walks the rows, with no stored state | DR-05 | 2026-11-14 |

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
| Checked in | payload.md, matching.md, repeat.md, [formats.md](formats.md#input-classes) |

## Journey states

Each state is for `p-uk` on today `2026-05-14`, `Europe/Berlin`, unless its row says otherwise.

| State | What is already done |
| --- | --- |
| `downlink-handover-once` | From `downlink-four-not-sent`: P1 delivered on 2026-05-14 and received |
| `downlink-handover-removed` | From `downlink-handover-once`: Fennimore Games removed. Today is 2026-05-21 |
| `downlink-handover-no-uplink` | From `downlink-lives-gb`, with the app stand-in reporting that Uplink is not installed |

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-60 | Matching follows the `domain`, `uplink-service-name`, and `uplink-service` classes in [formats.md](formats.md#input-classes) | DR-05 | R-DR-44, R-DR-45, R-DR-54, R-DR-93 | |
| C-DR-61 | A matched service keeps its Uplink name, with the list company's contact and check date (`quillon bank` stays lower case) | DR-05 | R-DR-59 | |
| C-DR-62 | An unmatched service arrives with no contact. No letter can be made until a contact is given, through DR-04 | DR-05, DR-04 | | |
| C-DR-63 | A name match counts only when no domain matches | DR-05 | R-DR-54 | |
| C-DR-64 | A real service name matches the test list's invented contact, never a real one | DR-05 | R-DR-07, R-DR-26 | |
| C-DR-65 | `mail.brightkettle.test`, `BrightKettle.TEST` and `brightkettle.test.` match Bright Kettle | DR-05 | R-DR-44 | |
| C-DR-66 | Every form of `bücher.test` matches Bücherwurm | DR-05 | R-DR-44, R-DR-53 | |
| C-DR-67 | `a.github.io`, beside Birch Pages on `b.github.io`, and a bare `github.io` or `co.uk` match nothing on the list | DR-05 | R-DR-51, R-DR-52 | |
| C-DR-68 | `news.bbc.co.uk` matches BBC, with its invented contact | DR-05 | R-DR-07, R-DR-45, R-DR-52 | |

*What arrives.* Relies on the `uplink-payload`, `uplink-service-name`, and `uplink-domains` classes in [formats.md](formats.md#input-classes).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-69 | Only each service's name and domains are stored. No mail, status, guide, or address lands | DR-05 | R-DR-31 | |
| C-DR-70 | After receipt, the R-DR-08 scan finds none of DS-DR-22's canaries in stored data, logs, or temp files | DR-05 | R-DR-08, R-DR-31 | |
| C-DR-71 | No Downlink control starts a hand-over. At `downlink-handover-no-uplink`, nothing about Uplink is offered | DR-05 | R-DR-30 | |
| C-DR-72 | When the hand-over is not approved in Uplink, the stand-in delivers nothing and Downlink does not change | DR-05 | R-DR-30 | |
| C-DR-73 | No Downlink dataset or store holds Uplink data | DR-05 | R-DR-30 | |
| C-DR-74 | Every service arrives as Not sent, counted in Ask, marked as from Uplink on 2026-05-14 | DR-05, DR-03 | R-DR-60 | |
| C-DR-75 | P1 delivered again at `downlink-handover-once` adds nothing | DR-05 | R-DR-65 | |
| C-DR-76 | P2 on 2026-05-21 adds only Fjordlys and Pellucid Notes, each marked as from Uplink on 2026-05-21. P1's services keep 2026-05-14 | DR-05 | R-DR-65 | |
| C-DR-77 | At `downlink-handover-removed`, P2 does not add Fennimore Games back | DR-05 | R-DR-65 | |
| C-DR-78 | Larkspur, already on my list by its registered domain, is not added twice | DR-05 | R-DR-65 | |
| C-DR-79 | Medium's 40 services, delivered twice, give the same company count both times | DR-05 | R-DR-24, R-DR-65 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ho-06 | The app quits while receiving the 400: after the first service, and before the last | After a restart nothing from it has landed. Delivered again, all 400 land once | DR-05 | R-DR-22 | stored in `downlink-large-mix`, hand-over |
| ho-14 | P1 again {within one second, after a restart}; then P2 at {23:30, 00:30} local on 2026-05-21 | A repeat adds nothing. P2 adds only its two new services, marked 2026-05-21 at both times | DR-05 | R-DR-60, R-DR-65 | date at `downlink-handover-once`, hand-over |
| ho-15 | Pairwise, the removed company's origin × the later service.<br>• Origin: Fennimore Games from Uplink, or Larkspur from the list<br>• Or one typed by hand, as `removed-company` Typed by hand, two domains<br>• Or `Hollowmere Books`, typed with a postal address only<br>• Later service: on one of its registered domains, or a subdomain<br>• Such as `play.fennimore.test`<br>• Or its name on a new domain, or its name with no domain | Skipped when its domain, a subdomain, or its folded name matches the removed company.<br>• Only the R-DR-91 entry is on the skip list<br>• The R-DR-35 scan finds nothing else of it | DR-05, DR-17 | R-DR-35, R-DR-65, R-DR-91, R-DR-92 | stored in `downlink-handover-once`, remove, then hand-over |
| ho-17 | Between the remove and P2: {Fennimore Games added again by hand from the list, Remove everything (APP-08)} | Added again: one Fennimore Games row. Remove everything: the skip list is empty, and P2 brings Fennimore Games back | DR-05, DR-17 | R-DR-65, R-DR-91 | stored in `downlink-handover-removed`, then hand-over |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
