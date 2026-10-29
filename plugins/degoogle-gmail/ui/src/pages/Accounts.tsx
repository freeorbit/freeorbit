import { save } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState } from "react";

import {
  commands,
  unwrap,
  type CategoryOption,
  type FoundService,
  type GmailServiceAdded,
  type ListOrder,
  type ScanStatus,
} from "@dealphabet/plugin-client";
import { Button, ConfirmDialog, ListDetail, Pill, SectionLabel, SelectableRow } from "@dealphabet/ui-kit";

import { counted, percent } from "../format.ts";
import { StepHelp } from "../StepHelp.tsx";
import { GuideEditor, type EditMode } from "./GuideEditor.tsx";
import { GuideActions, GuideView, useServiceGuide, WhyLine } from "./ServiceGuide.tsx";
import { TellContacts, tellStatus } from "./TellContacts.tsx";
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
  const [tellSummary, setTellSummary] = useState("");
  const [status, setStatus] = useState<ScanStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [advanced, setAdvanced] = useState(false);

  useEffect(() => {
    let gone = false;
    void unwrap(commands.appState())
      .then((state) => {
        if (!gone) setAdvanced(state.advancedMode);
      })
      .catch(() => {
        // Without the app state, Export stays hidden.
      });
    return () => {
      gone = true;
    };
  }, []);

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
          Checklist{checklistLabel(services)}
        </button>
        <button type="button" role="tab" aria-selected={tab === "scan"} onClick={() => setTab("scan")}>
          {phase === "running" && status ? `Scan ${percent(status.done, status.total)}` : "Scan"}
        </button>
        <button type="button" role="tab" aria-selected={tab === "contacts"} onClick={() => setTab("contacts")}>
          Tell your contacts{tellSummary ? <span className={styles.tabStatus}> {tellSummary}</span> : null}
        </button>
        {advanced && services.length > 0 && (
          <button type="button" className={styles.export} onClick={() => void exportChecklist()} disabled={busy}>
            Export
          </button>
        )}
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
              onStatus={(organization, statusId) => void setServiceStatus(organization, statusId)}
              onMove={(organization, direction) => void moveService(organization, direction)}
              onMoveGroup={(categoryId, direction) => void moveGroup(categoryId, direction)}
              onReset={() => void resetOrder()}
              onAdd={addService}
              onRemove={removeService}
              onGuideChanged={() => void refresh()}
            />
          )}
        </section>
      )}

      {tab === "contacts" && <TellContacts onChange={(tell) => setTellSummary(tellStatus(tell))} />}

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

  async function refresh() {
    try {
      setStatus(await unwrap(commands.gmailScanStatus()));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  async function setServiceStatus(organization: string, statusId: string) {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailSetServiceStatus(organization, statusId)));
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

  async function addService(name: string): Promise<GmailServiceAdded | null> {
    setBusy(true);
    setError(null);
    try {
      const added = await unwrap(commands.gmailAddService(name));
      setStatus(added.scan);
      return added;
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      return null;
    } finally {
      setBusy(false);
    }
  }

  async function removeService(organization: string): Promise<boolean> {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailRemoveService(organization)));
      return true;
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function exportChecklist() {
    setError(null);
    try {
      const path = await save({
        title: "Export the checklist",
        defaultPath: "gmail-checklist.md",
        filters: [
          { name: "Markdown", extensions: ["md"] },
          { name: "CSV", extensions: ["csv"] },
        ],
      });
      if (!path) return;
      setBusy(true);
      const format = path.toLowerCase().endsWith(".csv") ? "csv" : "markdown";
      await unwrap(commands.gmailExportChecklist(format, path));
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

/** Handled services over the whole list. The frame puts this on the Checklist tab. */
function checklistLabel(rows: FoundService[]): string {
  if (rows.length === 0) return "";
  const todo = rows.filter((row) => row.status === "todo").length;
  return ` ${rows.length - todo} of ${rows.length}`;
}

const STATUS_BUTTONS: { id: FoundService["status"]; label: string }[] = [
  { id: "todo", label: "To do" },
  { id: "done", label: "Changed the email" },
  { id: "unsubscribe", label: "Unsubscribed" },
  { id: "delete-account", label: "Delete account instead" },
  { id: "skipped", label: "Skip" },
];

/** Count order on `gm-accounts`: done first, to do last and largest. */
const STATUS_COUNTS: { id: FoundService["status"]; label: string; segment?: string }[] = [
  { id: "done", label: "Done", segment: "done" },
  { id: "unsubscribe", label: "Unsubscribe", segment: "unsubscribe" },
  { id: "delete-account", label: "Delete account", segment: "delete" },
  { id: "skipped", label: "Skipped", segment: "skipped" },
  { id: "todo", label: "To do" },
];

const ROW_STATUS: Record<FoundService["status"], string> = {
  todo: "To do",
  done: "Done",
  unsubscribe: "Unsubscribe",
  "delete-account": "Delete account",
  skipped: "Skipped",
};

function Checklist({
  rows,
  order,
  categories,
  busy,
  onCategory,
  onStatus,
  onMove,
  onMoveGroup,
  onReset,
  onAdd,
  onRemove,
  onGuideChanged,
}: {
  rows: FoundService[];
  order: ListOrder;
  categories: CategoryOption[];
  busy: boolean;
  onCategory: (organization: string, categoryId: string) => void;
  onStatus: (organization: string, statusId: string) => void;
  onMove: (organization: string, direction: "earlier" | "later") => void;
  onMoveGroup: (categoryId: string, direction: "earlier" | "later") => void;
  onReset: () => void;
  onAdd: (name: string) => Promise<GmailServiceAdded | null>;
  onRemove: (organization: string) => Promise<boolean>;
  onGuideChanged: () => void;
}) {
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [reordering, setReordering] = useState(false);
  const [categoryFilter, setCategoryFilter] = useState("all");
  const [statusFilter, setStatusFilter] = useState("todo");
  const [collapsed, setCollapsed] = useState<Set<string>>(() => new Set());
  const [adding, setAdding] = useState(false);
  const [draft, setDraft] = useState("");
  const [listed, setListed] = useState<string | null>(null);
  const [removing, setRemoving] = useState<FoundService | null>(null);
  const ordered = [...rows].sort(
    (a, b) => a.groupPosition - b.groupPosition || a.position - b.position || a.name.localeCompare(b.name),
  );
  const usedCategories = categories.filter((category) => rows.some((row) => row.categoryId === category.id));
  const category = usedCategories.some((option) => option.id === categoryFilter) ? categoryFilter : "all";
  const shown = reordering
    ? ordered
    : ordered.filter(
        (row) =>
          (category === "all" || row.categoryId === category) &&
          (statusFilter === "all" || row.status === statusFilter),
      );
  const groups: { id: string; label: string; rows: FoundService[] }[] = [];
  for (const row of shown) {
    const last = groups[groups.length - 1];
    if (!last || last.id !== row.categoryId) {
      groups.push({ id: row.categoryId, label: row.category, rows: [row] });
    } else {
      last.rows.push(row);
    }
  }
  const lead = order === "suggested" ? groups.find((group) => PRIORITY.has(group.id)) : undefined;
  const selected = shown.find((row) => row.organization === selectedId) ?? shown[0];
  const selectedAt = shown.findIndex((row) => row.organization === selected?.organization);
  const next = shown.length > 1 ? shown[(selectedAt + 1) % shown.length] : undefined;
  useEffect(() => {
    if (selected && selected.organization !== selectedId) setSelectedId(selected.organization);
  }, [selected, selectedId]);
  const panel = useRef<HTMLDivElement>(null);
  const openId = selected?.organization;
  const openCollapsed = selected ? collapsed.has(selected.categoryId) : false;
  useEffect(() => {
    panel.current?.querySelector('[role="option"][aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  }, [openId, openCollapsed]);
  const orderLabel = order === "suggested" ? "Suggested order" : "Your order";

  function open(row: FoundService) {
    setSelectedId(row.organization);
    if (collapsed.has(row.categoryId)) {
      setCollapsed((before) => {
        const after = new Set(before);
        after.delete(row.categoryId);
        return after;
      });
    }
  }

  function toggle(groupId: string) {
    setCollapsed((before) => {
      const after = new Set(before);
      if (after.has(groupId)) after.delete(groupId);
      else after.add(groupId);
      return after;
    });
  }

  async function add() {
    const result = await onAdd(draft);
    if (!result) return;
    const row = result.scan.services.find((item) => item.organization === result.organization);
    setDraft("");
    setAdding(false);
    setListed(result.alreadyListed ? `${row?.name ?? draft.trim()} is already on your list.` : null);
    if (row) {
      if (category !== "all" && row.categoryId !== category) setCategoryFilter("all");
      if (statusFilter !== "all" && row.status !== statusFilter) setStatusFilter("all");
      open(row);
    }
  }

  return (
    <>
      <Progress rows={rows} active={statusFilter} />
      <ListDetail
      list={
        <div className={styles.listPanel} ref={panel}>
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
            <div className={styles.toolbar}>
              <div className={styles.toolbarMain}>
                <div className={styles.filters}>
                  <FilterMenu
                    label="Category"
                    value={category}
                    options={[{ id: "all", label: "All categories" }, ...usedCategories]}
                    onChange={setCategoryFilter}
                  />
                  <FilterMenu
                    label="Status"
                    value={statusFilter}
                    options={[{ id: "all", label: "All statuses" }, ...STATUS_COUNTS]}
                    onChange={setStatusFilter}
                  />
                </div>
                <span className={styles.orderLabel}>{orderLabel}</span>
              </div>
              <button type="button" className={styles.quiet} onClick={() => setReordering(true)}>
                Reorder
              </button>
            </div>
          )}
          {shown.length === 0 && <p className={styles.emptyFilter}>No services match this filter.</p>}
          {groups.map((group, groupIndex) => {
            const label = lead?.id === group.id ? `${group.label} · Suggested first` : group.label;
            const isCollapsed = !reordering && collapsed.has(group.id);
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
                  <button
                    type="button"
                    className={styles.groupToggle}
                    aria-expanded={!isCollapsed}
                    onClick={() => toggle(group.id)}
                  >
                    <span className={styles.chevron} aria-hidden="true">
                      {isCollapsed ? "▸" : "▾"}
                    </span>
                    <span className={styles.groupLabel}>{label}</span>
                    <span className={styles.groupCount}>{group.rows.length}</span>
                  </button>
                )}
                {!isCollapsed && (
                  <div role="listbox" aria-label={group.label} className={styles.rows}>
                    {group.rows.map((row, rowIndex) => {
                      const isSelected = row.organization === selected?.organization;
                      const item = (
                        <SelectableRow
                          key={row.organization}
                          flat
                          title={row.name}
                          detail={row.added ? "You added this" : rowLine(row)}
                          trailing={
                            reordering ? undefined : <span className={styles.rowStatus}>{ROW_STATUS[row.status]}</span>
                          }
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
                )}
              </div>
            );
          })}
          {!reordering && listed && <p className={styles.listed}>{listed}</p>}
          {!reordering &&
            (adding ? (
              <form
                className={styles.addForm}
                onSubmit={(event) => {
                  event.preventDefault();
                  void add();
                }}
              >
                <input
                  className={styles.addInput}
                  aria-label="Name of the service"
                  placeholder="Name of the service"
                  value={draft}
                  autoFocus
                  onChange={(event) => setDraft(event.target.value)}
                  onKeyDown={(event) => {
                    if (event.key === "Escape") setAdding(false);
                  }}
                />
                <Button type="submit" variant="primary" disabled={busy || draft.trim() === ""}>
                  Add
                </Button>
                <button
                  type="button"
                  className={styles.cancel}
                  onClick={() => {
                    setAdding(false);
                    setDraft("");
                  }}
                >
                  Cancel
                </button>
              </form>
            ) : (
              <button
                type="button"
                className={styles.addLink}
                onClick={() => {
                  setAdding(true);
                  setListed(null);
                }}
              >
                + Add a service
              </button>
            ))}
        </div>
      }
      detail={
        selected && (
          <OpenService
            key={selected.organization}
            row={selected}
            categories={categories}
            busy={busy}
            next={next}
            onCategory={onCategory}
            onStatus={onStatus}
            onNext={() => next && open(next)}
            onRemove={() => setRemoving(selected)}
            onGuideChanged={onGuideChanged}
          />
        )
      }
    />
      {removing && (
        <ConfirmDialog
          title={`Remove ${removing.name}?`}
          confirmLabel="Remove"
          cancelLabel="Keep it"
          busy={busy}
          onConfirm={() => {
            void onRemove(removing.organization).then((gone) => {
              if (gone) setRemoving(null);
            });
          }}
          onCancel={() => setRemoving(null)}
        >
          <p className={styles.dialogLead}>
            {removing.name} comes off your checklist. Its status, and any guide you wrote for it, are deleted from
            this computer.
          </p>
          <p className={styles.dialogNote}>This does not contact {removing.name} or change your account there.</p>
        </ConfirmDialog>
      )}
    </>
  );
}

/** The row's line: the kinds, then which guide it has. */
function rowLine(row: FoundService): string {
  const kinds = kindsLine(row);
  if (row.guide === "yours") return `${kinds} Your own guide.`;
  if (row.guide === "none") return `${kinds} No guide yet.`;
  return kinds;
}

function OpenService({
  row,
  categories,
  busy,
  next,
  onCategory,
  onStatus,
  onNext,
  onRemove,
  onGuideChanged,
}: {
  row: FoundService;
  categories: CategoryOption[];
  busy: boolean;
  next?: FoundService;
  onCategory: (organization: string, categoryId: string) => void;
  onStatus: (organization: string, statusId: string) => void;
  onNext: () => void;
  onRemove: () => void;
  onGuideChanged: () => void;
}) {
  const guide = useServiceGuide(row, onGuideChanged);
  const [editing, setEditing] = useState<EditMode | null>(null);
  if (editing && guide.loaded) {
    return (
      <div>
        <div className={styles.detailHead}>
          <h2 className={styles.detailTitle}>{row.name}</h2>
          <Pill>{row.category}</Pill>
          <span className={styles.editing}>Editing your guide</span>
        </div>
        <GuideEditor
          loaded={guide.loaded}
          start={editing}
          onCancel={() => setEditing(null)}
          onSaved={(saved) => {
            guide.saved(saved);
            setEditing(null);
          }}
        />
      </div>
    );
  }
  return (
    <div>
      <div className={styles.detailHead}>
        <h2 className={styles.detailTitle}>{row.name}</h2>
        <Pill>{row.category}</Pill>
        <CategoryMenu
          current={row.categoryId}
          categories={categories}
          busy={busy}
          onPick={(categoryId) => onCategory(row.organization, categoryId)}
        />
        <GuideActions state={guide} onEdit={setEditing} />
        {row.added && (
          <button type="button" className={styles.remove} disabled={busy} onClick={onRemove}>
            Remove
          </button>
        )}
      </div>
      <WhyLine row={row} facts={subtitle(row)} />
      <GuideView state={guide} organization={row.organization} onEdit={setEditing} />
      <StatusChoice
        name={row.name}
        current={row.status}
        busy={busy}
        next={next?.name}
        onPick={(statusId) => onStatus(row.organization, statusId)}
        onNext={onNext}
      />
    </div>
  );
}

function segmentClass(segment: string): string {
  if (segment === "done") return styles.segDone ?? "";
  if (segment === "unsubscribe") return styles.segUnsubscribe ?? "";
  if (segment === "delete") return styles.segDelete ?? "";
  return styles.segSkipped ?? "";
}

function Progress({ rows, active }: { rows: FoundService[]; active: string }) {
  const total = rows.length;
  const counts = new Map<string, number>();
  for (const row of rows) counts.set(row.status, (counts.get(row.status) ?? 0) + 1);
  const summary = STATUS_COUNTS.map((status) => `${status.label} ${counts.get(status.id) ?? 0}`).join(", ");
  return (
    <div className={styles.progress}>
      <div className={styles.bar} role="img" aria-label={summary}>
        {STATUS_COUNTS.filter((status) => status.segment).map((status) => (
          <span
            key={status.id}
            className={segmentClass(status.segment ?? "")}
            style={{ width: total === 0 ? 0 : `${((counts.get(status.id) ?? 0) / total) * 100}%` }}
          />
        ))}
      </div>
      <div className={styles.counts}>
        {STATUS_COUNTS.map((status) => {
          const text = `${status.label} ${counts.get(status.id) ?? 0}`;
          return status.id === active ? (
            <strong key={status.id}>{text}</strong>
          ) : (
            <span key={status.id}>{text}</span>
          );
        })}
      </div>
    </div>
  );
}

function StatusChoice({
  name,
  current,
  busy,
  next,
  onPick,
  onNext,
}: {
  name: string;
  current: FoundService["status"];
  busy: boolean;
  next?: string;
  onPick: (statusId: string) => void;
  onNext: () => void;
}) {
  return (
    <div className={styles.statusBlock}>
      <SectionLabel>What did you do?</SectionLabel>
      <div className={styles.statusActions} role="group" aria-label={`What did you do with ${name}?`}>
        {STATUS_BUTTONS.map((status) => (
          <button
            key={status.id}
            type="button"
            className={styles.statusButton}
            aria-pressed={current === status.id}
            disabled={busy}
            onClick={() => {
              if (current !== status.id) onPick(status.id);
            }}
          >
            {status.label}
          </button>
        ))}
      </div>
      <div className={styles.statusFoot}>
        <p className={styles.statusNote}>Marking a status does not sign in to {name} or send mail.</p>
        {next && (
          <button type="button" className={styles.next} onClick={onNext}>
            Next: {next}
          </button>
        )}
      </div>
    </div>
  );
}

function FilterMenu({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: string;
  options: { id: string; label: string }[];
  onChange: (id: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const current = options.find((option) => option.id === value)?.label ?? value;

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
        className={styles.filterButton}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={label}
        onClick={() => setOpen((shown) => !shown)}
      >
        <span>{current}</span>
        <span className={styles.caret} aria-hidden="true" />
      </button>
      {open && (
        <div role="menu" className={styles.menu} aria-label={label}>
          {options.map((option) => (
            <button
              key={option.id}
              type="button"
              role="menuitemradio"
              aria-checked={option.id === value}
              className={option.id === value ? `${styles.menuItem} ${styles.menuCurrent}` : styles.menuItem}
              onClick={() => {
                setOpen(false);
                onChange(option.id);
              }}
            >
              <span>{option.label}</span>
              {option.id === value && <span className={styles.tick}>✓</span>}
            </button>
          ))}
        </div>
      )}
    </div>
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
