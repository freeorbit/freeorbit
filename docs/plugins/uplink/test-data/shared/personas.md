# Shared: personas

All names are invented, and every address is on a reserved domain (R-19). The default seed is `20261028`. Every dataset and profile uses it unless its own table says otherwise, and the same seed and profile give the same bytes, archive timestamps included (R-38).

| Persona | Role | Zone | Old address | New address | Settings |
| --- | --- | --- | --- | --- | --- |
| Mara Lindqvist | Everyday user, main persona; about 15 years of mail in one Takeout | Australia/Sydney | `mara.lindqvist@gmail.test` | `mara.lindqvist@newmail.example.net` | AI off |
| Tomás Okafor | Power user: own domain, the IMAP door (D28), the export | Europe/Berlin | `tomas.okafor@gmail.test` | `tomas@okafor.example.org`, alias `mail@okafor.example.org` | AI off; AI on with the model stub in D24's `gmail-ask-` states; Claude through its stand-in in D24's Claude states and D25's `gmail-gtab-` states |
| Ines Varga | Nearly empty account (D27 `ines`) | not set | `ines.varga@gmail.test` | `ines.varga@newmail.example.net` | AI off |
| Dariusz Wren | Very large account, stress runs only | America/New_York | `dariusz.wren@gmail.test` | `dariusz.wren@newmail.example.net` | AI off |

## Contact names

The names mix scripts and lengths. From `small` up, every contacts file includes all seven, and `tiny` has the first six. D36 adds its own hand-written cards on top.

- ASCII: Ada Brennan.
- Accented Latin: Zoë Ñúñez-Gómez.
- Cyrillic: Анна Петрова.
- CJK: 山田 花子.
- Arabic: ليلى حداد.
- A single word: Moonbeam.
- A very long name: Maximiliana Theodora von Achternbusch-Pfeilschifter.

Personal contacts use `@example.com`, `@example.org`, or `@example.net`. Work contacts use `@acme-widgets.test` and `@northwind-logistics.test`. Phone numbers follow R-28.
