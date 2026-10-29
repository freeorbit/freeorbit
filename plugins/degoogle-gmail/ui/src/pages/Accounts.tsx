import { useEffect, useRef, useState } from "react";

import {
  commands,
  unwrap,
  type CategoryOption,
  type FoundService,
  type ListOrder,
  type ScanStatus,
} from "@dealphabet/plugin-client";
import { Button, ListDetail, Pill, SectionLabel, SelectableRow } from "@dealphabet/ui-kit";

import { counted, percent } from "../format.ts";
import { StepHelp } from "../StepHelp.tsx";
import styles from "./Accounts.module.css";

const PLUGIN = "degoogle-gmail";

type Tab = "checklist" | "scan" | "contacts";

const TABS: Tab[] = ["checklist", "scan", "contacts"];

const SCAN_HELP =
  "Reads who wrote, who you wrote to, and the subject. Mail you deleted cannot be found. You can add a service by name. It does not send mail or change Gmail.";

const CHECKLIST_HELP =
  "Change the email on each service yourself, then mark what you did. Groups and the order are a suggestion: move or reorder anything.";

const PRIORITY = new Set(["finance", "government", "health"]);

function openPrepare() {
  window.location.hash = `/plugins/${PLUGIN}/prepare`;
}

function years(row: FoundService): string {
  const start = row.earliest?.slice(0, 4);
  const end = row.latest?.slice(0, 4);
  if (!start && !end) return "";
  if (!start || !end || start === end) return start || end || "";
  return `${start}–${end}`;
}

function subtitle(row: FoundService): string {
  const bits = [counted(row.count, "message", "messages")];
  const span = years(row);
  if (span) bits.push(span);
  if (row.kinds.length > 0) bits.push(row.kinds.join(", "));
  return bits.join(" · ");
}

const WROTE = "you wrote to them";

function joinAnd(words: string[]): string {
  if (words.length <= 1) return words.join("");
  return `${words.slice(0, -1).join(", ")} and ${words[words.length - 1]}`;
}

function capitalize(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** The checklist row's one line: the kinds in words. Counts and years belong to the open service. */
function kindsLine(row: FoundService): string {
  const words = row.kinds.filter((kind) => kind !== WROTE);
  const sentences: string[] = [];
  if (words.length > 0) sentences.push(`${capitalize(joinAnd(words))} mail.`);
  if (row.kinds.includes(WROTE)) sentences.push("You wrote to them.");
  if (sentences.length === 0) return counted(row.count, "message", "messages");
  return sentences.join(" ");
}

function defaultTab(status: ScanStatus): Tab {
  return status.phase === "done" && status.services.length > 0 ? "checklist" : "scan";
}

export function Accounts() {
  const [tab, setTabState] = useState<Tab | null>(null);
  const [status, setStatus] = useState<ScanStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let gone = false;
    void (async () => {
      try {
        const [place, first] = await Promise.all([
          unwrap(commands.journeyPlace()),
          unwrap(commands.gmailScanStatus()),
        ]);
        if (gone) return;
        const saved = place?.pluginId === PLUGIN && place.part === "accounts" ? place.item : "";
        setTabState(TABS.find((id) => id === saved) ?? defaultTab(first));
      } catch {
        if (!gone) setTabState("scan");
      }
    })();
    return () => {
      gone = true;
    };
  }, []);

  function setTab(next: Tab) {
    setTabState(next);
    void unwrap(commands.setJourneyPlace(PLUGIN, "accounts", next)).catch(() => {
      // The tab still changes. Resume then opens the tab saved before.
    });
  }

  useEffect(() => {
    let gone = false;
    let timer = 0;
    async function tick() {
      try {
        const next = await unwrap(commands.gmailScanStatus());
        if (gone) return;
        setStatus(next);
        setError(null);
      } catch (err) {
        if (!gone) setError(err instanceof Error ? err.message : String(err));
      }
      if (!gone) timer = window.setTimeout(() => void tick(), 1000);
    }
    void tick();
    return () => {
      gone = true;
      window.clearTimeout(timer);
    };
  }, []);

  const phase = status?.phase ?? "need-archive";
  const services = status?.services ?? [];

  const started = phase !== "need-archive" && phase !== "idle";

  return (
    <div className={styles.page}>
      <div className={styles.crumb}>
        <a href={`#/plugins/${PLUGIN}`}>De-Google Gmail</a>
        <span> / </span>
        <span>Accounts</span>
      </div>
      <div className={styles.titleRow}>
        <h1 className={styles.title}>Accounts</h1>
        <Pill>{started ? "In progress" : "Not started"}</Pill>
      </div>
      <div className={styles.tabs} role="tablist">
        <button type="button" role="tab" aria-selected={tab === "checklist"} onClick={() => setTab("checklist")}>
          Checklist
        </button>
        <button type="button" role="tab" aria-selected={tab === "scan"} onClick={() => setTab("scan")}>
          {phase === "running" && status ? `Scan ${percent(status.done, status.total)}` : "Scan"}
        </button>
        <button type="button" role="tab" aria-selected={tab === "contacts"} onClick={() => setTab("contacts")}>
          Tell your contacts
        </button>
      </div>

      {tab === "scan" && (
        <>
          <StepHelp stepId="accounts.scan" title="About the scan">
            {SCAN_HELP}
          </StepHelp>
          {phase === "need-archive" && (
            <div className={styles.panel}>
              <p>The scan reads a Takeout archive you have already brought in.</p>
              <Button variant="primary" onClick={openPrepare}>
                Bring in a Takeout
              </Button>
            </div>
          )}
          {phase === "idle" && (
            <div className={styles.panel}>
              <p>This reads headers only. It does not send mail or change Gmail.</p>
              <Button variant="primary" onClick={() => void start()} disabled={busy}>
                Start the scan
              </Button>
            </div>
          )}
          {(phase === "running" || phase === "paused" || phase === "failed") && status && (
            <div className={styles.panel}>
              <div className={styles.progressHead}>
                <div>
                  <div className={styles.progressTitle}>
                    {phase === "paused" ? "Scan paused" : phase === "failed" ? "Scan stopped" : "Scanning your Takeout"}
                  </div>
                  <div className={styles.progressMeta}>
                    {status.total > 0
                      ? `${status.done.toLocaleString("en-US")} of ${status.total.toLocaleString("en-US")}`
                      : "Starting"}
                    {phase === "running" ? ` · ${percent(status.done, status.total)}` : ""}
                  </div>
                </div>
                {phase === "running" && (
                  <Button onClick={() => void pause()} disabled={busy}>
                    Pause
                  </Button>
                )}
                {phase === "paused" && (
                  <Button variant="primary" onClick={() => void resume()} disabled={busy}>
                    Resume
                  </Button>
                )}
                {phase === "failed" && (
                  <Button variant="primary" onClick={() => void start()} disabled={busy}>
                    Try again
                  </Button>
                )}
              </div>
              {phase === "failed" && status.message && (
                <p role="alert" className={styles.error}>
                  {status.message}
                </p>
              )}
            </div>
          )}
          {services.length > 0 && (
            <section>
              <h2 className={styles.listTitle}>{phase === "done" ? "Found" : "Found so far"}</h2>
              <ServiceList rows={services} />
              {phase === "done" && (
                <div className={styles.footer}>
                  <p>The checklist fills in as the scan goes.</p>
                  <Button onClick={() => setTab("checklist")}>Open checklist</Button>
                </div>
              )}
            </section>
          )}
          {phase === "done" && services.length === 0 && (
            <p>No services showed up in the headers. Mail you deleted cannot be found. You can add a service by name.</p>
          )}
        </>
      )}

      {tab === "checklist" && (
        <section className={styles.checklist}>
          <StepHelp stepId="accounts.checklist" title="About the checklist">
            {CHECKLIST_HELP}
          </StepHelp>
          {services.length === 0 ? (
            <p>The checklist fills in as the scan goes.</p>
          ) : (
            <Checklist
              rows={services}
              order={status?.order ?? "suggested"}
              categories={status?.categories ?? []}
              busy={busy}
              onCategory={(organization, categoryId) => void setCategory(organization, categoryId)}
              onMove={(organization, direction) => void moveService(organization, direction)}
              onMoveGroup={(categoryId, direction) => void moveGroup(categoryId, direction)}
              onReset={() => void resetOrder()}
            />
          )}
        </section>
      )}

      {tab === "contacts" && (
        <p className={styles.note}>Telling your contacts comes next. Nothing is sent until you confirm.</p>
      )}

      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}
    </div>
  );

  async function start() {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailStartScan()));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function pause() {
    setBusy(true);
    try {
      await unwrap(commands.pauseJobs(PLUGIN));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function resume() {
    setBusy(true);
    try {
      await unwrap(commands.resumeJobs(PLUGIN));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function setCategory(organization: string, categoryId: string) {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailSetServiceCategory(organization, categoryId)));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function moveService(organization: string, direction: "earlier" | "later") {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailMoveService(organization, direction)));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function moveGroup(categoryId: string, direction: "earlier" | "later") {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailMoveCategory(categoryId, direction)));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function resetOrder() {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailResetServiceOrder()));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }
}

function Checklist({
  rows,
  order,
  categories,
  busy,
  onCategory,
  onMove,
  onMoveGroup,
  onReset,
}: {
  rows: FoundService[];
  order: ListOrder;
  categories: CategoryOption[];
  busy: boolean;
  onCategory: (organization: string, categoryId: string) => void;
  onMove: (organization: string, direction: "earlier" | "later") => void;
  onMoveGroup: (categoryId: string, direction: "earlier" | "later") => void;
  onReset: () => void;
}) {
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [reordering, setReordering] = useState(false);
  const ordered = [...rows].sort(
    (a, b) => a.groupPosition - b.groupPosition || a.position - b.position || a.name.localeCompare(b.name),
  );
  const groups: { id: string; label: string; rows: FoundService[] }[] = [];
  for (const row of ordered) {
    const last = groups[groups.length - 1];
    if (!last || last.id !== row.categoryId) {
      groups.push({ id: row.categoryId, label: row.category, rows: [row] });
    } else {
      last.rows.push(row);
    }
  }
  const lead = order === "suggested" ? groups.find((group) => PRIORITY.has(group.id)) : undefined;
  const selected = ordered.find((row) => row.organization === selectedId) ?? ordered[0];
  useEffect(() => {
    if (selected && selected.organization !== selectedId) setSelectedId(selected.organization);
  }, [selected, selectedId]);
  const orderLabel = order === "suggested" ? "Suggested order" : "Your order";

  return (
    <ListDetail
      list={
        <div className={styles.listPanel}>
          {reordering ? (
            <>
              <div className={styles.listBar}>
                <span className={styles.orderStrong}>{orderLabel}</span>
                <span className={styles.barActions}>
                  {order === "yours" && (
                    <button type="button" className={styles.link} onClick={onReset} disabled={busy}>
                      Use the suggested order
                    </button>
                  )}
                  <button type="button" className={styles.done} onClick={() => setReordering(false)}>
                    Done
                  </button>
                </span>
              </div>
              <p className={styles.reorderNote}>Move a service, or a whole group.</p>
            </>
          ) : (
            <div className={styles.listBar}>
              <span className={styles.orderLabel}>{orderLabel}</span>
              <button type="button" className={styles.quiet} onClick={() => setReordering(true)}>
                Reorder
              </button>
            </div>
          )}
          {groups.map((group, groupIndex) => {
            const label = lead?.id === group.id ? `${group.label} · Suggested first` : group.label;
            return (
              <div key={group.id} className={styles.group}>
                {reordering ? (
                  <div className={styles.groupHead}>
                    <SectionLabel>{label}</SectionLabel>
                    <Arrows
                      what={`the ${group.label} group`}
                      busy={busy}
                      canEarlier={groupIndex > 0}
                      canLater={groupIndex < groups.length - 1}
                      onMove={(direction) => onMoveGroup(group.id, direction)}
                    />
                  </div>
                ) : (
                  <SectionLabel>{label}</SectionLabel>
                )}
                <div role="listbox" aria-label={group.label} className={styles.rows}>
                  {group.rows.map((row, rowIndex) => {
                    const isSelected = row.organization === selected?.organization;
                    const item = (
                      <SelectableRow
                        key={row.organization}
                        flat
                        title={row.name}
                        detail={kindsLine(row)}
                        selected={isSelected}
                        onSelect={() => setSelectedId(row.organization)}
                      />
                    );
                    if (!reordering) return item;
                    return (
                      <div
                        key={row.organization}
                        className={isSelected ? `${styles.reorderRow} ${styles.reorderSelected}` : styles.reorderRow}
                      >
                        {item}
                        <Arrows
                          what={row.name}
                          busy={busy}
                          canEarlier={rowIndex > 0}
                          canLater={rowIndex < group.rows.length - 1}
                          onMove={(direction) => onMove(row.organization, direction)}
                        />
                      </div>
                    );
                  })}
                </div>
              </div>
            );
          })}
        </div>
      }
      detail={
        selected && (
          <div>
            <div className={styles.detailHead}>
              <h2 className={styles.detailTitle}>{selected.name}</h2>
              <Pill>{selected.category}</Pill>
              <CategoryMenu
                key={selected.organization}
                current={selected.categoryId}
                categories={categories}
                busy={busy}
                onPick={(categoryId) => onCategory(selected.organization, categoryId)}
              />
            </div>
          </div>
        )
      }
    />
  );
}

function Arrows({
  what,
  busy,
  canEarlier,
  canLater,
  onMove,
}: {
  what: string;
  busy: boolean;
  canEarlier: boolean;
  canLater: boolean;
  onMove: (direction: "earlier" | "later") => void;
}) {
  return (
    <span className={styles.arrows}>
      <button
        type="button"
        className={styles.arrow}
        aria-label={`Move ${what} earlier`}
        disabled={busy || !canEarlier}
        onClick={() => onMove("earlier")}
      >
        ↑
      </button>
      <button
        type="button"
        className={styles.arrow}
        aria-label={`Move ${what} later`}
        disabled={busy || !canLater}
        onClick={() => onMove("later")}
      >
        ↓
      </button>
    </span>
  );
}

function CategoryMenu({
  current,
  categories,
  busy,
  onPick,
}: {
  current: string;
  categories: CategoryOption[];
  busy: boolean;
  onPick: (categoryId: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    function away(event: MouseEvent) {
      if (box.current && !box.current.contains(event.target as Node)) setOpen(false);
    }
    function key(event: KeyboardEvent) {
      if (event.key === "Escape") setOpen(false);
    }
    document.addEventListener("mousedown", away);
    document.addEventListener("keydown", key);
    return () => {
      document.removeEventListener("mousedown", away);
      document.removeEventListener("keydown", key);
    };
  }, [open]);

  return (
    <div className={styles.menuBox} ref={box}>
      <button
        type="button"
        className={styles.link}
        aria-haspopup="menu"
        aria-expanded={open}
        disabled={busy}
        onClick={() => setOpen((value) => !value)}
      >
        Change category ▾
      </button>
      {open && (
        <div role="menu" className={styles.menu}>
          {categories.map((category) => (
            <button
              key={category.id}
              type="button"
              role="menuitemradio"
              aria-checked={category.id === current}
              className={category.id === current ? `${styles.menuItem} ${styles.menuCurrent}` : styles.menuItem}
              onClick={() => {
                setOpen(false);
                if (category.id !== current) onPick(category.id);
              }}
            >
              <span>{category.label}</span>
              {category.id === current && <span className={styles.tick}>✓</span>}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

function ServiceList({ rows }: { rows: FoundService[] }) {
  return (
    <ul className={styles.list}>
      {rows.map((row) => (
        <li key={row.organization}>
          <div>
            <div className={styles.name}>{row.name}</div>
            <div className={styles.sub}>{subtitle(row)}</div>
          </div>
          <Pill tone="neutral">{row.category}</Pill>
        </li>
      ))}
    </ul>
  );
}
