# Uplink test data: Forwarding, filters, and stragglers

Flows: Forwarding and filters, Monitor stragglers. Shared rules and personas are in [core.md](core.md).

## Rules

- Straggler mail is addressed to the old `gmail.test` address and delivered to the fake new mailbox with forwarding headers. It never touches a real mailbox. (2026-10-28)
- Forwarding-confirmation mail may use Google's real sender domain, with a seeded code, in English plus one other language. (2026-10-28)
- The path where the new mailbox cannot be read uses a fake new mailbox that refuses login, and a variant with no listener. Neither reaches the network. Accepted 2026-10-30. (GM-21; 2026-10-30)
- A newer Takeout for Monitor uses the same seed's mailbox with a later seeded archive timestamp, plus the straggler mix as mail received at Gmail. Accepted 2026-10-30. (GM-21; 2026-10-30)
- Reading a newer Takeout causes no write to the fake new mailbox, and leaves the Prepare archive's manifest counts and the move results unchanged. Accepted 2026-10-30. (GM-21; 2026-10-30)
- Checks that watching goes on deliver straggler mail after a finished journey state. After Stop, a delivered message proposes nothing. Accepted 2026-10-30. (GM-21; 2026-10-30)
- Whether the app can read a provider's new mailbox is a per-provider flag in the dataset manifest, like the send flag. Tests never infer it from a real provider's name (GM-21; 2026-11-06).
- Monitor and finished journey states are at Fastmail, with a GreenMail watch mailbox of their own that `greenmail start` fills with the D09 mail. The unreadable variant is at Proton. They are the shipped providers the app can and cannot read, since scenarios pick only from the shipped list. Changed 2026-11-06 (E2E-050). (GM-21; 2026-11-06)

## Datasets

### D05. Labels and filters

Covers: GM-07 (folder list and exclude), GM-12.

Starts from: `gmail-move-ready`, `gmail-filters-reviewed`.

**What it holds.** Mara's `typical` labels:

- the system labels: Inbox, Sent, Drafts, Spam, Trash, Important, Starred, Unread, Opened, Archived, Chat, and the four Category labels;
- 30 user labels, including nesting with `/`, a label with a comma, a quoted label, an emoji label, an Arabic label, and a 225-character label.

Filters come in the Atom XML shape Gmail exports, pending the shape check of where Takeout puts them:

- filters by sender, by a `.test` contact address, by subject, and by `has:attachment`;
- one filter that forwards to `old.forward@example.org`;
- one filter that points at a deleted label;
- one filter with non-ASCII criteria.

**A passing run shows:**

- The GM-07 folder list follows the rule decided on 2026-10-30: a folder is a Gmail label other than Important, Starred, Unread, Opened, All Mail, and the Category labels. A message with no folder label is Archived. Spam and Trash start unticked. The manifest holds the expected list.
- GM-12 lists every filter and label, and nothing is recreated.
- The "recreate myself" and "ignore" marks survive pause and restart.

### D09. Forwarding confirmation and stragglers

Covers: GM-11, GM-21.

Starts from: `gmail-forwarding-pending`, `gmail-monitor-proposals`, `gmail-monitor-unreadable`, `gmail-monitor-newer-takeout`, `gmail-finished-dormant`, `gmail-finished-deleted`, `gmail-monitor-stopped`.

**What it holds.** Mail delivered to the fake new mailbox:

- **Google's forwarding-confirmation mail.** The real public sender domain is allowed for this mail. The subject and body follow the shape in the help page, with a seeded six-digit code, in English and in German.
- **Straggler mail sent to `mara.lindqvist@gmail.test` after forwarding started.** It carries forwarding headers such as `Delivered-To` and `X-Forwarded-To`. Over 30 simulated days it is a mix of:
  - mail from a service already on the checklist;
  - mail from two new services, one real and one `.test`;
  - a second message from a service the user already dismissed;
  - personal mail.
- **A newer Takeout of the same mailbox.** D01 `small` from seed `20261028`, with the archive timestamp 30 simulated days after the Prepare archive. The same straggler mix is stored as mail received at Gmail, so it has no forwarding headers. Part names follow the Takeout shape, with the later seeded timestamp.
- **Provider.** Every Monitor and finished state is at Fastmail, which the app can read. The new mailbox is the GreenMail user `watch@newmail.example.net`, apart from the D08 copy target. The state is built after the straggler mix was forwarded and checked. `greenmail start` fills that mailbox with the mix and the late batch, and the user connects it on Move again, since scenarios keep no password (decided 2026-11-06, E2E-050).
- **Late batch.** In the GreenMail watch mailbox. One message from a third new `.test` service arrives after the journey is finished. One message from a fourth new `.test` service arrives after watching is stopped.
- **Unreadable new mailbox.** Two variants of the fake new mailbox: one refuses login, and one has no listener.

**A passing run shows:**

- The steps say when Google will send the confirmation.
- Only the new services are proposed.
- A dismissed service stays dismissed.
- Personal mail proposes nothing.
- An accepted proposal gets the GM-17 statuses.
- With either unreadable variant, the step says a newer Takeout can be brought in to look for new senders.
- The newer Takeout proposes the same two new services as the forwarded path. It proposes nothing for a service already on the checklist, for the dismissed service, or for personal mail.
- After the newer Takeout is read, the Prepare archive's manifest counts, the checklist rows, and the D08 move results are unchanged. The fake new mailbox logs no APPEND or other write while it is read.
- Leaving Monitor and coming back keeps pending proposals pending and dismissed proposals dismissed.
- From `gmail-finished-dormant` or `gmail-finished-deleted`, both at Fastmail, the late batch's third service is proposed once the watch mailbox is connected and checked. From `gmail-monitor-stopped`, the fourth service proposes nothing, and the proposals pending before the stop are still there. In the variant of `gmail-finished-dormant` at Proton, which the app cannot read, the late batch proposes nothing and the step says a newer Takeout can be brought in.
- The step's help says what is watched and that nothing is added until the user accepts it. Checks find these two things, not the wording.
- With AI off from the start, the step finishes.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| `filters-empty` | A filters file with no entries | GM-12 | typed at `gmail-prepare-started`, pick the archive, then open the filters |
| `filters-deleted-label` | A filter pointing at a label that no longer exists | GM-12 | typed at `gmail-prepare-started`, pick the archive, then open the filters |
| `fwd-confirm-twice` | The confirmation mail arrives twice, with different codes | GM-11 | stored in `gmail-forwarding-pending`, the D09 variant that delivers the confirmation twice |
| `fwd-confirm-never` | No confirmation mail ever arrives | GM-11 | stored in `gmail-forwarding-pending`, the D09 variant that delivers no confirmation |
| `straggler-dismissed-again` | A second message from a dismissed service | GM-21 | stored in `gmail-monitor-proposals` |
| `monitor-mailbox-login-refused` | The fake new mailbox refuses login during Monitor. The step offers a newer Takeout. | GM-21 | stored in `gmail-monitor-unreadable` |
| `monitor-mailbox-no-listener` | Nothing listens where the new mailbox should be. Same expectation as the row above. | GM-21 | stored in `gmail-monitor-unreadable`, the no-listener variant |
| `monitor-takeout-same-as-prepare` | The "newer" Takeout is the Prepare archive again. It proposes nothing, and the archive and the move are unchanged. | GM-21 | typed at `gmail-monitor-unreadable`, pick the Prepare archive again |
| `monitor-takeout-older` | The archive is older than the Prepare archive. Data asserts only that the Prepare archive and the move are unchanged. | GM-21 | typed at `gmail-monitor-unreadable`, pick the older archive |

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-forwarding-pending` | A forwarding address was added, and the confirmation is waiting in D09. Keep-a-copy is at its default. |
| `gmail-filters-reviewed` | The D05 filters and labels are shown, with half marked. |
| `gmail-monitor-proposals` | Monitor is active at Fastmail, with the GreenMail watch mailbox. The D09 stragglers were checked: two proposals pending and one dismissed. |
| `gmail-monitor-unreadable` | Monitor is active, and the fake new mailbox refuses login. No proposals yet. One variant has nothing listening where the new mailbox should be. |
| `gmail-monitor-newer-takeout` | From `gmail-monitor-unreadable`, D09's newer Takeout has been read. Two proposals are pending. |
| `gmail-monitor-stopped` | From `gmail-finished-dormant`, the user returned to Monitor and stopped watching. |

## Gaps

- **Forwarding with Takeout only.** GM-11 needs a change in Gmail settings, which the plugin cannot read from an archive. The data only covers what arrives at the new address (D09). It cannot cover checking that forwarding is on at Google.
- **Where Monitor's mail comes from.** Resolved 2026-10-28. GM-21 watches the new mailbox for mail the snapshot missed. Where that mailbox cannot be read, a newer Takeout can be brought in. D09 is forwarded mail at the new mailbox.
- **Which labels count as folders.** Resolved 2026-10-30. See D05.
- **Filters in Takeout.** It is unclear whether Takeout includes filters at all, or whether the user exports them separately. GM-12 data waits on the shape check.
- **A second archive.** Resolved for Monitor on 2026-10-30. GM-21 reads a newer Takeout only for new senders. It does not replace the Prepare archive or clear the move. Still open for a fresh start.
- **Older or foreign archive at Monitor.** GM-21 does not say what happens when the archive brought in is older than the Prepare archive, or comes from a different Gmail address. Data asserts only that nothing from Prepare changes.
- **Stopping the watch.** Resolved 2026-10-30. Pending proposals stay after Stop, and watching can be started again. Nothing new is proposed while stopped.
