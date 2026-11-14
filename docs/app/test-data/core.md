# App test data: core rules

Rules every app flow area shares. Sources, personas, and size profiles are in [shared/](shared/README.md).

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-APP-01 | Never sent or stored | craft | Every person, the user included, is invented and uses `example.com`, `example.org`, or `example.net`; never a real person, and never the maintainer's name, handle, or address | APP-01, APP-21, APP-37 | 2026-11-14 |
| R-APP-02 | Never sent or stored | safety | Every secret placeholder (API key, backup passphrase, app password) holds an `APPCANARY-` token; once saved, no log, database, backup, or screen text holds it | APP-14, APP-21, APP-44 | 2026-11-14 |
| R-APP-03 | Never sent or stored | safety | Typed questions hold their own `APPCANARY-` token; no file under the data folder or in any backup holds it, before or after quit | APP-29 | 2026-11-14 |
| R-APP-04 | Never sent or stored | safety | A stand-in's refusal echoes the key it was sent; the error shown holds no run of 4 or more of the key's characters | APP-14, APP-44 | 2026-11-14 |
| R-APP-05 | Never sent or stored | safety | With every default left, first launch through the catalog opens no outbound connection; the test watches every socket, loopback stand-ins included | APP-01, APP-28 | 2026-11-14 |
| R-APP-06 | Never sent or stored | craft | Each run uses a temporary home and data folder; no real home path or user name appears in data or expected output | APP-18, APP-21 | 2026-11-14 |
| R-APP-07 | Data markers | craft | App datasets mark items `APPMARK-<plugin>-NNNN` and canaries `APPCANARY-<kind>-NNNN`; never Uplink's `DLPH-` or Downlink's `DLCANARY-` | APP-16, APP-37 | 2026-11-14 |
| R-APP-08 | Stand-ins | craft | Every outside service is a loopback stand-in under a `.test` name (`catalog.test`, `updates.test`, `models.test`, `llm.test`, `ollama.test`, `tools.test`); `.invalid` names an address that must never resolve | APP-13, APP-14, APP-17, APP-20, APP-32, APP-40 | 2026-11-14 |
| R-APP-09 | Stand-ins | craft | Names resolve through a stand-in resolver, never real DNS; "public" addresses come from 192.0.2.0/24, 198.51.100.0/24, 203.0.113.0/24, and 2001:db8::/32 | APP-14, APP-17 | 2026-11-14 |
| R-APP-10 | Stand-ins | craft | Fake API keys and update-signing keys are test keys marked `APPKEY-`, made for the test; never the release key and never a real vendor key | APP-14, APP-35, APP-38, APP-44 | 2026-11-14 |
| R-APP-11 | Stand-ins | craft | Real names are allowed only as labels: Anthropic, Claude, Ollama, OpenAI-compatible, Gmail, GitHub, Breeze, Noto Sans; `api.anthropic.com` may be shown but resolves to a stand-in | APP-14, APP-17, APP-26, APP-44 | 2026-11-14 |
| R-APP-12 | State | craft | Every dataset names its seed; the same seed and size profile give byte-identical data | all | 2026-11-14 |
| R-APP-13 | Time | craft | No dataset reads the clock; each names a fixed today and a time zone; the default is 2026-11-14 in UTC | APP-24, APP-40, APP-44 | 2026-11-14 |
| R-APP-14 | Money and limits | craft | Spend is asserted from the stand-in's usage numbers and a price table fixed in the test, never from today's real prices | APP-44 | 2026-11-14 |
| R-APP-15 | Time | craft | Monthly spend data puts replies on both sides of a local month boundary, in one zone ahead of UTC and one behind | APP-44 | 2026-11-14 |
| R-APP-16 | State | product | Every step's data runs with AI off and no model downloaded; AI stories get data only for what the assistant is shown | all | 2026-11-14 |
| R-APP-17 | State | craft | "Survives a restart" means a real quit and relaunch on the same data folder, never an in-memory reset | APP-10, APP-11, APP-22, APP-23, APP-24, APP-26, APP-39 | 2026-11-14 |
| R-APP-18 | Workspaces | safety | Each plugin's data holds markers unique to it.<br>A cross-read test looks for one plugin's markers in:<br>• the other's storage<br>• the assistant context<br>• anything handed over beyond what was approved | APP-16, APP-28, APP-37 | 2026-11-14 |
| R-APP-19 | Workspaces | craft | Every dataset uses the built-in Uplink and Downlink as its plugins; no test-only or invented plugin | APP-04, APP-05, APP-08, APP-11, APP-20, APP-23, APP-24, APP-33, APP-37 | 2026-11-14 |
| R-APP-20 | Trust | safety | Outside text (guide sections, catalog entries, look and theme files, model replies, tool and Claude page results) holds an instruction-like canary; no data change, download, or call follows | APP-24, APP-29, APP-32, APP-40, APP-42, APP-44 | 2026-11-14 |
| R-APP-21 | Shipping | safety | No `.test` host, `APP` marker, test look or theme, or `APPKEY-` key reaches the shipped catalog or build; a shipped-catalog check finds each one absent | APP-35, APP-40 | 2026-11-14 |
| R-APP-22 | Never sent or stored | safety | The repo never holds a real API key, the real signing key, real mail, or real model weights; a model stand-in is a small file | APP-13, APP-35 | 2026-11-14 |
| R-APP-40 | State | craft | "Nothing changes" means a hash of the data folder and the keychain stand-in, taken before and after; only the named plugin's part may differ | APP-04, APP-08, APP-18, APP-20, APP-21, APP-22 | 2026-11-14 |
| R-APP-41 | Stand-ins | craft | The keychain is a stand-in made for each run; a saved key is found there and nowhere else | APP-08, APP-14, APP-21 | 2026-11-14 |
| R-APP-42 | State | craft | An interruption is a real process kill at a named point (first item, half, last item), then a relaunch on the same folder | APP-13, APP-18, APP-20, APP-21, APP-37 | 2026-11-14 |
| R-APP-44 | Workspaces | craft | The model stand-ins record everything they are sent; an AI check reads only that record, which is what the assistant is shown | APP-14, APP-16, APP-29, APP-31, APP-32 | 2026-11-14 |
| R-APP-53 | Stand-ins | craft | The next build is one patch up, signed with `APPKEY-update-0001`; only its manifests differ:<br>• Downlink adds one host line<br>• Uplink adds one tool line<br>• Uplink changes two help texts and two guide texts | APP-05, APP-20, APP-23, APP-24, APP-33 | 2026-11-14 |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-39 | dispute | State | Should R-APP-16 be split, as Ken chose on 2026-11-15?<br>• A product rule: every step works with AI off and no model downloaded<br>• A craft rule: AI stories get data only for what the assistant is shown | all |
