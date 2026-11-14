# App test data: shared

The sources, personas, and size profiles every flow area uses; the rules are in [core.md](../core.md).

## Sources

| Source | Gives |
| --- | --- |
| `docs/app/overview.md`, `user-stories.md`, `user-flows.md` | Every rule and check |
| `docs/app/personas.md` | The everyday and power user |
| The public specs named in [formats.md](../formats.md) | Each format's shape |

## Personas

| Id | Who | Details |
| --- | --- | --- |
| `u-every` | Everyday user, the default | Noor Halvorsen, `noor.halvorsen@example.com`; default data folder; AI off |
| `u-power` | Power user | Teodor Brask, `teodor.brask@example.net`; folder on a second disk stand-in; Ollama at `ollama.test`; two tool servers |
| `u-maint` | Maintainer, release stories only | Ines Vale, `ines.vale@example.org`; signing key `APPKEY-sign-0001` |

## Size profiles

The default seed is `1114`. Today is 2026-11-14 in UTC (R-APP-13). Each profile is also a journey state.

| State | Counts | Use |
| --- | --- | --- |
| `app-empty` | No data folder, nothing installed, AI off | First launch, and restore |
| `app-small` | Promise passed; Uplink and Downlink installed and on.<br>• Uplink paused in Assess: 24 services `APPMARK-uplink-0001` to `-0024`, item 0007 open<br>• Downlink paused in Ask: 12 companies `APPMARK-downlink-0001` to `-0012`; Downlink used last | Most states |
| `app-medium` | `app-small` with 300 services and 60 companies, 3 models (local stand-in, Ollama, OpenAI-compatible), 2 tool servers, a hand-over of 40 | Hand-over, model lists, backup |
| `app-large` | 5,000 services, 500 companies, a data folder of about 200 MB, a hand-over of 400, a model stand-in of 48 MiB | Move, backup, resume timing |
