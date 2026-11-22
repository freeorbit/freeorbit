import { useState } from "react";

import { commands, errorText, type Handover, type MyCompany, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, SearchField } from "@freeorbit/ui-kit";

import { StepHelp } from "../../parts/StepHelp.tsx";
import { addLabel, countLine, savedNote } from "../../text/companyLines.ts";
import { RemoveDialog } from "../../parts/RemoveDialog.tsx";
import { today } from "../../text/today.ts";
import { AddCompany } from "./AddCompany.tsx";
import { CompanyLists, Results, useListSearch } from "./CompanyLists.tsx";
import styles from "./Companies.module.css";
import { PLUGIN } from "../../plugin.ts";
import { openRequests } from "../requests/opening.ts";

// dr-prepare-companies, dr-prepare-companies-list, dr-prepare-add,
// dr-confirm-remove, and dr-prepare-from-uplink: search the list, pick, add
// your own, edit, remove, and the services sent from Uplink (DR-03 to DR-05).
export function Companies({
  companies,
  handover,
  onCompanies,
}: {
  companies: MyCompany[];
  handover: Handover | null;
  onCompanies: (next: MyCompany[]) => void;
}) {
  const [query, setQuery] = useState("");
  const [picked, setPicked] = useState<string[]>([]);
  const [editing, setEditing] = useState<MyCompany | "new" | null>(null);
  const [removing, setRemoving] = useState<MyCompany | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const { busy, error, setError, run } = useAction();
  const { found, failed } = useListSearch(query);
  // The list again after an edit or a removal, which change it on their own.
  const reload = () =>
    void unwrap(commands.downlinkMyCompanies())
      .then(onCompanies)
      .catch((err) => setError(errorText(err)));

  const addPicked = () =>
    run(async () => {
      const next = await addAndOpen(companies, picked);
      onCompanies(next.companies);
      setPicked([]);
      setQuery("");
      if (!next.opened) setNote("They are already on your list.");
    });

  const edited = (saved: MyCompany | null, existing: boolean, listed?: string | null) => {
    setEditing(null);
    reload();
    if (saved) setNote(savedNote(saved.name, existing, listed ?? null));
  };
  if (editing) return <AddCompany company={editing === "new" ? null : editing} onDone={edited} />;

  const searching = query.trim().length > 0;
  return (
    <section className={styles.step}>
      <CompaniesHead companies={companies} />

      <SearchField
        className={styles.search}
        value={query}
        label="Search the list of companies"
        onChange={(value) => {
          setQuery(value);
          setNote(null);
        }}
      />

      {searching ? (
        // A failed search is not still searching: only its error shows (UI-029).
        !failed && (
          <Results
            found={found}
            picked={picked}
            onPicked={setPicked}
            onListed={(name) => {
              // Picking one already on the list opens the list, with a line saying it is there (DR-03, E2E-017).
              setQuery("");
              setNote(`${name} is already on your list.`);
            }}
          />
        )
      ) : (
        <CompanyLists
          companies={companies}
          handover={handover}
          busy={busy}
          onEdit={setEditing}
          onRemove={setRemoving}
        />
      )}

      <CompanyActions
        picked={searching ? picked.length : null}
        busy={busy}
        onAdd={() => void addPicked()}
        onNew={() => setEditing("new")}
      />
      {note && <p className={styles.note} role="status">{note}</p>}
      <ErrorLine text={error ?? failed} />

      {removing && (
        <RemoveDialog
          target={{ kind: "company", id: removing.id }}
          onCancel={() => setRemoving(null)}
          onRemoved={() => {
            setRemoving(null);
            setNote(`Removed ${removing.name}.`);
            reload();
          }}
        />
      )}
    </section>
  );
}

/**
 * Add the picked list entries, and open the first new one (DR-03). They are
 * added in pick order, so the lowest new id is the first picked. Returns the
 * list and whether one opened; none opens when all were there already.
 */
async function addAndOpen(companies: MyCompany[], picked: string[]): Promise<{ companies: MyCompany[]; opened: boolean }> {
  const before = new Set(companies.map((company) => company.id));
  const next = await unwrap(commands.downlinkPickCompanies(picked, today()));
  const first = next.filter((company) => !before.has(company.id)).sort((a, b) => a.id - b.id)[0];
  if (first) openRequests(PLUGIN, `company-${first.id}`);
  return { companies: next, opened: Boolean(first) };
}

/** The step's title, its count, and what the list is (DR-03). */
function CompaniesHead({ companies }: { companies: MyCompany[] }) {
  return (
    <>
      <div className={styles.head}>
        <h2 className={styles.title}>Companies</h2>
        <span className={styles.muted}>{countLine(companies)}</span>
      </div>
      <StepHelp stepId="companies" title="About the company list">
        The list comes from an open database of privacy contacts, checked before it ships. It can be out of date, and
        the company's own privacy policy has the last word.
      </StepHelp>
    </>
  );
}

/** Add what is picked, shown while searching, and add one not on the list (DR-03, DR-04). */
function CompanyActions({
  picked,
  busy,
  onAdd,
  onNew,
}: {
  /** How many are picked, or null when not searching. */
  picked: number | null;
  busy: boolean;
  onAdd: () => void;
  onNew: () => void;
}) {
  return (
    <div className={styles.actions}>
      {picked !== null && (
        <Button variant="primary" disabled={busy || picked === 0} onClick={onAdd}>
          {addLabel(picked)}
        </Button>
      )}
      <Button variant="text" size="small" onClick={onNew}>
        <Icon name="add" />
        Add one that is not listed
      </Button>
    </div>
  );
}
