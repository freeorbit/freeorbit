# Downlink test data: shared rules

The shared rules on state, limits, shipping, trust, workspaces, and evidence, moved here from [core.md](../core.md) on 2026-11-14 to keep it to a screen. They apply to every flow area, as core.md's do.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-16 | State | craft | Each dataset has a fixed seed, `4417` by default, and a manifest listing each persona, company, request, date, and story covered | DR-01 to DR-20 | 2026-11-04 |
| R-DR-22 | State | craft | Every dataset names the journey state it starts from, and a seeded state may stand in for clicking through earlier steps | DR-01 to DR-20 | 2026-11-05 |
| R-DR-23 | State | craft | Four fixed personas are reused across datasets: one for an EU country, one for an EEA country outside the EU, one for the UK, and one for an uncovered country | DR-02 | 2026-11-04 |
| R-DR-24 | Money and limits | craft | The counts for each size profile are fixed in the spec; changing one is a spec change | DR-01, DR-16 | 2026-11-04 |
| R-DR-25 | Shipping | craft | The shipped law rows (laws, deadline rules, regulators) are used as shipped; only an edge-case fixture breaks one, on purpose | DR-02, DR-09, DR-13 | 2026-11-04 |
| R-DR-26 | Trust | craft | Real service names and their public domains, such as `netflix.com`, may appear, so matching against the list and the hand-over can be tested | DR-03, DR-05 | 2026-11-04 |
| R-DR-27 | Shipping | craft | Real names may appear as the shipped rows name them:<br>• countries with their ISO codes<br>• GDPR and UK GDPR with article numbers, and German states<br>• regulators such as the ICO, CNIL, and Irish DPC | DR-02, DR-13 | 2026-11-04 |
| R-DR-30 | Workspaces | craft | The Uplink hand-over is a stand-in payload, never a seeded Uplink store, and no Downlink dataset holds Uplink data | DR-05 | 2026-11-14 |
| R-DR-31 | Trust | safety | Hand-over payload fixtures add mail, status, guide, and address fields that carry canaries; only names and domains may land | DR-05 | 2026-11-14 |
| R-DR-32 | Shipping | safety | The shipped company list and law rows hold no `.test`, `.invalid`, or `example.` address, no `TEST-` value, and no canary; a shipped-catalog check asserts this | DR-03, DR-05 | 2026-11-14 |
| R-DR-33 | Shipping | craft | The test copies of list v1 and v2 are generated fixtures, loaded in place of the shipped list and never written into it | DR-03 | 2026-11-14 |
| R-DR-34 | Evidence and citations | craft | Each letter as sent carries a canary; changing the contact, where I live, or the sent date afterwards leaves the kept copy byte for byte the same | DR-02, DR-04, DR-07, DR-08 | 2026-11-14 |
| R-DR-36 | Money and limits | craft | Each limit in the stories gets one fixture at it and one past it:<br>• one open request per kind per company, and one suggested reminder<br>• day 14 after a reminder, and the law's extension limit | DR-06, DR-09, DR-12 | 2026-11-14 |
| R-DR-59 | Shipping | craft | The test list holds each contact shape at least once (email only, form only, post only, all three), each entry with a domain, a region, and a check date | DR-03, DR-04, DR-05, DR-08 | 2026-11-14 |
