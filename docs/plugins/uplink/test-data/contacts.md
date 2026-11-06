# Uplink test data: Notify contacts

Flows: Notify contacts. Shared rules and personas are in [core.md](core.md).

## Rules

- Whether the plugin can send from a provider is a per-provider flag in the dataset manifest. Tests never infer it from a real provider's name (GM-20; 2026-10-30).
- The no-send path runs with no fake SMTP server listening. Any connection attempt fails the run (GM-20; 2026-10-30).
- A "told" record holds only recipient addresses and when the user marked them. It holds no body canary and no message text (GM-20; 2026-10-30).
- A contact with two emails appears once in Notify, with the email the card marks preferred, otherwise the first in the card (GM-19, GM-20; 2026-11-06).

## Datasets

### D11. Notification recipients and fake SMTP

Covers: GM-19, GM-20, GM-30 (AI-off path).

Starts from: `gmail-notify-ready`, `gmail-notify-partial-fail`, `gmail-notify-guided`.

**What it holds.** The recipient sets come from D06:

- none selected;
- 1 selected;
- 12 selected, including mixed-script names and a contact with two emails;
- 500 selected.

The template is filled with Mara's old and new addresses. A local fake SMTP submission server has these modes:

- all accepted;
- 2 recipients rejected with 550;
- 1 recipient temporarily failing with 451;
- authentication fails with 535;
- the connection drops after 3 of 12 recipients.

There is also a no-send mode. The new address is at one D12 Base provider that the manifest marks as one the plugin cannot send from. No fake SMTP server is offered in this mode, and the run logs any connection attempt as a failure. It uses the same 12-recipient and 500-recipient sets and the same edited subject and body.

**A passing run shows:**

- Nothing is sent before the user confirms.
- The confirmation shows the recipient count.
- The failed recipients are listed and only those are retried.
- Recipients that were sent are not sent again.
- An edited subject with an emoji and an Arabic body are sent intact.
- Selecting none finishes the phase.
- In no-send mode, the user is given every selected address and the edited subject and body to copy. The emoji subject and the Arabic body copy out intact.
- In no-send mode, the copied addresses match the manifest's selected set. Each selected contact appears once. Nobody is added, dropped, or listed twice, at 12 and at 500. For the contact with two emails, the email the card marks preferred is used, otherwise the first in the card (decided 2026-11-06, E2E-051).
- The Notify list shows each contact with an email once, including the contact with two emails, with the same email as above.
- In no-send mode, no fake SMTP server receives a connection, and no message leaves the machine.
- After the user says they told people, that record is kept, and it survives pause and restart (APP-20).
- No-send mode finishes with AI off.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| `vcard-two-emails-pref` | One card whose first EMAIL is a work address, and whose second is marked preferred: `TYPE=pref` under RFC 2426, and in a 4.0 copy `PREF=1` under RFC 6350. The contact shows once, with the preferred email | GM-19, GM-20 | typed at `gmail-prepare-started`, pick the archive, copy contacts, then open Notify |
| `smtp-partial` | 2 recipients get 550, 1 gets 451, and the rest are accepted | GM-20 | stored in `gmail-notify-partial-fail` |
| `notify-no-send` | The new provider is marked as one the plugin cannot send from, with 500 recipients, the contact with two emails, mixed-script names, and an edited subject and body with an emoji, Arabic text, and a line break | GM-20 | stored in `gmail-notify-guided`, the 500-recipient variant |
| `notify-no-send-restart` | The same, but the app restarts after the user copies the message and before they say they told anyone. A second variant restarts after they say it | GM-20 | stored in `gmail-notify-guided`, restart the app after copying, and in the record-done variant |

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-notify-partial-fail` | 12 recipients, with the template edited. The send ended with the `smtp-partial` failures. |
| `gmail-notify-ready` | Mara. D10 `small` checklist. D06 `small` contacts copied. The new address is at a provider the plugin can send from, with the D11 fake SMTP server in all-accepted mode. Notify shows the contacts and the template filled with her old and new addresses. No recipient is selected and nothing is sent. One variant has AI on with the D16 stub (GM-30). |
| `gmail-notify-guided` | Same as `gmail-notify-partial-fail` for recipients and the edited template, but the new address is at the D11 no-send provider. The addresses and the message to copy are shown, and the user has not said they told anyone. One variant has the record done. One variant has the 500-recipient set selected, with the `notify-no-send` subject and body. |

## Gaps

- **Contacts without an email.** It is unclear whether GM-19 hides them or shows them as unreachable.
- **Providers that cannot send.** GM-20 does not say which providers the plugin cannot send from. The data marks one invented provider in the manifest and asserts nothing about real providers.
- **Telling only some.** GM-20 does not say whether the user can record telling only some of the selected people, or only all of them. The data records all 12 and asserts nothing about a partial record.
- **Two emails.** Resolved 2026-11-06 (E2E-051): a contact with two emails uses the one the card marks preferred, otherwise the first in the card. `vcard-two-emails-pref` tests it. GM-20 still does not say whether the copy is one list or one address at a time.
- **Told by copying.** GM-20 does not say whether recipients told this way can be selected again later, or how they show next to those sent by SMTP. The data asserts nothing about this.
