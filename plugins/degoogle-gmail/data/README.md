# degoogle-gmail data

Lists that ship with the plugin: the per-service catalog (GM-16) and the provider list (GM-03). They are added with those stories. See [the plugin architecture](../../../docs/plugins/degoogle-gmail/architecture.md).

`providers.toml` is the provider list. Each entry states privacy, price, own domain, encryption, and storage as short lines, and a new provider is another entry with the same fields. Update `snapshot` when the facts are rechecked. The free tiers and custom domains were rechecked against each provider's own pages on 2026-10-28.

Each service in the catalog is its own TOML file in `services/`. A build script finds them, so a new guide is one new file. The file names the service, the domains and addresses it matches, one category, and ordered guide sections. A section has a heading and text, and may have link buttons. A file with no sections has no guide yet. A guide lists its sources and the date they were checked, under `[[source]]` and `checked`. The checklist uses the name and the category. A planned maintainer tool, `tools/catalog`, would draft and refresh these files. It is not built yet. The app does not. See [its plan](../../../docs/plugins/degoogle-gmail/catalog-tool.md).
