# Uplink test data: Discover and categorize

Flows: Discover and categorize. Shared rules and personas are in [core.md](core.md).

## Rules

- List-Id and the RFC 2369 list headers create a list match. List-Unsubscribe-Post does so only together with List-Unsubscribe. (2026-10-28)
- When `mailchimp.com`, `sendgrid.net`, or `substack.com` appears as Return-Path, Sender, From, or the List-Id namespace, and the From domain, the Reply-To domain, or the List-Id phrase names another organization, the row is that organization. (2026-10-28)
- The message count is every message attributed to the organization, including messages with no kind of their own. (2026-10-28)
- A message with no Date still counts, and it does not set the earliest or latest date. (2026-10-28)
- A Gmail category label does not by itself create a row, add a kind, or set a category. (2026-10-29)
- Leading and trailing whitespace of any kind, including a tab and a no-break space, is trimmed from an added name. A name of only whitespace adds nothing. Ken decided this on 2026-10-29. (GM-32; 2026-10-29)
- An added service has no domains, no addresses, and no messages in the manifest. It is Unsorted and to do, even when its name matches a catalog service (GM-32; 2026-10-29).
- The Remove fixture is an added service with a status other than to do and its own guide. After Remove, neither its marker nor its row remains (GM-32; 2026-10-29).
- The manifest keeps each message's full date. Each row's first and last year come from it, and a year near midnight on 31 December is not asserted until its zone is decided (GM-13; 2026-11-06).
- A row's place in its category follows the message count the scan shows, sent mail included. The order between equal counts is not asserted (GM-15; 2026-11-07).
- A service added by name sits below every scanned row in its category, including after a move (GM-15, GM-32; 2026-11-07).
- A moved row takes its place in its new category by count (GM-14, GM-15; 2026-11-07).

## Datasets

### D04. Service-mail corpus

Covers: GM-02 (estimate), GM-13, GM-14, GM-15, GM-21, GM-28.

Starts from: `gmail-assessed`, `gmail-scan-partial`.

**What it holds.** The service mail inside D01, also available on its own at each profile size. Each service sends a mix of these kinds of mail:

| Kind | Share of services |
| --- | --- |
| Sign-up | 60% |
| Welcome | 45% |
| Receipt or order | 35% |
| Password reset | 20% |
| Newsletter | 40% |
| Security alert | 10% |
| Plain notification | 30% |

**How services are spread across categories:**

| Category | Share | Example services |
| --- | --- | --- |
| Shopping | 25% | `amazon.com`, `etsy-lane.test` |
| Newsletters | 18% | `substack.com`, `the-weekly-fern.test` |
| Subscriptions | 15% | `netflix.com`, `spotify.com`, `cloudbox-storage.test` |
| Social | 10% | `facebookmail.com`, `linkedin.com`, `pinecone-social.test` |
| Finance | 8% | `paypal.com`, `first-harbor-bank.test` |
| Work | 7% | `github.com`, `acme-widgets.test` sending as a service |
| Government | 4% | `city-permits.gov.test`, `tax-office.gov.test` |
| Health | 4% | `greenleaf-clinic.test`, `bluepeak-pharmacy.test` |
| Unsorted | 9% | Invented services with no clear signal |

About 40% of services use real public domains and 60% use `.test` domains.

**How services and their senders vary:**

- **Volume per service.** Messages per service are Zipf-like, from 1 to 400. 12% of services have exactly one message.
- **Sender shape.**
  - 15% send from subdomains, such as `noreply.github.com` or `mail.first-harbor-bank.test`.
  - 10% send through a platform in `Return-Path` or `Sender`, such as `sendgrid.net` or `mailchimp.com`.
  - 5% changed sender domain partway through their history.
  - 3% use a display name that differs from the domain.
- **Newsletter headers.**
  - 70% of newsletters carry `List-Id` and `List-Unsubscribe`.
  - 30% of newsletters also carry `List-Unsubscribe-Post`.
  - 10% of newsletters carry no list headers at all.
- **Language.** 8% of service mail is not in English. German, Japanese, and Spanish are each represented.
- **Mail that should not count as a service:**
  - person-to-person mail;
  - a contact who sends an invoice by hand;
  - mail from `accounts.google.com`, which is handled as Google system mail.

The manifest records which of these must not become a service. The expected kind and category are only in the manifest. No header in the mail gives them away.

Bodies hold account details only in placeholder form:

- order ids `TEST-<digits>`;
- card `…4242`;
- member ids `TEST-<digits>`;
- one-time codes of six seeded digits.

**A passing run shows:**

- The scan finds one row per organization in the manifest. Subdomains of that organization are the same row. A bulk platform is not the row when the headers name the organization.
- A row appears for a known kind of subject, for list headers, for mail the user sent to a domain that is not a personal mailbox, or for more than one message from the same organization. A single message from a person does not become a row. The message body is not a signal.
- Each row shows the count, the first and last year, and the kinds found, which GM-28 depends on with AI off. No row shows a domain, an address, a subject, or a body.
- D17 is the enumerated mailbox that pins those rules. The shares above still feed GM-14, GM-15, and GM-21.
- The suggested order puts Finance, Government, and Health ahead of Newsletters and Shopping, and is labeled as a suggestion. Within each category, rows run from the most messages to the fewest, by the manifest count. The order between rows with the same count is not asserted. A service added by name sits last in its category.
- Pausing the scan halfway keeps every service found so far.

### D17. Header scan, enumerated

Covers: GM-13. D19 and the GM-28 row reuse this mailbox. Seed `20261028`. The Takeout door and the read-only IMAP door carry the same 35 messages. Every message has the synthetic seed header and a body canary. Subjects use the story's kind words as whole words. The manifest lists every organization, count, date range, and kind. No header states that expected kind. The manifest also records each message's List-Unsubscribe values, mailto and https, exactly as written.

Starts from: `gmail-scan-not-started`, `gmail-scan-paused-early`, `gmail-scan-paused-mid`, `gmail-scan-complete`, `gmail-scan-help-hidden`, `gmail-scan-empty`.

Scan order is the manifest order. After message 4 the rows are Netflix (2 messages, welcome and receipt, 2019 to 2024) and Amazon (1, order, 2023). After message 6 those remain, and Bright Loom appears (2 messages, no subject kind, 2022).

Rows:

1. **netflix.com.** 3 messages. `accounts.netflix.com`, subject "Welcome aboard", 2019-03-15, Category Updates. `info.mail.netflix.com`, subject "Your receipt from us", 2024-11-02, Category Updates. `member.netflix.com`, subject "New episodes this week", 2025-01-20, Category Promotions, plus a quoted user label that contains a comma. Kinds: welcome, receipt. Earliest 2019-03-15. Latest 2025-01-20.
2. **amazon.com.** 1 message. `orders@amazon.com`, subject "Your order", 2023-06-01, Category Updates. Kind: order.
3. **github.com.** 1 message. `noreply@github.com`, subject "Verify your email address", 2022-02-02, Spam. Kind: verify.
4. **paypal.com.** 1 message. `service@paypal.com`, subject "Your statement is ready", 2024-01-15, Trash, Category Updates. Kind: statement. The body ends with card digits `4242`.
5. **spotify.com.** 2 messages. Inbound `no-reply@spotify.com`, subject "Your subscription", 2021-08-08, Category Updates. Sent from Mara to `support@spotify.com`, subject "A song will not play", 2021-08-09, Sent. Kinds: subscription, and that she wrote to them.
6. **linkedin.com.** 1 message. `messages-noreply@linkedin.com`, subject "Finish your sign-up" as a UTF-8 encoded-word, 2018-05-05, Category Social. Kind: sign-up.
7. **first-harbor-bank.test.** 3 messages, from `billing` and `security` subdomains. "Invoice TEST-1001", 2020-04-01, kind invoice. "Security notice", 2020-04-02, kind password or security. "Hello from your branch", 2020-04-03. The third body contains the word "receipt" and a seeded one-time code, which the scan does not use. Earliest 2020-04-01. Latest 2020-04-03.
8. **city-permits.gov.test.** 1 sent message to `permits@city-permits.gov.test`, subject "Question about a form", 2023-12-01. Kind: she wrote to them. The body holds `XX000000T`.
9. **greenleaf-clinic.test.** 1 message. `notes@greenleaf-clinic.test`, subject "March hours", 2024-03-11. `List-Id` and `List-Unsubscribe` (mailto and https) on that domain. No subject kind.
10. **harbor-weekly.test.** 1 message. From `weekly@harbor-weekly.test`, subject "This week on the water", 2025-06-01. Return-Path on `substack.com`. `List-Id` and `List-Unsubscribe` on `harbor-weekly.test`, plus `List-Unsubscribe-Post`. The row is Harbor Weekly.
11. **north-post.test.** 1 message. From `hello@north-post.test`, subject "A note from the shop". Return-Path on `mailchimp.com`. `List-Id` phrase "North Post" with a `mailchimp.com` list namespace. The row is North Post.
12. **blue-kettle.test.** 1 message. From `Blue Kettle <news@mailchimp.com>`, Reply-To `hello@blue-kettle.test`, subject "A note from the kettle". `List-Id` phrase "Blue Kettle". The row is Blue Kettle.
13. **bright-loom.test.** 2 messages. `hello@mail.bright-loom.test` and `news@bright-loom.test`, subjects "Hello" and "A note", 2022-01-01 and 2022-12-31. Return-Path on `sendgrid.net`. No list headers and no kind word. The row exists because the organization wrote more than once.
14. **lane-and-co.test.** 1 message. `ship@lane-and-co.test`, subject "Shipping update", 2024-07-07. Kind: shipping.
15. **oak-and-ore.test.** 1 message. `shop@oak-and-ore.test`, subject "Your order and shipping", 2023-03-03. Kinds: order, shipping.
16. **key-locker.test.** 1 message. `alerts@key-locker.test`, subject "Password changed". Kind: password or security.
17. **mercado-caja.test.** 1 message. Subject "Your receipt for café" as an ISO-8859-1 encoded-word. Kind: receipt.
18. **clock-shop.test.** 5 messages from `clock@clock-shop.test` and `hours@mail.clock-shop.test`, subjects "Hello", "A note", "Hours", "A visit", and "Still here". Dates: 1970-01-01, both sides of the 2026-10-04 Sydney DST change, 2026-11-01 in `America/New_York`, and 2030-01-01. No subject kind. Earliest 1970-01-01. Latest 2030-01-01.
19. **acme-billing.test.** 1 sent message to `billing@acme-billing.test`, subject "Please send the papers", 2024-10-01. Kind: she wrote to them.
20. **acme-widgets.test.** 1 sent message to Nia Okonkwo at `nia.okonkwo@acme-widgets.test`, subject "The Tuesday notes". Kind: she wrote to them. The address is a work contact, not a personal mailbox.

The manifest keeps each message's full date, and gives each row's first and last year from it. Clock Shop shows 1970 and 2030. A row whose messages fall in one year shows that year. Whether it shows once or twice is not asserted.

Messages that leave no row:

- Ada Pell, one message, subject "Lunch Thursday?", `ada.pell@example.com`.
- Two sent messages to Jonas Berg at `jonas.berg@example.org`, subjects "The photos" and "See you soon".
- `news@quiet-press.test`, one message, subject "Hi". The body contains "welcome".
- `clips@lone-clip.test`, one message, subject "Hi", attachment name `receipt.pdf`.

Takeout writes the category as `Category Promotions`, `Category Updates`, `Category Social`, and `Category Personal` in `X-Gmail-Labels`. GitHub is in Spam and PayPal is in Trash, and both still count. `mailchimp.com`, `sendgrid.net`, and `substack.com` are not rows of their own.

**A passing run shows** the 20 rows with the counts, first and last years, and kinds above, progress against 35 messages, and an unchanged archive. No row shows a full date, a domain, an address, a subject, or a body. The step explanation is on screen with AI off.
- Suggested order: among the `.test` rows in Unsorted, `clock-shop.test` (5) is above `bright-loom.test` (2), which is above every one-message Unsorted `.test` row. The order among those one-message rows is not asserted. Real-domain rows are not placed, because their category comes from the shipped catalog.

### D18. Services added by name

Covers: GM-18 (added services in the counts), GM-32. None of these names appear in a From, a subject, or a List-Id in D17. Each is added on its own, starting from `gmail-scan-complete`.

Starts from: `gmail-scan-complete`, `gmail-service-just-added`, `gmail-service-added-edited`, `gmail-service-added-removed`.

- `Lumen Ferry`, the invented name the journeys add, edit, and remove.
- `IKEA`, a real brand with no mail in D17.
- `Quay Lockers`. D18's dataset-local catalog lists it as `quay-lockers.test`, Finance, with a shipped guide. It has no mail in D17.
- `Café Nord`
- `Северный Причал`
- `北海食堂`
- `ميناء النور`
- `Q`
- `North Ferry Cooperative of the Western Test Harbor District Limited` (80 characters)
- `@Pier 9 | "North, Dock"`, with a literal pipe, quotes, and a comma, starting with `@`.
- `<TAB><SP>Lumen Ferry<NBSP>`, typed with the surrounding blanks, on a fresh `gmail-scan-complete`.

**A passing run shows** each name adds one row, shown as typed with leading and trailing blanks trimmed. The row says Mara added it. It is to do and Unsorted, including `Quay Lockers`. The open service shows no domains and no addresses, and says there is no mail behind it. Each add raises the to do count by one. A scanned row has no Remove. Every added row has Remove.
- Each added row sits below every scanned row in Unsorted, including `Quay Lockers`. In `gmail-service-added-edited`, after the move, Lumen Ferry sits last in Shopping.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| `svc-no-list-headers` | A newsletter with no List-Id or List-Unsubscribe | GM-13 | typed at `gmail-prepare-started`, pick the archive, then run the scan |
| `svc-via-platform` | A service whose From is its own domain, with Return-Path at `sendgrid.net` | GM-14 | typed at `gmail-prepare-started`, pick the archive, then run the scan |
| `svc-domain-change` | A `.test` service that moved from `old-brand.test` to `new-brand.test` | GM-14 | typed at `gmail-prepare-started`, pick the archive, then run the scan |
| `svc-reset-only` | A service with only a password reset message | GM-13 | typed at `gmail-prepare-started`, pick the archive, then run the scan |
| `svc-non-english` | Sign-up mail in German and Japanese | GM-13 | typed at `gmail-prepare-started`, pick the archive, then run the scan |
| `svc-false-receipt` | A contact sends "Invoice TEST-0042" by hand. It must not become a service. | GM-13, GM-14 | typed at `gmail-prepare-started`, pick the archive, then run the scan |
| `svc-google-system` | Security alerts from `accounts.google.com` | GM-13 | typed at `gmail-prepare-started`, pick the archive, then run the scan |
| `scan-truncated-at-6` | D17's mbox ends in the middle of message 6's headers. Messages 1 through 5 are whole, so Bright Loom has only its first bland message | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `scan-missing-date` | A second Netflix message has no Date header | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `scan-missing-from` | No From, no Reply-To, and no List-Id. Subject "Your receipt" | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `scan-empty-subject` | `blank-subject.test`, no Subject and no list headers | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `scan-long-subject` | `long-subject.test`. The subject is 1,000 characters and ends with the word "receipt" | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `scan-word-inside-word` | `border-office.test`, subject "Border paperwork" | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `scan-list-unsubscribe-only` | `list-only.test`, subject "Hello", only a `List-Unsubscribe` mailto on that domain | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `scan-localhost-list-id` | `List-Id` phrase "Picnic list" and a `localhost` list identifier as in RFC 2919 | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `scan-duplicate-message-id` | The Amazon message appears twice with one Message-ID | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `scan-category-only` | `lone-promo.test`, subject "Hi there", label Category Promotions, no other signal | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `scan-cc-only` | Mara writes to Jonas and Cc `hello@cc-only.test` | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `scan-year-edge-tz` | A D17 variant whose Amazon message is dated `Wed, 31 Dec 2025 23:30:00 -0500`. That is 2026 in UTC, Berlin, and Sydney, and 2025 in the sender's zone. Exactly one of 2025 or 2026 shows. Which one is not asserted (see Gaps) | GM-13 | typed at `gmail-prepare-started`, pick the D17 variant, then run the scan |
| `add-empty-name` | The typed name is empty, then only spaces, then only a tab and two no-break spaces, then only an ideographic space (U+3000). Each try adds nothing, and the counts are unchanged | GM-32 | typed at `gmail-scan-complete` |
| `add-already-there` | On `gmail-scan-complete`, typing `<SP>harbor WEEKLY<NBSP>` adds no row. Harbor Weekly opens, and a line says it is already on the list. On `gmail-service-just-added`, typing `<TAB>LUMEN FERRY` gives the same outcome for Lumen Ferry. The counts are unchanged | GM-32 | typed at `gmail-scan-complete`, then `<TAB>LUMEN FERRY` at `gmail-service-just-added` |

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-scan-partial` | The D04 scan was paused at 50%, and the services found so far are kept. |
| `gmail-scan-not-started` | Mara, AI off, D17 chosen, scan not run, step explanation visible. |
| `gmail-scan-paused-early` | Paused after D17 message 4. Netflix and Amazon are kept. |
| `gmail-scan-paused-mid` | Paused after D17 message 6. Bright Loom is kept as well. |
| `gmail-scan-help-hidden` | `gmail-scan-complete` with the explanation hidden. After a restart it is still hidden. |
| `gmail-scan-empty` | Ines, scan finished, zero rows, explanation visible, AI off. One variant has Downlink installed and on. |
| `gmail-service-just-added` | From `gmail-scan-complete`. `Lumen Ferry` is present, marked as added, to do, Unsorted. Every row is to do, so the filter "done" matches none and shows an empty list. Scanned rows have no Remove. |
| `gmail-service-added-edited` | From `gmail-service-just-added`, the script runs in order. Mara moves Lumen Ferry to Shopping, marks it skipped, and writes one own section holding `DLPH-OWN-GUIDE-4`. After pause, then restart, then an app update, all of it remains. |
| `gmail-service-added-removed` | From `gmail-service-added-edited`, Mara taps Remove. The confirm says that its status and her guide go with it. Keep it leaves everything unchanged. Remove leaves the 20 scanned rows. No Lumen Ferry row remains, `DLPH-OWN-GUIDE-4` is nowhere in the checklist, and the counts match `gmail-scan-complete`. |

## Gaps

- **Assess and Discover without a live connection.** Resolved 2026-10-28. They run from the archive. D04 is scanned from the archive.
- **Category label alone.** Resolved 2026-10-29. A Gmail category label does not by itself create a row, add a kind, or set a category. `scan-category-only` expects no row.
- **Kind on a repeated sender.** When the only reason for a row is a second message, or list headers, GM-13 does not name a kind to display. D17 expects the row, with no subject kind.
- **Cc.** GM-13 does not say whether Cc counts as "who I wrote to". `scan-cc-only` has no expected row yet.
- **A name already on the list.** Resolved 2026-10-29. The service opens with a line. `add-already-there` expects no new row.
- **List-Id with no organization.** A `localhost` List-Id has no domain to name the row. `scan-localhost-list-id` has no expected name yet.
- **One message twice.** A duplicated Message-ID has no stated count. `scan-duplicate-message-id` has no expected count yet.
- **A public suffix.** D17 uses two-label domains. A suffix such as `co.uk` is not covered.
- **Category label spelling.** Takeout samples use `Category Promotions`. The Gmail API uses `CATEGORY_PROMOTIONS`. D17 uses the Takeout spelling on the archive until a shape check says otherwise.
- **Order inside the suggestion.** GM-15 now orders a category by mail, with added services last. It still does not set the order among Finance, Government, and Health, the place of Subscriptions, Social, Work, and Unsorted, the order between rows with the same count, whether mail I sent counts as mail from the service (Spotify: 1 in, 1 sent), the order among several added services, or whether a move after a reorder by the user re-sorts the row.
- **A category the user did not move.** The stories do not say whether a service the user left alone follows a newer catalog category.
- **An added service on the scan list.** GM-32 puts an added service on the checklist. It does not say whether the scan list gains that row too.
- **An added name that is in the catalog.** Resolved 2026-10-29. `Quay Lockers` stays Unsorted and to do, and shows the catalog's shipped guide.
- **Address markers.** The D17 addresses do not carry `dlph-addr-<n>` as the rules ask, and D17 is already built. D19 checks for no addresses against the literal list in the D17 manifest instead.
- **Year at a boundary.** GM-13 shows years. It does not say whether the user's zone, the sender's zone, or UTC decides the year of a message near midnight on 31 December. `scan-year-edge-tz` asserts only that one year shows.
- **One-year rows.** GM-13 does not say how a row whose first and last year match shows. D17 asserts the year only.
