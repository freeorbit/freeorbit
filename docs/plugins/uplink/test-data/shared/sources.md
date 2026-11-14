# Shared: sources

Each dataset names the sections it follows. Ken's shape check against his own export confirms what public pages leave open, and nothing is copied from it (R-GM-20, R-GM-44).

## Formats

- [RFC 4155](https://www.rfc-editor.org/rfc/rfc4155): mbox.
- [RFC 5322](https://www.rfc-editor.org/rfc/rfc5322), with section 4's obsolete forms, and [RFC 6532](https://www.rfc-editor.org/rfc/rfc6532): messages and UTF-8 headers.
- [RFC 2045](https://www.rfc-editor.org/rfc/rfc2045) to 2049, [RFC 2047](https://www.rfc-editor.org/rfc/rfc2047), and RFC 2231: MIME and encoded words.
- [RFC 2369](https://www.rfc-editor.org/rfc/rfc2369), [RFC 2919](https://www.rfc-editor.org/rfc/rfc2919), [RFC 8058](https://www.rfc-editor.org/rfc/rfc8058), and RFC 6068: list headers, one-click unsubscribe, and `mailto:`.
- [RFC 2426](https://www.rfc-editor.org/rfc/rfc2426) and [RFC 6350](https://www.rfc-editor.org/rfc/rfc6350): vCard 3.0 (`TYPE=pref`) and 4.0 (`PREF=1`).
- [RFC 5545](https://www.rfc-editor.org/rfc/rfc5545): iCalendar.
- [RFC 3986](https://www.rfc-editor.org/rfc/rfc3986) §3.1 and §3.2, [RFC 5891](https://www.rfc-editor.org/rfc/rfc5891), RFC 3492, and [Unicode TS #39](https://www.unicode.org/reports/tr39/): URIs, IDNA2008, Punycode, and confusables.
- CommonMark 0.31.2 and RFC 4180: the checklist export.

## Protocols

- [RFC 9051](https://www.rfc-editor.org/rfc/rfc9051), with RFC 3501 as the floor, [RFC 6154](https://www.rfc-editor.org/rfc/rfc6154), and RFC 5530: IMAP, special-use folders, and response codes.
- [RFC 6409](https://www.rfc-editor.org/rfc/rfc6409) and RFC 4954: submission and SMTP AUTH.
- [RFC 5321](https://www.rfc-editor.org/rfc/rfc5321) §4.2 and §4.5.3.1, and RFC 3463: reply codes, size and recipient limits, and enhanced status codes.
- [RFC 6531](https://www.rfc-editor.org/rfc/rfc6531): SMTPUTF8 and non-ASCII local parts.
- RFC 6352 and RFC 4791: CardDAV and CalDAV, named only because no run uses them (R-GM-61).

## Reserved and fictional values

- [RFC 2606](https://www.rfc-editor.org/rfc/rfc2606), [RFC 6761](https://www.rfc-editor.org/rfc/rfc6761), and [RFC 5737](https://www.rfc-editor.org/rfc/rfc5737): reserved names and documentation addresses.
- [RFC 3696 §3](https://www.rfc-editor.org/rfc/rfc3696#section-3) and RFC 5321 §4.5.3.1.1 to §4.5.3.1.3: address limits.
- NANP 555-0100 to 0199, [Ofcom drama numbers](https://www.ofcom.org.uk/phones-and-broadband/phone-numbers/numbers-for-drama), ISO 4217, and IEC 80000-13.

## Google and Anthropic pages

- Google: [Download your Google data](https://support.google.com/accounts/answer/3024190), [Gmail IMAP extensions](https://developers.google.com/gmail/imap/imap-extensions), and [Sign in with app passwords](https://support.google.com/accounts/answer/185833).
- Google: [Automatically forward Gmail messages](https://support.google.com/mail/answer/10957), which covers adding, confirming, and keeping a copy.
- Google: [Create rules to filter your emails](https://support.google.com/mail/answer/6579), which covers filters and their XML export.
- Google: [Remove Gmail from your Google Account](https://support.google.com/accounts/answer/61177) and [Delete your Google Account](https://support.google.com/mail/answer/32046).
- Anthropic: [Web search tool](https://platform.claude.com/docs/en/agents-and-tools/tool-use/web-search-tool), [Web fetch tool](https://platform.claude.com/docs/en/agents-and-tools/tool-use/web-fetch-tool), and [API errors](https://platform.claude.com/docs/en/api/errors). The Claude stand-in follows them, and the data asserts no field names.

Left to Ken's shape check: Takeout names and split-part naming, the mbox `From ` line, `X-Gmail-Labels` quoting, the filter XML's element and property names, where filters sit, and Gmail's forwarding headers.
