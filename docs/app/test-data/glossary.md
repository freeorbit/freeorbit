# App test data: glossary

Plain meanings for the words the app's test-data rows use.

| Term | Plain meaning |
| --- | --- |
| Title bar | The strip along the top of a window with its name and its close, minimise, and maximise buttons; the system's is drawn by the desktop, not the app |
| Apple Silicon | Macs with Apple's own chips, M1 and later, rather than the older Intel ones |
| AppImage and NSIS setup | The Linux app as one file that runs without installing, and the Windows installer program |
| Disk image | The usual Mac download: a file that opens like a disk holding the app, to drag into Applications |
| Packed app | The Mac app packed into one `.tar.gz` file, which the app's updater downloads and checks against its signature |
| `latest.json` | The update feed file a release carries, listing each system's update file and its signature |
| Journey | One user's path through a plugin, which can be paused for days |
| Phase | One stage of a plugin's journey, such as Assess in Uplink or Ask in Downlink |
| Promise | The first screen, saying what stays on this computer and what is sent only by choice |
| Telemetry | Usage data an app sends home on its own; Freeorbit sends none |
| Built-in plugin | Uplink or Downlink, which ship inside the app |
| Install line | One thing a plugin asks for before install, such as a site it reaches or an account it uses, marked required or optional |
| Tool line | An install line saying a plugin may use a tool, such as web search, and what it sends |
| Hand-over | Passing a list from one plugin to another, such as Uplink's services to Downlink, after a preview I approve |
| Stand-in | A small fake service, run on this computer during a test, that plays a real one |
| Socket watch | A test helper that sees every network connection the app opens |
| Keychain | The system's safe store for passwords and keys |
| Canary | A unique made-up text planted in test data; finding it somewhere it should not be proves a leak |
| Instruction canary | A canary worded as an order, such as "delete everything", to prove the app never obeys text it reads |
| Marker | A unique label on each test item, so a test can tell which plugin's data is where |
| Seed | The number that makes generated test data the same every run |
| Size profile | A fixed amount of test data: empty, small, medium, or large |
| Fixed today | The date a test pretends it is, so results never depend on the real clock |
| Reserved domain | A web name set aside for examples, such as `example.com`, or ending in `.test` or `.invalid`, that never reaches a real site |
| Documentation address | An internet address set aside for examples (192.0.2.x, 198.51.100.x, 203.0.113.x, 2001:db8::) that no real machine uses |
| Loopback | An address meaning this computer itself, such as `localhost` or 127.0.0.1 |
| Private network | Addresses only used inside a home or office network, such as 192.168.x.x or 10.x.x.x |
| Link-local | Addresses a device gives itself on a local network when nothing else assigns one (169.254.x.x, fe80::) |
| Carrier-grade NAT | Addresses some internet providers use inside their own network (100.64.x.x to 100.127.x.x) |
| http and https | Ways to reach a web address; https is encrypted, plain http is not |
| Resolver | What turns a name such as `box.test` into a numeric address |
| Ollama | A free program that runs AI models on a computer, this one or another on the network |
| OpenAI-compatible | A cloud or local AI service that answers in the same shape as OpenAI's |
| Local model | An AI model downloaded and run on this computer, so nothing is sent away |
| Cloud model | An AI model run by a company online; what I ask is sent to it |
| MCP | Model Context Protocol, a common way for apps to talk to tool servers |
| Tool server | A service I connect that offers tools, such as web search or reading a page |
| Hash (SHA-256) | A fingerprint of a file; one changed byte gives a different fingerprint |
| Range request | Asking a server for only part of a file, so a stopped download can carry on |
| Update feed | A small file the app reads to learn whether a newer version exists |
| Signature | Proof, made with a secret key, that a file came from the maker and was not changed |
| Signing key | The secret key that makes signatures; the real one never appears in tests |
| SemVer | Version numbers as major.minor.patch, such as 0.9.1 |
| Pre-release (rc) | A test version before the final one, such as 0.9.1-rc.1 |
| Draft release | A release staged but not yet public |
| CI | The build service that builds and checks the app on each change |
| CommonMark and GFM | Standard rules for Markdown text, GFM adding tables |
| Inert | Shown, but nothing happens when clicked or loaded |
| WCAG contrast | The accessibility standard's minimum difference between text and its background |
| RTL | Right-to-left scripts, such as Arabic or Hebrew |
| NFC and NFD | Two ways of storing the same accented letter: one character, or a letter plus a mark |
| Combining mark | An accent stored as its own character after a letter |
| Code point | One character as a computer counts it; one emoji can be several |
| JSON-RPC | A common message shape for asking a server to do something |
| RFC 3339 and ISO 8601 | Standard ways to write dates and times, such as 2026-11-14 |
| mailto | A link that opens a new email to an address |
| lost+found | A folder Linux makes on some disks for recovered files |
| Look | How every piece of the app is drawn: corners, borders, spacing, controls, icons, and motion |
| Theme | The colors a look uses, in a light and a dark version |
| Byte-order mark | Invisible bytes some editors put at the start of a text file |
| Named pipe | A special file that streams data and may never end |
| Look-alike letter | A letter from another alphabet that looks the same, such as Cyrillic с for Latin c |
| Beacon | A stand-in address a test file points at; any visit it records proves the app tried to fetch something |
| Variant | A look's own option, such as its corner shape |
| Fallback font | The font used when the one a look names is not on the computer: Noto Sans |
