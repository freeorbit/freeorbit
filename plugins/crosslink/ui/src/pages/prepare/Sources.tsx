import { useState } from "react";

import { commands, CROSSLINK_SOURCE_NAME_MAX, type CrosslinkProduct, type CrosslinkSource, unwrap, type useAction } from "@freeorbit/plugin-client";
import { Button, Checkbox, ConfirmDialog, Icon, Pill, Row, Rows, RowsHead, rowsEnd, SectionLabel, Status, TextField } from "@freeorbit/ui-kit";

import { StepHelp } from "../../parts/StepHelp.tsx";
import { today } from "../../text/today.ts";
import { kindLabel, PHONE_NOTE, sourcesLine } from "../../text/lines.ts";
import type { PrepareView } from "./Prepare.tsx";
import styles from "./StepPane.module.css";

type Action = ReturnType<typeof useAction>;

const GROUPS: { kind: CrosslinkProduct["kind"]; label: string }[] = [
  { kind: "browser", label: "Browsers on this computer" },
  { kind: "phone", label: "Phones" },
  { kind: "authenticator", label: "Authenticator apps" },
];

/** One source's row: its kind, its name to edit, and Remove (PW-02.2, PW-02.5). */
function SourceRow({ source, action, onRemove }: { source: CrosslinkSource; action: Action; onRemove: () => void }) {
  const [name, setName] = useState(source.name);
  const save = () => {
    const typed = name.trim();
    if (!typed || typed === source.name) return setName(source.name);
    void action.run(() => unwrap(commands.crosslinkRenameSource(source.id, typed)));
  };
  return (
    <Row
      compact
      trail={
        <Button variant="text" size="small" disabled={action.busy} onClick={onRemove}>
          Remove
        </Button>
      }
    >
      <span className={styles.sourceLine}>
        <Pill>{kindLabel(source.kind)}</Pill>
        <TextField
          className={styles.name}
          aria-label="Name of this source"
          value={name}
          maxLength={CROSSLINK_SOURCE_NAME_MAX}
          onChange={(e) => setName(e.target.value)}
          onBlur={save}
          onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
        />
      </span>
      {source.kind === "phone" && <p className={styles.rowNote}>{PHONE_NOTE}</p>}
    </Row>
  );
}

/** Remove one or more sources, saying what goes and what stays (PW-02.5). */
function RemoveDialog({ sources, busy, onKeep, onRemove }: { sources: CrosslinkSource[]; busy: boolean; onKeep: () => void; onRemove: () => void }) {
  const one = sources.length === 1;
  return (
    <ConfirmDialog
      title={one ? `Remove ${sources[0]?.name ?? "this source"}?` : `Remove ${sources.length} sources?`}
      confirmLabel="Remove"
      cancelLabel="Keep it"
      busy={busy}
      onConfirm={onRemove}
      onCancel={onKeep}
    >
      <p className={styles.muted}>
        {one ? "Its steps are" : `${sources.map((s) => s.name).join(", ")}: their steps are`} deleted from this computer. Nothing changes in
        the browser or app itself.
      </p>
    </ConfirmDialog>
  );
}

/**
 * Where your sign-ins are (pw-prepare-sources): tick each place that holds
 * passwords or codes, name each, add another profile, or remove one (PW-02).
 */
export function Sources({ view, action }: { view: PrepareView; action: Action }) {
  const { offer, sources } = view;
  const [removing, setRemoving] = useState<CrosslinkSource[] | null>(null);
  const of = (product: string) => sources.filter((s) => s.product === product);
  const add = (product: string) => void action.run(() => unwrap(commands.crosslinkAddSource(product, null, today())));
  // One call and one transaction for every profile of a product (PERF-111).
  const remove = (list: CrosslinkSource[]) =>
    void action.run(() => unwrap(commands.crosslinkRemoveSources(list.map((s) => s.id)))).then(() => setRemoving(null));
  const tickedBrowsers = offer.products.filter((p) => p.kind === "browser" && of(p.id).length > 0);

  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Where your sign-ins are</h2>
        {sources.length > 0 && <Status state="done">{sourcesLine(sources.length)}</Status>}
      </div>
      <StepHelp stepId="prepare.sources" title="About this step">
        Tick every place that holds your passwords or two-factor codes. Crosslink will not look in your browsers to find them: reading a browser's saved passwords is what password stealers do, so it only reads a file you export and pick.
      </StepHelp>
      {GROUPS.map((group) => (
        <div key={group.kind}>
          <SectionLabel flush className={styles.label}>
            {group.label}
          </SectionLabel>
          <div className={styles.ticks}>
            {offer.products
              .filter((p) => p.kind === group.kind)
              .map((product) => {
                const held = of(product.id);
                return (
                  <Checkbox
                    key={product.id}
                    checked={held.length > 0}
                    disabled={action.busy}
                    onChange={(e) => (e.target.checked ? add(product.id) : setRemoving(held))}
                  >
                    {product.name}
                  </Checkbox>
                );
              })}
          </div>
        </div>
      ))}
      {sources.length > 0 && (
        <Rows className={styles.sources}>
          <RowsHead>
            <SectionLabel flush>Your sources</SectionLabel>
            <span className={rowsEnd}>Each profile exports on its own</span>
          </RowsHead>
          {sources.map((source) => (
            <SourceRow key={source.id} source={source} action={action} onRemove={() => setRemoving([source])} />
          ))}
        </Rows>
      )}
      {tickedBrowsers.length > 0 && (
        <div className={styles.row}>
          {tickedBrowsers.map((product) => (
            <Button key={product.id} variant="text" size="small" disabled={action.busy} onClick={() => add(product.id)}>
              <Icon name="add" />
              Add another {product.name} profile
            </Button>
          ))}
        </div>
      )}
      {removing && <RemoveDialog sources={removing} busy={action.busy} onKeep={() => setRemoving(null)} onRemove={() => remove(removing)} />}
    </div>
  );
}
