# App test data: plugins

Flows: Install a plugin; Turn off, uninstall, or delete data
Covers: APP-03, APP-04, APP-06, APP-07, APP-08, APP-09. APP-28, community plugins, waits, since no chunk holds it yet.

APP-04, APP-07, and APP-08 are high risk. They rely on the `install-lines` classes in [formats.md](../formats.md#input-classes).

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | The area's rules |
| [data.md](data.md) | D2, the built-ins and the small profile |
| [states.md](states.md) | Its journey states |
| [install.md](install.md) | Browse, permissions, install, start: checks and edge cases |
| [remove.md](remove.md) | Turn off, uninstall, delete data: checks and edge cases |
| [gaps.md](gaps.md) | Open questions |
