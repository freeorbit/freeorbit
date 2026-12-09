# Downlink test data: core

The rules every flow area shares. Redrawn as tables on 2026-11-14 in chunk 38f. A rule with an older date keeps the meaning it was accepted with. Rules on state, limits, shipping, trust, workspaces, and evidence are in [shared/sizes.md](shared/sizes.md#rules). The shared spec is in [shared/](shared/README.md): sources, personas, the test company list, size profiles, and the shared journey states.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-01 | Never sent or stored | safety | Every kind of data the plugin keeps is synthetic: where I live, my name, my address or account at each company, references, notes, letters as sent, dates, and the export | DR-02, DR-07, DR-10, DR-16 | 2026-11-04 |
| R-DR-02 | Never sent or stored | safety | No real person's name, address, email, phone, account, or customer number appears | DR-04, DR-07 | 2026-11-04 |
| R-DR-03 | Never sent or stored | safety | No real or format-valid passport, ID card, national ID, or tax number, and no file or image of an ID document | DR-11 | 2026-11-04 |
| R-DR-04 | Never sent or stored | safety | No real health, financial, or other special-category data; invented sensitive text in corrections, refusals, and replies starts with `SYNTHETIC:` | DR-06, DR-10, DR-18 | 2026-11-04 |
| R-DR-05 | Never sent or stored | safety | No real reply text from a company, no real regulator correspondence, and no real regulator reference | DR-10, DR-13, DR-18 | 2026-11-04 |
| R-DR-06 | Never sent or stored | safety | No test sends mail, submits a web form, or reaches a company or a regulator | DR-08, DR-12, DR-13 | 2026-11-04 |
| R-DR-07 | Never sent or stored | safety | A real company never carries its real privacy email, form, or postal address as a contact; it gets an invented one on `.invalid` | DR-03, DR-05 | 2026-11-04 |
| R-DR-08 | Never sent or stored | safety | After each step that must not keep something, a canary scan covers stored data, app logs, temp files, and any export | DR-11, DR-17, DR-18 | 2026-11-04 |
| R-DR-09 | Never sent or stored | safety | Pasted reply text always carries a canary, and after the answer it is found nowhere on disk | DR-18 | 2026-11-04 |
| R-DR-12 | Data markers | craft | Postal addresses use invented streets in real covered countries; postcodes have the country's shape with an invented value: `ZZ99` for the UK, `99999` for DE | DR-07, DR-08 | 2026-11-04 |
| R-DR-13 | Data markers | craft | UK phone numbers come from Ofcom's drama range, `07700 900000` to `07700 900999`; other countries use an obviously invented pattern | DR-07 | 2026-11-04 |
| R-DR-14 | Data markers | craft | Customer numbers and account ids start `TEST-`, company references start `TEST-REF-`, and regulator references start `TEST-REG-` | DR-07, DR-10, DR-13 | 2026-11-04 |
| R-DR-15 | Data markers | craft | Canaries read `DLCANARY-<dataset>-<n>` and go in notes, correction text, pasted replies, and letter edits | DR-10, DR-16, DR-17, DR-18 | 2026-11-04 |
| R-DR-17 | Stand-ins | craft | Invented companies use `.test` domains, such as `privacy@brightkettle.test` and `https://brightkettle.test/privacy/request`; one that must fail validation uses `.invalid` | DR-03, DR-04 | 2026-11-04 |
| R-DR-18 | Stand-ins | craft | The mail-app draft, the browser, and the save dialog are fakes that record what they were given | DR-08, DR-12, DR-13, DR-16 | 2026-11-04 |
| R-DR-19 | Stand-ins | craft | The fake mail app and browser fail a test on any address or URL<br>• outside a reserved, `.test`, or `.invalid` domain<br>• except the shipped regulator pages (2026-11-14, D-DR-045) | DR-08, DR-13 | 2026-11-04 |
| R-DR-28 | Never sent or stored | safety | The assistant stand-in is shown only the kind, company, dates, status, and pasted reply:<br>• canaries in the name, account, and reference fields never reach it<br>• its answer is not kept | DR-18 | 2026-11-14 |
| R-DR-29 | Stand-ins | craft | A local stub plays the assistant, whether local or cloud<br>• With AI off or no model, each non-AI dataset passes with zero stub calls<br>• Every flow, not restated there; `every_state_but_the_ai_ones_opens_with_ai_off` checks all states (2026-11-14, D-APP-048) | DR-01 to DR-20 | 2026-11-14 |
| R-DR-35 | Never sent or stored | safety | Removal fixtures put a canary in every field that is removed; after removing one request the company-details canary stays, and after removing the company none does | DR-17 | 2026-11-14 |
| R-DR-91 | Never sent or stored | safety | After any company is removed, only its skip-list entry stays:<br>• its registered domains and its folded name, either of which matches<br>• removal fixtures never put a canary in a domain | DR-05, DR-17 | 2026-11-14 |
| R-DR-68 | State | product | Details given to one company are offered to another as a choice, never filled in; that letter's fields stay blank until I pick | DR-07 | 2026-11-14 |
| R-DR-88 | Evidence and citations | craft | Where-I-live fixtures hold a sent request, an unsent unedited letter, and an unsent edited letter with a canary, all at once, and assert each after every move | DR-02, DR-07 | 2026-11-14 |
| R-DR-146 | Shipping | craft | A test that changes a law row, such as its regulator or its post days, loads a test copy, not the shipped rows, and never writes the copy into them | DR-09, DR-13 | 2026-12-09 |
