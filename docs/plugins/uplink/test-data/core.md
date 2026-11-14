# Uplink test data: core

The rules every flow area shares, R-GM-19 to R-GM-66; the later shared rules, R-GM-89 to R-GM-133, are in [shared/rules.md](shared/rules.md). Drawn fresh on 2026-11-13 in chunk 38b; R-GM-01 to R-GM-18 are retired. The spec every area shares (sources, personas, size profiles, the new-provider stand-ins, and shared journey states) was redrawn in 38e and is in [shared/](shared/README.md).

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-19 | Never sent or stored | safety | Every person, the user too, has an invented name and an address on example.com, example.org, example.net, or a `.test` or `.invalid` name | GM-01, GM-08, GM-19, GM-20, GM-24 | 2026-11-13 |
| R-GM-20 | Never sent or stored | safety | No real archive, mailbox, password, key, or person enters the generator or its data; a real Takeout is opened only by the maintainer, outside it | GM-01, GM-26, GM-41 | 2026-11-13 |
| R-GM-21 | Never sent or stored | safety | Each archive plants one canary per kind (body, subject, address, unsubscribe link, contact name, app password, Claude key, flag reason, own guide), and each dataset lists where its canaries may show | GM-13, GM-16, GM-26, GM-31, GM-37, GM-39 | 2026-11-13 |
| R-GM-22 | Never sent or stored | safety | A request to Claude or a search tool holds only service names, domains, and task names, plus a check's current sections and why; no canary of R-GM-21 | GM-29, GM-37, GM-39 | 2026-11-13 |
| R-GM-23 | Never sent or stored | safety | An export holds no body, subject, address, unsubscribe-link, or app-password canary, and no address list | GM-26, GM-27, GM-38 | 2026-11-13 |
| R-GM-24 | Never sent or stored | safety | The hand-over to Downlink holds only the names and domains of the services ticked | GM-33 | 2026-11-13 |
| R-GM-25 | Never sent or stored | safety | The app-password and Claude-key canaries appear in no log, export, plain-text backup, error shown, or screen after save | GM-26, GM-37 | 2026-11-13 |
| R-GM-26 | Never sent or stored | safety | Own-guide, edited-found-guide, and flag-reason canaries reach no outgoing request | GM-31, GM-38, GM-39 | 2026-11-13 |
| R-GM-27 | State | craft | Every dataset runs with AI off and no model downloaded; AI stories get only the data the assistant would be shown<br>• Every flow, not restated there; `every_state_but_the_ai_ones_opens_with_ai_off` checks all states (2026-11-14, D-APP-048) | GM-01 to GM-41 | 2026-11-13 |
| R-GM-28 | Never sent or stored | safety | Phone numbers come from fictional ranges only (NANP 555-0100 to 555-0199, Ofcom drama ranges); postal addresses and order or account numbers are invented | GM-08, GM-13 | 2026-11-13 |
| R-GM-29 | Data markers | craft | Every planted message, contact, event, service, and canary carries a `DLPH-` marker from its dataset's declared range, and ranges never overlap | GM-01, GM-13, GM-21 | 2026-11-13 |
| R-GM-30 | Stand-ins | craft | The app password and the Claude key are fakes not in a real secret's shape, so secret scanners stay quiet; neither is ever checked against a real service | GM-26, GM-37 | 2026-11-13 |
| R-GM-31 | Stand-ins | craft | No run reaches the network: Gmail IMAP, the new provider, sending, Claude, search, and web pages are local stand-ins on loopback | GM-07, GM-20, GM-21, GM-26, GM-29, GM-37 | 2026-11-13 |
| R-GM-32 | Stand-ins | craft | Each stand-in logs every request it gets, so a run can show what was sent, and that nothing was | GM-13, GM-17, GM-26, GM-37 | 2026-11-13 |
| R-GM-33 | Stand-ins | craft | The Gmail-side stand-in refuses and logs any command that would change mail, labels, or settings | GM-01, GM-07, GM-09, GM-13, GM-26 | 2026-11-13 |
| R-GM-34 | Trust | craft | Services may use their real public domain, such as netflix.com, for grouping and catalog hits; each dataset mixes them with invented `.test` services for the unknown path | GM-13, GM-14, GM-16, GM-32 | 2026-11-13 |
| R-GM-35 | Trust | safety | A link planted in mail or a stand-in page, even for a real-domain service, points at `.invalid` or a stand-in host, so nothing a test opens reaches a real site; a stub reply may name a real-domain https address that no test opens (accepted 2026-11-13, 38c) | GM-16, GM-29, GM-37 | 2026-11-13 |
| R-GM-36 | Trust | craft | Real non-service names are only those the stories give (Google, Gmail, `imap.gmail.com`, the landscape providers, Claude), and each connection to them goes to a stand-in | GM-03, GM-26, GM-37 | 2026-11-13 |
| R-GM-37 | Time | craft | Every dataset names a fixed today; neither the generator nor the app under test reads the clock for it | GM-02, GM-13, GM-16, GM-38, GM-39 | 2026-11-13 |
| R-GM-38 | State | craft | A dataset comes from a fixed default seed; the same seed and size profile give the same bytes | GM-01, GM-13 | 2026-11-13 |
| R-GM-39 | State | craft | Each dataset starts in its own empty app home, and nothing carries over between datasets | GM-01, GM-17, GM-32 | 2026-11-13 |
| R-GM-41 | Shipping | craft | Unit and tool runs use a fixture catalog (R-GM-89); no run writes the shipped catalog, and GM-41 writes only to a scratch copy of the repository | GM-14, GM-16, GM-41 | 2026-11-13 |
| R-GM-42 | Shipping | safety | A shipped-catalog check finds no `DLPH-` marker, no canary, and no reserved or `.test` domain | GM-41 | 2026-11-13 |
| R-GM-97 | Stand-ins | craft | The Gmail IMAP stand-in serves DS-GM-23's mailbox for the same seed and profile, so both doors give the same mail counts and scan rows | GM-02, GM-13, GM-26 | 2026-11-13 |
| R-GM-104 | Trust | craft | Bulk-platform mail names the organization in From, and the platform in Return-Path, DKIM `d=`, and Received; the platforms are `sendgrid.net` and the invented `blastmail.test` | GM-13 | 2026-11-13 |
| R-GM-116 | Stand-ins | craft | The provider stand-in is IMAP on loopback taking APPEND (R-GM-61)<br>• with three fault modes: `drop` cuts the connection partway through one named folder<br>• `refuse` answers NO to that folder<br>• and `lose` answers OK to one message and does not keep it | GM-07, GM-10 | 2026-11-13 |
| R-GM-121 | State | craft | Each message the provider stand-in keeps is matched to the manifest by Message-ID and body canary, so a check finds any message lost, doubled, or changed | GM-07, GM-10 | 2026-11-13 |
| R-GM-67 | Time | craft | DS-GM-23's fixed today is 2026-11-13 in Australia/Sydney; mail dates are planted in UTC and other offsets, and shown in Sydney | GM-16, GM-38, GM-39 | 2026-11-13 |
| R-GM-71 | Input shape | craft | Own guides, notes, and added-task names mix the persona name scripts, edge blank characters (space, tab, U+00A0, U+3000), and case-only twins | GM-27, GM-31 | 2026-11-13 |
