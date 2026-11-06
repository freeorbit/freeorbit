# Downlink test data: formats

## Rules

The input and output formats, the public spec for each, and details to confirm by shape check.

- Export: CSV per RFC 4180, in UTF-8. Confirm the header row, quoted commas, quotes, and line breaks inside multi-line letters, and non-Latin names that open correctly in a spreadsheet. (2026-11-04)
- Export cells that start with `=`, `+`, `-`, or `@` must not run as formulas in a spreadsheet. Fixtures include notes and names that start with each one. (2026-11-04)
- Mail draft: a `mailto:` URI per RFC 6068. Confirm the encoding of the subject and body, line breaks, non-ASCII text, and a long letter near common URI length limits. (2026-11-04)
- Email addresses entered by hand are checked as an addr-spec under RFC 5322 section 3.4.1. Fixtures include near misses, and valid but unusual forms such as plus tags and subdomains. (2026-11-04)
- Web form addresses are `https` URLs per RFC 3986. Fixtures include `http`, a bare domain, a `javascript:` scheme, and internationalized domains per RFC 5890. (2026-11-04)
- Uplink domains include an internationalized domain and its punycode form, a subdomain, and mixed case. Matching should treat them as the same company where the story says so. (2026-11-04)
- Dates are calendar dates in ISO 8601 form. Deadline fixtures cover month ends (31 January plus one month), 29 February, a send on the last day of the year, and the European daylight saving switches. (2026-11-04)
- Countries are ISO 3166-1 alpha-2 codes. They include every EU and EEA member and the UK, plus at least one uncovered country. (2026-11-04)
- Letters are plain UTF-8 text. Fixtures include right-to-left text, emoji, combining marks, and very long fields. (2026-11-04)
- Deadline fixtures record both the plain calendar-month due date and the next-working-day one. The test asserts the one the shipped law row picks. (2026-11-04)
- Public holiday fixtures use only holidays that are published and fixed for the year used, such as the UK late May bank holiday 2026. (2026-11-04)
- Domain matching fixtures use the Public Suffix List as published. Trap domains on a real top-level domain use a real service's public domain. Otherwise they go on `.test`, never an invented name on a real top-level domain. (2026-11-04)
- Export fixtures include one request whose letters together pass 32,767 characters, the spreadsheet cell limit. (2026-11-04)
