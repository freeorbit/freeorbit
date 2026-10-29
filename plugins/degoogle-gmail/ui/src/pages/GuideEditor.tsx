import { useState } from "react";

import {
  commands,
  unwrap,
  type GuideSection,
  type OwnGuide,
  type ServiceGuide as Loaded,
} from "@dealphabet/plugin-client";
import { Button } from "@dealphabet/ui-kit";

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

function isWebAddress(address: string): boolean {
  const match = /^https?:\/\/([^/?#]*)/i.exec(address);
  return !!match && match[1] !== "" && !/\s/.test(address);
}

/** The same rule as the backend: a bare address gets `https://`, any other scheme is refused. */
export function webAddress(typed: string): string | null {
  const value = typed.trim();
  if (isWebAddress(value)) return value;
  if (/^[a-z][a-z0-9+-]*:/i.test(value)) return null;
  const address = `https://${value}`;
  return isWebAddress(address) ? address : null;
}

function blankLink(link: DraftLink): boolean {
  return link.label.trim() === "" && link.address.trim() === "";
}

function badAddress(link: DraftLink): boolean {
  return !blankLink(link) && webAddress(link.address) === null;
}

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

function emptySection(): DraftSection {
  return { key: key(), heading: "", form: "paragraph", text: "", steps: [], links: [], open: true };
}

function startSections(loaded: Loaded): DraftSection[] {
  const from = loaded.own?.kind === "sections" ? loaded.own.sections : loaded.shipped;
  if (from.length === 0) return [emptySection()];
  return from.map((section, index) => draft(section, index === 0));
}

function toGuide(mode: EditMode, sections: DraftSection[], note: string): OwnGuide {
  if (mode === "note") return { kind: "note", note };
  return {
    kind: "sections",
    sections: sections.map((section) => ({
      heading: section.heading,
      body: section.form === "steps" ? { form: "steps", steps: section.steps } : { form: "paragraph", text: section.text },
      links: section.links
        .filter((link) => !blankLink(link))
        .map((link) => ({ label: link.label, address: webAddress(link.address) ?? link.address })),
    })),
  };
}

function counted(n: number, one: string, many: string): string {
  return `${n} ${n === 1 ? one : many}`;
}

function holds(section: DraftSection): string {
  const bits: string[] = [];
  if (section.form === "steps") bits.push(counted(section.steps.length, "step", "steps"));
  const links = section.links.filter((link) => !blankLink(link)).length;
  if (links > 0) bits.push(counted(links, "link", "links"));
  return bits.join(" · ");
}

function rows(text: string): number {
  return Math.max(1, text.split("\n").length);
}

/** Edit guide, Write a guide, Edit, and Use sections (GM-31, `gm-accounts-edit-guide`). */
export function GuideEditor({
  loaded,
  start,
  onSaved,
  onCancel,
}: {
  loaded: Loaded;
  start: EditMode;
  onSaved: (guide: Loaded) => void;
  onCancel: () => void;
}) {
  const [mode, setMode] = useState<EditMode>(start);
  const [sections, setSections] = useState<DraftSection[]>(() => startSections(loaded));
  const [note, setNote] = useState(loaded.own?.kind === "note" ? loaded.own.note : "");
  const [tried, setTried] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const ours = loaded.shipped.length > 0;
  const fromOurs = ours && loaded.own?.kind !== "sections";
  const lead =
    mode === "note"
      ? "One note in place of sections, kept as you write it."
      : fromOurs
        ? "Starts from our guide. Change, add, move, or remove sections."
        : "Change, add, move, or remove sections.";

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

  async function save() {
    if (mode === "sections" && sections.some((section) => section.links.some(badAddress))) {
      setTried(true);
      setSections((before) =>
        before.map((section) => (section.links.some(badAddress) ? { ...section, open: true } : section)),
      );
      return;
    }
    setBusy(true);
    setError(null);
    try {
      onSaved(await unwrap(commands.gmailSaveGuide(loaded.organization, toGuide(mode, sections, note))));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  }

  return (
    <div className={styles.editor}>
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
          <span>
            <button
              type="button"
              className={styles.add}
              onClick={() => setSections((before) => [...before, emptySection()])}
            >
              + Add a section
            </button>
          </span>
        </>
      )}

      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}

      <div className={styles.footer}>
        <span className={styles.footnote}>
          {ours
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
  const summary = holds(section);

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
          {section.open ? "▾" : "▸"}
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
