import { useState } from "react";

import { commands, errorText, type Handover, type MyCompany, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, TextField } from "@freeorbit/ui-kit";

import { StepHelp } from "../../parts/StepHelp.tsx";
import { countLine } from "../../text/companyLines.ts";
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
  const found = useListSearch(query, setError);

  async function addPicked() {
    await run(async () => {
      const before = new Set(companies.map((company) => company.id));
      const next = await unwrap(commands.downlinkPickCompanies(picked, today()));
      onCompanies(next);
      setPicked([]);
      setQuery("");
      // All the new ones are added, and the first new one opens (DR-03).
      // They are added in pick order, so the lowest new id is the first picked.
      const first = next.filter((company) => !before.has(company.id)).sort((a, b) => a.id - b.id)[0];
      if (first) openRequests(PLUGIN, `company-${first.id}`);
      else setNote("They are already on your list.");
    });
  }

  if (editing) {
    return (
      <AddCompany
        company={editing === "new" ? null : editing}
        onDone={(saved, existing, listed) => {
          setEditing(null);
          unwrap(commands.downlinkMyCompanies())
            .then(onCompanies)
            .catch((err) => setError(errorText(err)));
          if (saved)
            setNote(
              existing
                ? `${saved.name} is already on your list.`
                : listed
                  ? `Saved ${saved.name}. It is ${listed} in the list, so it uses that entry, with the contact you typed.`
                  : `Saved ${saved.name}.`,
            );
        }}
      />
    );
  }

  const searching = query.trim().length > 0;
  return (
    <section className={styles.step}>
      <div className={styles.head}>
        <h2 className={styles.title}>Companies</h2>
        <span className={styles.muted}>{countLine(companies)}</span>
      </div>
      <StepHelp stepId="companies" title="About the company list">
        The list comes from an open database of privacy contacts, checked before it ships. It can be out of date, and
        the company's own privacy policy has the last word.
      </StepHelp>

      <label className={styles.search}>
        <Icon name="search" />
        <TextField
          type="search"
          value={query}
          placeholder="Search the list of companies"
          aria-label="Search the list of companies"
          onChange={(event) => {
            setQuery(event.target.value);
            setNote(null);
          }}
        />
      </label>

      {searching ? (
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
      ) : (
        <CompanyLists
          companies={companies}
          handover={handover}
          busy={busy}
          onEdit={setEditing}
          onRemove={setRemoving}
        />
      )}

      <div className={styles.actions}>
        {searching && (
          <Button variant="primary" disabled={busy || picked.length === 0} onClick={() => void addPicked()}>
            {picked.length > 1 ? `Add ${picked.length} companies` : picked.length === 1 ? "Add 1 company" : "Add companies"}
          </Button>
        )}
        <Button variant="text" size="small" onClick={() => setEditing("new")}>
          <Icon name="add" />
          Add one that is not listed
        </Button>
      </div>
      {note && <p className={styles.note} role="status">{note}</p>}
      <ErrorLine text={error} />

      {removing && (
        <RemoveDialog
          target={{ kind: "company", id: removing.id }}
          onCancel={() => setRemoving(null)}
          onRemoved={() => {
            setRemoving(null);
            setNote(`Removed ${removing.name}.`);
            unwrap(commands.downlinkMyCompanies())
              .then(onCompanies)
              .catch((err) => setError(errorText(err)));
          }}
        />
      )}
    </section>
  );
}
