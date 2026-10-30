# Fixtures

Small hand-written files for edge cases, one folder per plugin id. Each folder has a `README.md` with one line per file: what is wrong or unusual about it, and the story IDs it covers. The cases come from that plugin's `docs/plugins/<plugin-id>/test-data.md`.

Every person in a fixture uses a reserved domain (`example.com`, `.test`, `.invalid`). No real data goes here. The process is in [docs/workflow/test-data-process.md](../../../docs/workflow/test-data-process.md).

`pnpm try --files` lists them with their full paths. How to use them by hand is in [testing-by-hand.md](../../../docs/workflow/testing-by-hand.md).
