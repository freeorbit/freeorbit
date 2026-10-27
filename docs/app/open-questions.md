# App open questions

Unresolved. Do not treat these as decisions. Answer them in Step 3 (architecture and tech stack) unless a product answer is needed sooner, in which case it goes to [decisions.md](../decisions.md) first.

## Step 2, design

Defaults from [design/direction.md](../design/direction.md) that are not confirmed yet.

- Which muted accent color the frames use.
- Which one or two products, if any, are used to check a drawn frame.

## Step 3, architecture and stack

- What is the tech stack for the shell, for plugin UI, and for plugin backend logic?
- How does a plugin get loaded, sandboxed, and updated? How does it declare permissions?
- Where does plugin data live on disk, and how does a backup round-trip work?
- How does the app update itself on Linux and on Windows?

## AI, when the user opts in

- Which recommended local model, and who publishes it?
- Does the app embed a model runner, or does it download one? Using a runner the user already installed (for example Ollama) and bringing your own model are both on the table.
- What is the minimum the assistant is allowed to see from a plugin (the current screen only, the checklist, message contents)?
- Which cloud providers, if any, are worth a first-party opt-in? How are API keys stored?

## Community plugins

- What does "mature enough to open source" mean in practice, and which license?
- How would a community plugin be reviewed, signed, and revoked?
- Can a community plugin ship its own assistant tools, and how are those tools constrained when AI is on?

## Privacy

- Is any telemetry ever offered, even opt-in, or is the answer no?
- What exactly is in a backup, and is the backup encrypted with a passphrase the app does not keep?
