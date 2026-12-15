# Threat model

What Freeorbit protects, who could attack it, and where. A security review starts here. The rules that follow from it are the `SEC-` rules in [code-standards.md](../workflow/code-standards.md).

## What we protect

| Asset | Where it is | The worst outcome |
| --- | --- | --- |
| Mail, contacts, and calendars | The Takeout the user picks, the plugin's folder, and IMAP | Read by anyone but the user, or lost |
| Credentials | The OS keychain | An app password or a cloud key reaches someone else |
| The list of services someone uses | The plugin's SQLite file and exports | It shows who they bank with, or where they get care |
| Passwords in a browser export | The CSV or ZIP the user picks, and Crosslink's memory while it reads it | One reaches a log, a file, a backup, or the assistant, or the plain export is left behind |
| Which sites someone has accounts on, and as whom | Crosslink's SQLite file | It shows where they bank or get care, and their usernames |
| Conversations with the assistant | Memory only | They reach a service the user did not choose |
| Claude spend | The user's Claude account | A run, a retry, or a page makes it spend more than the cap the user chose |
| Guides users follow | Found guides in the plugin's SQLite file, and the shipped catalog | A wrong or planted step or link sends the user to the wrong site to change a sign-in |
| Backups | A file the user keeps | Readable without the passphrase, or a route into the app when restored |
| The release signing key | Outside the repo | A signed update runs anyone's code on every install |
| The site deploy key | The `SITE_DEPLOY_KEY` secret, which writes to the site repo only | An old or missing `app/latest.json` withholds updates, or a changed page or `CNAME` sends visitors to someone else's installer |

## Who could attack it

| Who | What they control | What they want |
| --- | --- | --- |
| A stranger who sends mail | Headers and text in the user's mailbox | Crash or stall the app, steer the assistant, or trick the user with a link |
| Someone who gets a file opened | A crafted Takeout or backup | Run code, write outside the data folder, or redirect a credential |
| A server the app talks to | IMAP, SMTP, Ollama, a cloud service, or a tool server, and the pages a tool returns | Fill memory, inject commands, or read what is sent |
| Someone on the network | Plain traffic, or a false certificate | Read or change what is sent |
| Another account on the computer | Files its permissions can read | Read the data folder |
| A dependency or a download | Code that runs in a build or in the app | Run as the user |
| A model | Its reply | Nothing on its own, but its words can carry any of the above |
| A web page Claude reads | The text Claude's web fetch returns, at Anthropic | Plant a step or a lookalike link in a guide, or make Claude search or fetch more |

Later, a community plugin joins this table. It would hold code running beside the user's data, so APP-28 has to answer it before that story is built.

## Where trust changes

Each row is a boundary. What crosses it is untrusted until the named check passes.

| Boundary | What crosses | What must hold | Rules |
| --- | --- | --- | --- |
| Archive to parser | Takeout, mbox, vCard, iCal, filters, tar and zip records | Limits on size, count, and depth.<br>• Bad input does not panic, and no path leaves its folder<br>• A stranger's mail cannot key a known service's row (SEC-112)<br>• Nor give that row its link unmarked | SEC-PARSE, SEC-PATH |
| Backup to data folder | Every file and setting in a backup | A restored file is data. A setting from a backup decides nothing about where a secret goes, or what runs. | SEC-TRUST, SEC-PATH |
| Export to Crosslink's reader | A browser's password export: CSV, or Safari's ZIP | Limits on size, rows, and cell length; a bad file is refused whole.<br>• No password, note, or code passes the command<br>• Not to SQLite, a log, an error, or the assistant<br>• The buffer is wiped when the read ends (D-PW-018)<br>• Only host and username are kept | SEC-PARSE, SEC-SECRET, SEC-MIN |
| Plugin to a user's file, deleting | The export the user picked, deleted on their word | Only that path, only if its id, size, and modified time match the pick; nothing else is touched (D-PW-022) | SEC-PATH, SEC-FAIL |
| Server to app | Replies from mail servers, model servers, and tools | The same limits as a file. A reply cannot move a request to another host. | SEC-PARSE, SEC-NET |
| App to server | Mail, questions, service names, and keys | Only to a host the user chose or the manifest lists, over TLS, or on this computer, and only what the task needs. | SEC-NET, SEC-CLAIM, SEC-MIN |
| App text to a protocol | IMAP and SMTP commands, CSV, Markdown, process arguments, SQL | Text from outside cannot change the structure it is put into. | SEC-INJECT |
| Outside text to a model | Sender names, mail text, tool pages, a pasted reply, a letter | Sent as marked data, with a limit. Only what the task needs, and no secret. | SEC-PROMPT, SEC-MIN |
| Model to app | A reply | Treated as untrusted text. It starts nothing, shows as text, and is saved only by the user. | SEC-PROMPT, SEC-INJECT, SEC-WEBVIEW |
| Web page to Claude, in a web task | What a page tells Claude while it searches and fetches at Anthropic (D-APP-041) | Only a plugin's fixed request uses web tools, never chat.<br>• Search and fetch counts are capped<br>• A fetch reaches only the plugin's domains (D-GM-072)<br>• No tool but search and fetch, and a reply schema<br>• The plugin checks every link and source<br>• A found guide is Not checked until the user checks it<br>• A shipped guide needs review and a pull request | SEC-MODEL, SEC-PROMPT, SEC-MIN |
| App to Claude, spending | Each web task, and its cost | The cap holds against each task's worst case (SEC-098).<br>• The plugin starts no task past the cap<br>• Each running task holds its share of the cap<br>• Core holds each round's reply to that share<br>• It counts each page left at 4,000 tokens<br>• It stops before a round that could pass it<br>• Search results and re-reads in a round, a few cents, are not counted ahead<br>• Nothing that costs money is retried Spend is counted from Claude's own usage numbers. | SEC-FAIL, SEC-CLAIM |
| Webview to core | Tauri commands | Each command checks the plugin and its manifest, and a check that fails refuses. The CSP and capabilities allow only what is used, and the webview cannot navigate away. | SEC-CMD, SEC-FAIL, SEC-WEBVIEW |
| App to disk | Data folder, temp files, exports, logs | Readable only by the user. Credentials are never there, and personal data is not in logs. Delete really deletes. | SEC-STORE, SEC-SECRET |
| Internet to program | App updates, the runner, models | Only signed or pinned bytes run. | SEC-SUPPLY |
| Site build to freeorbit.org | The built pages, pushed with the site deploy key beside the update feed | The key is only in a job that runs no dependency code, and a build cannot replace `app/` or `CNAME` (CH-50). | SEC-SUPPLY |
| Screen to user | What the app says about where data goes | The words match what the code does. | SEC-CLAIM |

## Out of scope

- Malware already running as the user. It can read what the user can.
- Someone using the user's unlocked computer.
- A weakness in the OS keychain, the OS, or the webview itself.
- What Google or a new provider does with mail once it is theirs.
- The agent test driver (`wf app`) on a computer shared with other accounts. It opens an unauthenticated WebKit inspector on localhost and keeps a debug app's synthetic data in fixed `/tmp` folders, so it assumes a single-user development machine (STD-012, 2026-11-09).

## Known gaps

Each is open until a review or a chunk closes it.

- The Claude web task's cost is counted from Claude's usage numbers and the app's price table, so a price change waits for an app update. The cap holds by our count, and the Claude console is the true bill (D-GM-068).
- Suggest categories (GM-42) is a web task with no search and no fetch. What it risks is what it sends, each row's name and domains in batches of 50 (D-GM-193, D-GM-198), and a reply naming no category, which leaves its service as it was (GM-42.5).
- A page on a service's own domain can still mislead Claude, such as a compromised help page or user forum on that domain. The user's check is the last line (GM-38).

- Files already in a data folder keep the permissions they had. New files are private, and the folder itself is closed to other accounts on Unix.
- A partial mail file stays after a failed save, because the next try resumes it.
- Crosslink wipes its own buffer after a read, but not copies the OS, the CSV parser, or the ZIP reader made, and memory can reach swap or a crash dump while the read runs (D-PW-018).
- A deleted export may remain on an SSD, in a sync folder, or in a backup. The step says so; the plugin cannot reach those copies.
- Plugins are compiled in, and nothing keeps one from another beyond the context core gives it. This is enough until community plugins exist.
- The mbox and archive readers are fuzzed on full reviews only. The contact and calendar parsers inside an archive get whatever a fuzzed archive reaches.
- SEC-025, accepted risk: the runner is checked once, at unpack. A data folder from an attacker could bring its own, but such a folder already controls everything else the app reads.
- SEC-111, accepted risk: `npx wf` takes the kit's local bin. Where the kit is not installed, npx could fetch an unrelated npm package named `wf` (Ken, 2026-11-23).
- SEC-007: backup and data-folder commands take raw paths from the webview. Deferred.
- Accepted risk, 2026-11-04: the Windows SDK and CRT are trusted as xwin checks them, each package against the hash in Microsoft's manifest, at pinned versions. A hash of the unpacked tree was tried in chunk 19h and dropped: it took several runs to make stable, and it guarded only the Actions cache, which only the build workflow writes.
