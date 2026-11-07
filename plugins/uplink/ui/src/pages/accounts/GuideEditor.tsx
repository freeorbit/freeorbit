import { useState } from "react";

import {
  commands,
  unwrap,
  useAction,
  type GuideSection,
  type GuideSource,
  type GuideTab,
  type OwnGuide,
  type ServiceGuide as Loaded,
} from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, guideHolds, Icon } from "@freeorbit/ui-kit";

import { webAddress } from "./webAddress.ts";
import styles from "./GuideEditor.module.css";

export type EditMode = "sections" | "note";

interface DraftLink {
  key: number;
  label: string;
  address: string;
}

interface DraftSection {
  key: number;
  heading: string;
  form: "paragraph" | "steps";
  text: string;
  steps: string[];
  links: DraftLink[];
  open: boolean;
}

let nextKey = 0;
const key = () => ++nextKey;

/** True when neither field of a link button was filled in. */
function blankLink(link: DraftLink): boolean {
  return link.label.trim() === "" && link.address.trim() === "";
}

/** True when a link button has an address that is not a web address. */
function badAddress(link: DraftLink): boolean {
  return !blankLink(link) && webAddress(link.address) === null;
}

/** A guide section as the editor holds it. */
function draft(section: GuideSection, open: boolean): DraftSection {
  return {
    key: key(),
    heading: section.heading,
    form: section.body.form,
    text: section.body.form === "paragraph" ? section.body.text : "",
    steps: section.body.form === "steps" ? [...section.body.steps] : [],
    links: section.links.map((link) => ({ key: key(), ...link })),
    open,
  };
}

/** A new blank section, open. */
function emptySection(): DraftSection {
  return { key: key(), heading: "", form: "paragraph", text: "", steps: [], links: [], open: true };
}

/** What the editor opens on: theirs, then ours, then one blank section. */
function startSections(tab: GuideTab): DraftSection[] {
  const from = tab.own?.kind === "sections" ? tab.own.sections : tab.shipped;
  if (from.length === 0) return [emptySection()];
  return from.map((section, index) => draft(section, index === 0));
}

/** The editor's state as the guide to save. */
function toGuide(mode: EditMode, sections: DraftSection[], sources: GuideSource[], note: string): OwnGuide {
  if (mode === "note") return { kind: "note", note };
  return {
    kind: "sections",
    sources,
    sections: sections.map((section) => ({
      heading: section.heading,
      body: section.form === "steps" ? { form: "steps", steps: section.steps } : { form: "paragraph", text: section.text },
      links: section.links
        .filter((link) => !blankLink(link))
        .map((link) => ({ label: link.label, address: webAddress(link.address) ?? link.address })),
    })),
  };
}

/** How many lines a text box needs. */
function rows(text: string): number {
  return Math.max(1, text.split("\n").length);
}

/** The draft's sections and the edits on them: change, move, and switch form (MOD-094). */
function useDraftSections(tab: GuideTab) {
  const [sections, setSections] = useState<DraftSection[]>(() => startSections(tab));

  function change(index: number, update: (section: DraftSection) => DraftSection) {
    setSections((before) => before.map((section, n) => (n === index ? update(section) : section)));
  }

  function move(index: number, by: -1 | 1) {
    setSections((before) => {
      const after = [...before];
      const [moved] = after.splice(index, 1);
      if (moved) after.splice(index + by, 0, moved);
      return after;
    });
  }

  function setForm(index: number, form: DraftSection["form"]) {
    change(index, (section) => {
      if (section.form === form) return section;
      if (form === "steps" && section.steps.length === 0) {
        const steps = section.text
          .split("\n")
          .map((line) => line.trim())
          .filter(Boolean);
        return { ...section, form, steps: steps.length > 0 ? steps : [""] };
      }
      if (form === "paragraph" && section.text.trim() === "") {
        return { ...section, form, text: section.steps.filter((step) => step.trim()).join("\n") };
      }
      return { ...section, form };
    });
  }

  return { sections, setSections, change, move, setForm };
}

/** An added task's name, and removing it after a confirm (GM-31). */
function TaskNameRow({
  label,
  name,
  busy,
  onName,
  onRemove,
}: {
  label: string;
  name: string;
  busy: boolean;
  onName: (name: string) => void;
  onRemove: () => void;
}) {
  const [removing, setRemoving] = useState(false);
  return (
    <>
      <div className={styles.taskName}>
        <label className={styles.lead} htmlFor="task-name">
          Task name
        </label>
        <input id="task-name" className={styles.field} value={name} onChange={(event) => onName(event.target.value)} />
        <button type="button" className={styles.add} disabled={busy} onClick={() => setRemoving(true)}>
          Remove this task
        </button>
      </div>
      {removing && (
        <ConfirmDialog
          title={`Remove ${label}?`}
          confirmLabel="Remove"
          onConfirm={() => {
            setRemoving(false);
            onRemove();
          }}
          onCancel={() => setRemoving(false)}
        >
          The task and the guide you wrote for it are removed. Our tabs stay as they are.
        </ConfirmDialog>
      )}
    </>
  );
}

/** The first version's sources, each with a remove (GM-29, GM-31). */
function SourceChips({ sources, onRemove }: { sources: GuideSource[]; onRemove: (source: GuideSource) => void }) {
  if (sources.length === 0) return null;
  return (
    <span className={styles.sources}>
      <span>Sources for the first version</span>
      {sources.map((source) => (
        <span key={source.address} className={styles.source} title={source.address}>
          {source.label}
          <button
            type="button"
            className={styles.removeSource}
            aria-label={`Remove ${source.label}`}
            onClick={() => onRemove(source)}
          >
            ×
          </button>
        </span>
      ))}
    </span>
  );
}

/** Edit guide, Write a guide, Edit, and Use sections (GM-31, `gm-accounts-edit-guide`). */
export function GuideEditor({
  organization,
  tab,
  start,
  onSaved,
  onCancel,
}: {
  organization: string;
  /** The tab whose guide this edits. Only this tab changes (GM-31). */
  tab: GuideTab;
  start: EditMode;
  onSaved: (guide: Loaded) => void;
  onCancel: () => void;
}) {
  const [mode, setMode] = useState<EditMode>(start);
  const { sections, setSections, change, move, setForm } = useDraftSections(tab);
  const [sources, setSources] = useState<GuideSource[]>(tab.own?.kind === "sections" ? (tab.own.sources ?? []) : []);
  const [note, setNote] = useState(tab.own?.kind === "note" ? tab.own.note : "");
  const [name, setName] = useState(tab.label);
  const [tried, setTried] = useState(false);
  const { busy, error, run } = useAction();

  const ours = tab.ours === "covered";
  const fromOurs = ours && tab.own?.kind !== "sections";
  const lead =
    mode === "note"
      ? "One note in place of sections, kept as you write it."
      : fromOurs
        ? "Starts from our guide. Change, add, move, or remove sections."
        : "Change, add, move, or remove sections.";

  async function save() {
    if (mode === "sections" && sections.some((section) => section.links.some(badAddress))) {
      setTried(true);
      setSections((before) =>
        before.map((section) => (section.links.some(badAddress) ? { ...section, open: true } : section)),
      );
      return;
    }
    // The guide first, so a refused link leaves the name as it was. A refused
    // name then shows its message, with the guide already kept (ERR-019).
    await run(async () => {
      let saved = await unwrap(commands.uplinkSaveGuide(organization, tab.id, toGuide(mode, sections, sources, note)));
      if (tab.added && name.trim() !== tab.label) saved = await unwrap(commands.uplinkRenameTask(organization, tab.id, name));
      onSaved(saved);
    });
  }

  async function remove() {
    await run(async () => onSaved(await unwrap(commands.uplinkRemoveTask(organization, tab.id))));
  }

  return (
    <div className={styles.editor}>
      {tab.added && <TaskNameRow label={tab.label} name={name} busy={busy} onName={setName} onRemove={() => void remove()} />}
      <div className={styles.mode}>
        <span className={styles.switch} role="group" aria-label="Kind of guide">
          {(["sections", "note"] as const).map((value) => (
            <button
              key={value}
              type="button"
              className={mode === value ? `${styles.option} ${styles.on}` : styles.option}
              aria-pressed={mode === value}
              onClick={() => setMode(value)}
            >
              {value === "sections" ? "Sections" : "One note"}
            </button>
          ))}
        </span>
        <span className={styles.lead}>{lead}</span>
      </div>

      {mode === "note" ? (
        <textarea
          className={`${styles.field} ${styles.note}`}
          aria-label="Your note"
          placeholder="Paste or write what you found"
          value={note}
          rows={10}
          autoFocus
          onChange={(event) => setNote(event.target.value)}
        />
      ) : (
        <>
          {sections.length > 0 && (
            <div className={styles.box}>
              {sections.map((section, index) => (
                <SectionEditor
                  key={section.key}
                  section={section}
                  first={index === 0}
                  last={index === sections.length - 1}
                  tried={tried}
                  onChange={(update) => change(index, update)}
                  onForm={(form) => setForm(index, form)}
                  onMove={(by) => move(index, by)}
                  onRemove={() => setSections((before) => before.filter((_, n) => n !== index))}
                />
              ))}
            </div>
          )}
          <span className={styles.addRow}>
            <button
              type="button"
              className={styles.add}
              onClick={() => setSections((before) => [...before, emptySection()])}
            >
              + Add a section
            </button>
            <SourceChips sources={sources} onRemove={(source) => setSources((before) => before.filter((kept) => kept !== source))} />
          </span>
        </>
      )}

      <ErrorLine text={error} className={styles.error} />

      <div className={styles.footer}>
        <span className={styles.footnote}>
          {tab.added
            ? "Your task stays on this computer. Our four tasks stay as they are."
            : ours
              ? "Yours stays on this computer. Use our guide brings ours back."
              : "Yours stays on this computer. Clear removes it."}
        </span>
        <Button onClick={onCancel} disabled={busy}>
          Cancel
        </Button>
        <Button variant="primary" onClick={() => void save()} disabled={busy}>
          Save
        </Button>
      </div>
    </div>
  );
}

/** One section's fields in the editor. */
function SectionEditor({
  section,
  first,
  last,
  tried,
  onChange,
  onForm,
  onMove,
  onRemove,
}: {
  section: DraftSection;
  first: boolean;
  last: boolean;
  tried: boolean;
  onChange: (update: (section: DraftSection) => DraftSection) => void;
  onForm: (form: DraftSection["form"]) => void;
  onMove: (by: -1 | 1) => void;
  onRemove: () => void;
}) {
  const name = section.heading.trim() || "this section";
  const links = section.links.filter((link) => !blankLink(link)).length;
  const summary = guideHolds(section.form === "steps" ? section.steps.length : null, links);

  function setStep(n: number, value: string) {
    onChange((s) => ({ ...s, steps: s.steps.map((step, i) => (i === n ? value : step)) }));
  }

  function setLink(n: number, update: Partial<DraftLink>) {
    onChange((s) => ({ ...s, links: s.links.map((link, i) => (i === n ? { ...link, ...update } : link)) }));
  }

  return (
    <section className={styles.section}>
      <div className={section.open ? `${styles.head} ${styles.headOpen}` : styles.head}>
        <button
          type="button"
          className={styles.chevron}
          aria-expanded={section.open}
          aria-label={section.open ? `Close ${name}` : `Open ${name}`}
          onClick={() => onChange((s) => ({ ...s, open: !s.open }))}
        >
          <Icon name={section.open ? "expanded" : "next"} />
        </button>
        {section.open ? (
          <>
            <input
              className={`${styles.field} ${styles.heading}`}
              aria-label="Heading"
              placeholder="Heading"
              value={section.heading}
              autoFocus={section.heading === "" && section.text === "" && section.links.length === 0}
              onChange={(event) => onChange((s) => ({ ...s, heading: event.target.value }))}
            />
            <span className={styles.switch} role="group" aria-label="How the text shows">
              {(["paragraph", "steps"] as const).map((form) => (
                <button
                  key={form}
                  type="button"
                  className={section.form === form ? `${styles.option} ${styles.on}` : styles.option}
                  aria-pressed={section.form === form}
                  onClick={() => onForm(form)}
                >
                  {form === "paragraph" ? "Paragraph" : "Steps"}
                </button>
              ))}
            </span>
            <span className={styles.grow} />
          </>
        ) : (
          <>
            <button
              type="button"
              className={styles.title}
              onClick={() => onChange((s) => ({ ...s, open: true }))}
            >
              {section.heading.trim() || "No heading"}
            </button>
            {summary && <span className={styles.holds}>{summary}</span>}
          </>
        )}
        <button type="button" className={styles.arrow} aria-label={`Move ${name} up`} disabled={first} onClick={() => onMove(-1)}>
          ↑
        </button>
        <button type="button" className={styles.arrow} aria-label={`Move ${name} down`} disabled={last} onClick={() => onMove(1)}>
          ↓
        </button>
        <button type="button" className={styles.quiet} onClick={onRemove}>
          Remove
        </button>
      </div>

      {section.open && (
        <div className={styles.body}>
          {section.form === "paragraph" ? (
            <textarea
              className={styles.field}
              aria-label="Text"
              placeholder="What to do here"
              value={section.text}
              rows={rows(section.text)}
              onChange={(event) => onChange((s) => ({ ...s, text: event.target.value }))}
            />
          ) : (
            <>
              <ol className={styles.steps}>
                {section.steps.map((step, n) => (
                  <li key={n} className={styles.step}>
                    <span className={styles.badge} aria-hidden="true">
                      {n + 1}
                    </span>
                    <input
                      className={styles.field}
                      aria-label={`Step ${n + 1}`}
                      value={step}
                      onChange={(event) => setStep(n, event.target.value)}
                    />
                    <button
                      type="button"
                      className={styles.cross}
                      aria-label={`Remove step ${n + 1}`}
                      onClick={() => onChange((s) => ({ ...s, steps: s.steps.filter((_, i) => i !== n) }))}
                    >
                      ×
                    </button>
                  </li>
                ))}
              </ol>
              <span>
                <button
                  type="button"
                  className={styles.add}
                  onClick={() => onChange((s) => ({ ...s, steps: [...s.steps, ""] }))}
                >
                  + Add a step
                </button>
              </span>
            </>
          )}

          {section.links.map((link, n) => {
            const typed = link.address.trim() !== "";
            const wrong = badAddress(link) && (typed || tried);
            return (
              <div key={link.key} className={styles.linkRow}>
                <input
                  className={`${styles.field} ${styles.label}`}
                  aria-label="Button label"
                  placeholder="Button label"
                  value={link.label}
                  onChange={(event) => setLink(n, { label: event.target.value })}
                />
                <span className={styles.address}>
                  <input
                    className={wrong ? `${styles.field} ${styles.wrong}` : styles.field}
                    aria-label="Web address"
                    aria-invalid={wrong}
                    placeholder="https://"
                    value={link.address}
                    onChange={(event) => setLink(n, { address: event.target.value })}
                  />
                  {wrong && <span className={styles.fieldError}>Use a web address</span>}
                </span>
                <button
                  type="button"
                  className={styles.cross}
                  aria-label={`Remove the button ${link.label.trim() || n + 1}`}
                  onClick={() => onChange((s) => ({ ...s, links: s.links.filter((_, i) => i !== n) }))}
                >
                  ×
                </button>
              </div>
            );
          })}
          <span>
            <button
              type="button"
              className={styles.add}
              onClick={() => onChange((s) => ({ ...s, links: [...s.links, { key: key(), label: "", address: "" }] }))}
            >
              + Add a link button
            </button>
          </span>
        </div>
      )}
    </section>
  );
}
