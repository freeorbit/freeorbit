# Security review coverage

Why the security pass has gone quiet, whether the `SEC-` rules and the review process are enough, and what would close the gaps. Written 2026-11-06, after chunk 33's light review found no new security finding.

## What the ledger shows

`SEC-` findings by the day they were found, from `review-findings.md` and the closed file:

| Day | Found |
| --- | --- |
| 2026-10-30 | 3 |
| 2026-10-31 | 14 |
| 2026-11-02 | 17 |
| 2026-11-03 | 8 |
| 2026-11-04 | 4 |
| 2026-11-05 | 2 |
| 2026-11-06 | 3 |

- Of 51, 4 were High and 15 Medium, all before 2026-11-04. Every one since is Low.
- The review has not stopped finding things: chunk 26's deep run found SEC-049 to SEC-051. Chunk 33 is a small diff in code that only calls existing checks.
- **Every run in the ledger's history is a diff run.** The 13 recorded runs, from 07595ee on 2026-11-03 to 67978e5 on 2026-11-06, are all `diff`. Since 07595ee, about 59,000 lines in 585 code files have only been seen a chunk at a time.
- **The fuzzers have not run since.** They run only in full mode (see the threat model's Known gaps), so no full run means no fuzzing.
- Two findings of one kind came late and from separate chunks: a command that skips its plugin check (SEC-036 on 2026-11-03, SEC-048 on 2026-11-05). A kind that repeats is one a script can check every time.

So the quiet is partly real, since the boundaries are walked and the early fixes hold. It is also partly how the review is scoped: diff runs cannot see a path that crosses old and new code, and nothing tests the reviewer itself.

## What outside evidence says about the reviewer

- Benchmarks of LLM vulnerability detection report high misses at a low false-positive rate. One JavaScript benchmark of 1,437 projects reports more than three quarters missed, including with Claude-based review ([summary](https://www.themoonlight.io/en/review/large-language-models-cannot-reliably-detect-vulnerabilities-in-javascript-the-first-systematic-benchmark-and-evaluation)). Another study reports low recall on 222 real vulnerabilities ([arXiv 2601.19239](https://arxiv.org/pdf/2601.19239)).
- Studies also find LLMs beat static analysis on recall, with reasoning models best ([arXiv 2401.16310](https://arxiv.org/abs/2401.16310v5)). The two kinds of tool miss different things.
- So "no findings" from one model on one diff is weak evidence. The cheap way to know how much we miss is to measure it on flaws we planted.

## The rules against outside standards

Mapped against [OWASP ASVS 5.0](https://quality.arc42.org/standards/owasp-asvs) (17 chapters, May 2025), the [OWASP Top 10 for LLM Applications 2025](https://genai.owasp.org/2024/11/17/owasp-reveals-updated-2025-top-10-risks-for-llms-announces-new-llm-project-sponsorship-program-and-inaugural-sponsors/), and [Tauri's isolation and capability guidance](https://v2.tauri.app/concept/inter-process-communication/isolation). Chapters for web sessions, OAuth, tokens, and WebRTC do not apply to a local app with no accounts of its own.

| Area | Outside item | Our rule | Gap |
| --- | --- | --- | --- |
| Encoding, validation | ASVS V1, V2 | SEC-INJECT, SEC-PARSE | Covered. |
| Webview front end | ASVS V3 | SEC-CMD (CSP) | No rule that untrusted text renders as text only, or that the webview cannot navigate or open a window. The code holds today (React text, `Reply`, opener scoped to http, https, mailto). |
| Files | ASVS V5 | SEC-PATH, SEC-STORE | SEC-PATH covers archive entries. A race between a check and a use on the data folder, temp files, or links is under no rule. |
| Cryptography | ASVS V11 | none | No rule. Backups use `age`, a vetted library. A rule would say: vetted libraries only, no crypto of our own, passphrase work factors fixed in code, never from a backup. |
| Communications | ASVS V12 | SEC-NET | Covered. |
| Configuration | ASVS V13 | SEC-CMD, SEC-SUPPLY | Covered. `unsafe` is not used anywhere, but nothing forbids it. |
| Data protection | ASVS V14, LLM02 | SEC-SECRET, SEC-CLAIM | SEC-CLAIM checks that the words are true. No rule asks that a model or a cloud service gets the least data a task needs. The decision of 2026-11-01 says it, but no rule does. The reword sends the user's name and address with the letter. That is needed, and it is not checked. |
| Secure coding | ASVS V15 | none | Failing closed: a check that errors must refuse, not allow. ERR-017 was close to this. |
| Logging, errors | ASVS V16 | SEC-SECRET | Covered for leaks. |
| Prompt injection, output | LLM01, LLM05 | SEC-PROMPT, SEC-INJECT | Covered. |
| Excessive agency | LLM06 | SEC-MODEL | Covered. |
| System prompt leakage | LLM07 | none | Low risk: the instructions are shown to the user anyway. A rule would say that a prompt never holds a secret or a key. |
| Unbounded consumption | LLM10 | SEC-PARSE, in part | Reply size and time are capped in code, not by a rule. |
| Isolation pattern | Tauri | none | Tauri recommends it. It guards against a compromised front end calling the core. Our core checks each command, which covers most of the same ground. Worth a look, not a rule. |

## Options

Ranked by what they find per cost.

1. **Measure the reviewer with planted flaws.** On a throwaway branch, plant about six flaws, one per boundary: a command with no plugin check, a path join from input, a log of an address, model text into a CSV cell, a redirect followed to another host, and a check that allows on error. Run the light and the deep security pass, and count what they catch. It costs two review runs, and it says how far to trust "no findings". Repeat it after any change to the agent prompt.
2. **One full deep security review now, with the fuzzers.** It is the first full pass over the 59,000 lines that have only been seen as diffs. It costs one long Opus run and 2 minutes of fuzzing.
3. **Fuzz on every chunk end, not only in full runs.** Two minutes, no model, and it closes a Known gap.
4. **A command-check script.** It lists every Tauri command and fails when one does not reach the plugin check, or the assistant check for an AI command. It catches the SEC-036 and SEC-048 kind on every `pnpm check`, with no new dependency.
5. **Six new or widened rules:**
   - **SEC-CRYPTO:** vetted libraries only, and no crypto of our own.
   - **SEC-MIN:** a model or a cloud service gets the least data the task needs.
   - **SEC-WEBVIEW:** untrusted text renders as text, and the webview cannot navigate or open a window.
   - **SEC-RACE:** no gap between a check and a use on files and links.
   - **SEC-FAIL:** a failed check refuses.
   - **SEC-PROMPT, widened:** no secret in a prompt.

   Each new rule adds a line for the reviewer to walk, and nothing else.
6. **Forbid `unsafe`.** Add `unsafe_code = "forbid"` to the workspace lints. One line, and today nothing breaks.
7. **Security pass on Opus in light runs too.** Light runs use Sonnet for the blind passes. The planted-flaw test in option 1 would show whether that matters before paying for it.
8. **Static analysis beside the model**, such as Semgrep or the `eslint-plugin-no-unsanitized` rules. They find a different set from an LLM, but each is a new tool to install. Weigh it after option 1 shows what the model misses.
