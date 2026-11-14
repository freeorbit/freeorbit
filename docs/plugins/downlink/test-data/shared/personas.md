# Downlink test data: personas

Four fixed personas, one per region type (R-DR-23), reused by every dataset. All are invented. Streets are invented, in real towns, with invented postcodes (R-DR-12).

| Id | Name | Lives in | Law and regulator, from the shipped rows | Details |
| --- | --- | --- | --- | --- |
| `p-eu` | Małgorzata Kühn-Wiśniewska | DE, state `DE-BY` | GDPR, the `DE-BY` regulator row | `malgorzata.kuehn@example.org`, `m.kuehn+shop@example.org`, Teststraße 4, 99999 Regensburg, `TEST-MK-0001` |
| `p-eea` | Ingrid Ødegård | NO | GDPR (EEA), the NO row | `ingrid.odegard@example.net`, `TEST-IO-0002` |
| `p-uk` | Rhea Marlow | GB | UK GDPR, the ICO | `rhea.marlow@example.com`, `rhea.marlow+shop@example.com`, 3 Testing Row, Leeds ZZ99 3RM, `07700 900417`, `TEST-RM-0417` |
| `p-out` | Lukas Brändli | CH | Not covered | `lukas.braendli@example.com` |

`p-uk` is the default. The everyday user and the power user are the same persona. The power user copies, edits, and exports. This plugin has no Advanced options.

## Name variants

Fixture `sh-names` supplies values for my name field and for typed company names.

| Variant | Value |
| --- | --- |
| Greek | Ελένη Καραγιάννη |
| Irish | Aoife Ní Bhraonáin |
| Right to left | نور الهدى |
| Combining marks, NFD | `Ku` + U+0308 + `hn` |
| CJK | 山田 花子 |
| Emoji | Bright Kettle ☕ |
| Formula starts (R-DR-39) | `=Moss & Pike`, `+Pike`, `-Pike`, `@Pike` |
