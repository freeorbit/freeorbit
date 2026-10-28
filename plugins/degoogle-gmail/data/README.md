# degoogle-gmail data

Lists that ship with the plugin: the per-service catalog (GM-16) and the provider list (GM-03). They are added with those stories. See [the plugin architecture](../../../docs/plugins/degoogle-gmail/architecture.md).

`providers.toml` is the provider list. Each entry states privacy, price, own domain, encryption, and storage as short lines, and a new provider is another entry with the same fields. Update `snapshot` when the facts are rechecked. The free tiers and custom domains were rechecked against each provider's own pages on 2026-10-28.
