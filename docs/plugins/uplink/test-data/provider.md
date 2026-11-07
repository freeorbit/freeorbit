# Uplink test data: Choose a provider and set up the account

Flows: Choose a provider, Set up the new account. Shared rules and personas are in [core.md](core.md).

## Rules

- A synthetic provider snapshot names its seed and its date, and does not depend on the clock. (2026-10-28)
- Address checks run with the network blocked, or against a fake resolver, never against real DNS. (2026-10-28)
- Each provider in a synthetic snapshot has a setup guide whose text holds `DLPH-SETUP-GUIDE-<n>`, so a check can tell which provider's guide is on screen (GM-06; 2026-10-29).
- Setup-step checks find the three things the plugin cannot do, the action on the provider's site, and when to come back. They do not assert the wording (GM-06; 2026-10-29).
- An own-domain address is accepted, and the own-domain note shows with its Advanced tag, in every state. No dataset or state sets an advanced mode. Tightened 2026-11-06 (E2E-048). (GM-24; 2026-10-29)

## Datasets

### D12. Provider snapshots and the pick

Covers: GM-03, GM-04 (AI-off path). Replaces the questionnaire answer sets, which the revised stories dropped.

Starts from: `gmail-provider-list`, `gmail-provider-chosen`, `gmail-provider-snapshot-grew`, `gmail-provider-repick-after-copy`, `gmail-provider-empty-account`.

**What it holds.** Provider snapshots, each with a date. Every row states the five facts: privacy, price, own domain, encryption, and storage. The variants are:

- **Base**, 6 invented providers under `.test`, dated 2026-09-15. The rows vary on purpose:
  - Harbor Post (`harborpost.test`): a free tier; a custom domain needs a paid plan, in EUR a month; end-to-end between its own users; 1 GB free and 15 GB paid.
  - Kestrel Mail (`kestrel-mail.test`): no free tier, a 30-day trial; USD a month; a custom domain included; encryption at rest only; 50 GB.
  - Lumen Box (`lumenbox.test`): a free tier; no custom domains at any price; optional PGP; 500 MB.
  - Северная Почта (`sever-mail.test`): a Cyrillic name; CHF a year; storage in TiB; the encryption fact is "not stated".
  - 雲郵 (`yunyou.test`): a CJK name; JPY with no decimals; encryption as a paid add-on.
  - The Exceptionally Long-Named Cooperative Electronic Mail Service of the Northern Valleys (`northern-valleys.test`): free; "unlimited" storage; a privacy line of about 600 characters.
- **Grows**: Base plus Quillfeather Mail (`quillfeather.test`), dated 2026-10-20.
- **Many**: 40 invented providers from the seed, with the facts spread over the Base variations. The names mix ASCII, accented Latin, Cyrillic, CJK, Arabic, and one very long name.
- **Single**: Harbor Post only.
- **Shipped shape check**: the snapshot that ships with the app, which names real providers. It checks shape only: a date, at least one row, and all five facts on every row, with price stating the free tier. It asserts no fact value, so a refreshed snapshot does not break it.
- **Re-pick after copy**: Mara's mailbox has 3 folders of 40 messages each (Inbox, Receipts, Work). She picks Harbor Post, enters `mara.lindqvist@newmail.example.net`, and copies Inbox and Receipts (80 messages) to the D08 fake mailbox. Then she goes back and picks Kestrel Mail.

**A passing run shows:**

- Every row is shown with all five facts. Price states the free tier, and says when a custom domain or encryption needs a paid plan. There is no full price table.
- The snapshot date is shown, with the advice to check prices on the provider's own site.
- Nothing is scored, sorted by fit, or hidden, and nothing is picked for the user.
- The order is the same for Mara, Tomás, Ines, and Dariusz, with AI on or off.
- Grows shows seven rows that read like Base, and the new date. A Harbor Post pick made under Base is still Harbor Post after Grows loads.
- Many shows all 40 rows, reachable, with the same five facts in the same places, and none collapsed or filtered away.
- Single renders, and its one row can be picked.
- After the re-pick, the D08 mailbox still holds the 80 messages and its log has no delete, expunge, or move. The fake Gmail write log is empty. The pick is Kestrel Mail, and the 80 copied messages still count as copied.
- Every variant finishes with AI off and no model.

### D13. New-address inputs

Covers: GM-06, GM-24.

Starts from: `gmail-setup-paused`, `gmail-advanced-own-domain`, `gmail-provider-repick-after-copy`.

**What it holds.** Inputs for the new-address field.

Accepted:

- `mara.lindqvist@newmail.example.net`;
- an uppercase version of the same;
- `mara.lindqvist+move@newmail.example.net`;
- a 64-character local part;
- `tomas@okafor.example.org`;
- an address on a domain that is not the picked provider's, such as `mara.lindqvist@other-provider.example.net` while Kestrel Mail is picked.

Refused:

- the old address `mara.lindqvist@gmail.test`;
- an address with no `@`;
- a 65-character local part;
- `user@localhost`.

Unclear:

- an IDN domain written in Unicode and the same domain in `xn--` form.

**Own-domain run.**

Tomás has picked Kestrel Mail and enters the `addr-own-*` fixtures. Both `tomas@okafor.example.org` and the alias `mail@okafor.example.org` are accepted. The own-domain note shows with its Advanced tag.

**A passing run shows:**

- Each input gets the expected accept or refuse result, and refused inputs keep the user on the address step.
- The setup step shows the own-domain note with the Advanced tag, for Mara and for Tomás, in every state that reaches setup. The note says that domain registration and DNS happen at the registrar and the provider. Settings has no switch that changes it.
- An address on a domain that is not the picked provider's, such as `mara.lindqvist@other-provider.example.net` under Kestrel Mail, is accepted and becomes the new address.
- The guide shown is the one for the picked provider. Its `DLPH-SETUP-GUIDE-<n>` marker matches the pick in the manifest. After a D12 re-pick to a second provider, the step shows that provider's marker and no longer shows the first one.
- The guide or the step's help names the three things the plugin cannot do: create the account, pay, and pass the provider's identity checks. The help also says what the user does on the provider's site and when to come back. The check looks for each item. It does not check the wording.
- From `gmail-setup-paused`, a pause and restart reopens the setup step with the same provider's guide marker and an empty address field. No later phase has started.
- No request leaves the machine to register a domain or change DNS, and the step completes with the network blocked.
- The accepted own-domain address is the new address for forwarding (GM-11) and the notice (GM-20).
- The step finishes with AI off.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| `addr-inputs` | The D13 accepted, refused, and unclear inputs | GM-06, GM-24 | typed at `gmail-setup-paused` |
| `addr-own-accept` | Accepted: `tomas@okafor.example.org`, `tomas@mail.okafor.example.org`, `Tomas@OKAFOR.Example.ORG` (the domain compares without case), and `tomas+move@okafor.example.org`. The own-domain note shows with its Advanced tag | GM-24 | typed at `gmail-advanced-own-domain` |
| `addr-own-refuse` | Refused: a zero-width space in the domain, a 65-octet local part, a 64-character label, a 255-octet address, `tomas@@okafor.example.org`, `@okafor.example.org`, `tomas@okafor.invalid`, and `tomas@localhost` | GM-24 | typed at `gmail-advanced-own-domain` |
| `addr-own-unclear` | No verdict yet (see Gaps): spaces around the address, a pasted display name, `mailto:`, an IDN domain in Unicode and as `xn--`, a Cyrillic `о` for the Latin `o`, `tomás@`, a quoted local part, `tomas@[192.0.2.10]`, a trailing dot, `tomas@okafor`, the old address, and another address on the old domain | GM-24 | typed at `gmail-advanced-own-domain` |
| `setup-guide-missing` | A synthetic snapshot provider with no setup guide. No verdict yet (see Gaps). Kept apart from the D12 snapshots the passing runs use. | GM-06 | unit |
| `snapshot-empty` | A dated snapshot with no providers | GM-03 | unit |
| `snapshot-no-date` | Provider rows and no date | GM-03 | unit |
| `snapshot-dates` | Dated 2027-01-01, later than the test clock, and dated 2024-03-31, over two years old | GM-03 | unit |
| `snapshot-date-tz-edge` | The date shown at 23:30 in America/New_York and at 00:30 in Australia/Sydney. It must not shift by a day. | GM-03 | unit |
| `snapshot-missing-fact` | One row has no encryption fact. The row stays, and the gap is stated. | GM-03 | unit |
| `snapshot-duplicate-row` | The same provider twice | GM-03 | unit |
| `snapshot-mixed-units` | MB, GB, GiB, TiB, and "unlimited" on one list | GM-03 | unit |
| `snapshot-mixed-currency` | EUR, USD, CHF, and JPY on one list, a price of zero, and "trial only" | GM-03 | unit |
| `snapshot-drops-picked` | A newer snapshot no longer lists the picked provider | GM-04 | unit |
| `snapshot-renames-picked` | A newer snapshot renames the picked provider | GM-04 | unit |

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-provider-list` | The provider list is open with nothing picked. |
| `gmail-provider-chosen` | One provider is picked. The setup guide is next, and no address is entered. |
| `gmail-provider-snapshot-grew` | Same as `gmail-provider-chosen`, with the D12 Grows snapshot loaded after the pick. |
| `gmail-provider-repick-after-copy` | The D12 re-pick state: Inbox and Receipts copied, Work not, and Mara back on the provider list. |
| `gmail-provider-empty-account` | Ines, with the `empty` profile, on the provider list with nothing picked. |
| `gmail-setup-paused` | Kestrel Mail is picked, and its setup guide is shown with its `DLPH-SETUP-GUIDE-<n>` marker. No new address is entered. The own-domain note shows with its Advanced tag (GM-06 pause and resume, GM-24). |
| `gmail-advanced-own-domain` | Tomás, with a provider picked, at setup with `tomas@okafor.example.org` entered. |
| `gmail-provider-picked` | `gmail-assessed` (D01 `small`), continued: the summary showed 600 messages, 60 contacts, 2 calendars, and about 40 services. One provider from the D12 snapshot is picked, still on Choose a provider. No address is entered and no mail is copied (GM-02, GM-03, GM-04; 2026-11-09). |

## Gaps

- **Address rules.** Resolved 2026-10-29. Spaces around the address are dropped. A pasted name, `mailto:`, or a space inside is refused. Accented and non-Latin letters are refused, and an `xn--` domain is accepted. Nothing is looked up on the network. A re-pick keeps the address and says which provider it was entered under. The Unclear lines and `addr-own-unclear` are sorted into accepted and refused from this when that fixture is built.
- **Setup guide content.** GM-06 says the guide matches the pick. It does not say what the step shows when the snapshot has no guide for the picked provider (`setup-guide-missing`). It also does not say whether a typed address that has not been accepted yet survives a pause.
- **Provider list order.** GM-03 does not set an order. The data can show the order is the same for everyone, not which order is right.
- **The privacy fact.** GM-03 does not say what it holds: the country, ads, logging, or something else. D12 treats it as free text.
- **Broken snapshots.** GM-03 does not say how a missing fact, a duplicate row, an empty snapshot, or a stale date is shown. The fixtures exist, and most have no expected result yet.
- **A picked provider that leaves.** GM-04 covers an added provider, not a picked one that a later snapshot removes or renames.
- **Advanced mode.** Resolved 2026-11-06 (E2E-048). Settings has no advanced-mode setting. The own-domain note and the IMAP door show for everyone, with the Advanced tag, and no dataset switches a mode.

## Proposed rules

- "Any domain" in GM-24 still refuses `localhost` and `.invalid`, because RFC 6761 reserves them and no mail can arrive there.
