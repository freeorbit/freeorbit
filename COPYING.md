# Copying Freeorbit

Freeorbit is free software under a split licence (D-APP-099). Each folder's licence is below, and each licence's full text is in [LICENSES/](LICENSES). [REUSE.toml](REUSE.toml) says the same thing in a form tools can read.

| What | Folders | Licence |
| --- | --- | --- |
| The core, the shell, and our plugins | everything not listed below, including `crates/core`, `apps/`, `plugins/`, `tools/`, and `fuzz/` | [GPL-3.0-or-later](LICENSES/GPL-3.0-or-later.txt), with the [plugin exception](#the-plugin-exception) |
| The plugin SDK | `crates/plugin-api`, `packages/plugin-client`, `packages/ui-kit` | [MIT](LICENSES/MIT.txt) OR [Apache-2.0](LICENSES/Apache-2.0.txt), at your choice |
| Docs and media | `docs/`, the Markdown files at the root of the repo, and the shots and clips in `media/` | [CC-BY-SA-4.0](LICENSES/CC-BY-SA-4.0.txt) |
| Data: providers, services and their guides, companies, countries, laws | `plugins/*/data/` | [CC0-1.0](LICENSES/CC0-1.0.txt) |

The root [LICENSE](LICENSE) holds the GPL-3.0 text, since most of the code is under it.

Copyright is held by the Freeorbit contributors. Each one keeps the copyright in their own work, and licenses it under the licence of the folder it lands in, as [CONTRIBUTING.md](CONTRIBUTING.md) says.

## The plugin exception

The plugin SDK is permissive so that anyone can write a plugin under any licence. A GPLv3 section 7 additional permission, the Freeorbit Plugin Exception, lets such a plugin be combined with the GPL code and the combined work be conveyed, without the plugin becoming GPL itself (D-APP-113).

Its text is in [LICENSES/LicenseRef-Freeorbit-Plugin-Exception.txt](LICENSES/LicenseRef-Freeorbit-Plugin-Exception.txt). It covers all the GPL code above, our own plugins included, and reaches only a plugin that uses Freeorbit through the plugin SDK alone, whether it is compiled in or installed later.

## Others' work that ships with Freeorbit

| Work | Licence | Text |
| --- | --- | --- |
| Noto Sans, the app's font, from `@fontsource/noto-sans` | OFL-1.1 | [LICENSES/OFL-1.1.txt](LICENSES/OFL-1.1.txt), with its copyright notice |
| Lucide, the app's icons, from `lucide-react` | ISC, with some icons under MIT from Feather | [LICENSES/ISC.txt](LICENSES/ISC.txt), with both notices |
| Rust crates and npm packages | each one's own licence, all permissive or MPL-2.0 | `deny.toml` lists the licences a Rust dependency may carry |

## The name

The licences cover the code, docs, and data, not the Freeorbit name or logo. [TRADEMARK.md](TRADEMARK.md) says how the name may be used.
