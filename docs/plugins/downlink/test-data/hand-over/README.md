# Downlink test data: hand-over from Uplink

Flows: Hand-over from Uplink
Covers: DR-05, and DR-17's skip-list lines. GM-33 and APP-37 are covered only as the stand-in that delivers the payload.

DR-05 is high risk (outside input). Its input classes are in [formats.md](../formats.md#input-classes). The fixtures here are only for a restart, the order of deliveries, and what a remove leaves behind. No dataset seeds an Uplink store (R-30). The app stand-in delivers a payload as if Uplink had approved it.

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | The hand-over's rules |
| [data.md](data.md) | D22, the Uplink payloads |
| [states.md](states.md) | The hand-over's own journey states |
| [payload.md](payload.md) | What arrives, and what never may: checks and the restart |
| [matching.md](matching.md) | Matching by domain and by name: checks |
| [repeat.md](repeat.md) | A later hand-over, and removed companies: checks and edge cases |
| [gaps.md](gaps.md) | Open questions |
