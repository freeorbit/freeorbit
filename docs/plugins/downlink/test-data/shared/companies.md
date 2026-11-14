# Downlink test data: companies

The test copies of the company list (R-DR-33, R-DR-59). Every profile holds the named entries below. The seed generates the rest: invented `.test` names that spread across the regions and contact shapes. A real name gets an invented `.invalid` contact (R-DR-07, R-DR-26).

| Key | Name | Domain | Contact | Region | Note |
| --- | --- | --- | --- | --- | --- |
| `c-bright` | Bright Kettle | `brightkettle.test` | email `privacy@brightkettle.test` | everywhere | v2: email `dpo@brightkettle.test` |
| `c-netflix` | Netflix | `netflix.com` | email `privacy@netflix.invalid`, form `https://netflix.invalid/privacy` | everywhere | Real name |
| `c-quillon` | Quillon Bank | `quillon.test` | email, form, and post | everywhere | All three shapes |
| `c-larkspur` | Larkspur Rail | `larkspurrail.test` | form `https://larkspurrail.test/privacy/request` | GB | Form only |
| `c-hollin` | Hollin & Daughters | `hollin.test` | post: 12 Testing Lane, Leeds ZZ99 4HD | GB | Post only |
| `c-wurm` | Bücherwurm | `bücher.test` | email `privacy@xn--bcher-kva.test` | DE | Name stored NFC |
| `c-stube` | Bücherstube | `buecherstube.test` | email `privacy@buecherstube.test` | DE | Name stored NFD |
| `c-fjord` | Fjordlys | `fjordlys.test` | email `personvern@fjordlys.test` | NO | |
| `c-tamarind` | Tamarind Outfitters | `tamarind.test` | email `privacy@tamarind.test` | everywhere | Says the law may not reach it |
| `c-ostrava` | Ostrava Lamps | `ostravalamps.test` | email `privacy@ostravalamps.test` | everywhere | Gone in v2 |
| `c-birch` | Birch Pages | `b.github.io` | email `privacy@birchpages.invalid` | everywhere | Public Suffix List private-section trap (R-DR-51) |
| `c-bbc` | BBC | `bbc.co.uk` | email `privacy@bbc.invalid` | GB | Real name, `co.uk` trap |
| `c-wren` | Wrenfield Post | `wrenfield.test` | email `privacy@wrenfield.test` | everywhere | New in v2 |

- **v1** holds every named entry except `c-wren`. Its entries were checked `2026-03-02`.
- **v2** drops `c-ostrava`, adds `c-wren`, and changes `c-bright`'s email. Its entries were checked `2026-05-01`.
- **Counts:** v1 and v2 hold 30 entries each at small, 300 at medium, and 5,000 at large.
- **Typed by hand, never on the list:** `h-moss`, Moss & Pike, email `privacy@mosspike.test`.
