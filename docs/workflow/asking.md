# Asking Ken

When an agent asks Ken before choosing, when it does not, and how it asks. The short rule is in [AGENTS.md](../../AGENTS.md).

## When to ask

On this machine, decide what you can from the repo, the rules, and the chat. When you cannot, ask Ken before you commit to the choice. This applies in every chat, including planning and implementation.

Look first. Ask before writing the plan or the code that depends on the answer when any of these is unresolved:

- Divergent plans: more than one valid plan, and picking one changes the work.
- Missing information: a fact you need is not in the repo, the rules, or the chat, and guessing it would send the work the wrong way.
- Design: UI, API shape, data model, or interaction, when the repo does not already decide it.
- Architecture: where code lives, new boundaries, or a structure different from the one already in the project.
- Approach: a different algorithm, library, or strategy, beyond a small reversible default.
- Scope: the request is broad, and what is in or out changes the work.
- Irreversible or expensive: deletes, migrations, breaking a public API, or a large rewrite.
- New project libraries or services: adding one to the project is a choice. Ask before adding it.
- Product, UX, or public naming, when the repo does not already decide it.
- Security, privacy, auth, or what data is kept and for how long.
- Conflict: the request fights an existing pattern, a rule, or an earlier decision in this chat.

## When not to ask

- If a sensible default exists and changing it later is cheap, take it, say what you assumed, and keep going.
- The exception: a missing dependency that would make the job easier. Ask, even though the job can proceed without it, as [tools.md](tools.md#missing-packages) says.
- Do not ask what the repo, the rules, or this chat already answers. Do not re-ask a question Ken already answered.

## How to ask

- Ask at the fork, before the dependent work. Ask in batches of about 5–6 questions, or the question tool's limit if that is fewer; if more remain, ask the next batch after Ken answers.
- Recommend one option and say why.
- Use the structured question tool when it is available. Otherwise ask in the message.
- **Show what a visual question is about.** A question about a frame, a screen, or an image comes with its picture.
  - Send the picture to Ken just before the question, so it stays in view while the question is open.
  - A comparison is one labelled picture, such as the frame on the left and the app on the right. Several questions share one labelled sheet.
  - Each question says where to look. Option previews hold text only, so a layout choice can add a rough text sketch.
- Stop only the work that depends on the answer. Unrelated work can continue.
- Ken's answer in a later message is the decision. An unstated assumption is not.
