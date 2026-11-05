import { useEffect, useState } from "react";

import { commands, errorText, type ListSearch, type MyCompany, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, Icon } from "@freeorbit/ui-kit";

import { StepHelp } from "../../StepHelp.tsx";
import { countLine, matchLine, mineLine } from "../companyLines.ts";
import { today } from "../today.ts";
import { AddCompany } from "./AddCompany.tsx";
import styles from "./Companies.module.css";

// dr-prepare-companies, dr-prepare-companies-list, dr-prepare-add, and
// dr-confirm-remove: search the list, pick, add your own, edit, and remove
// (DR-03, DR-04). The hand-over line from Uplink arrives with chunk 26.
export function Companies({
  companies,
  onCompanies,
}: {
  companies: MyCompany[];
  onCompanies: (next: MyCompany[]) => void;
}) {
  const [query, setQuery] = useState("");
  const [found, setFound] = useState<ListSearch | null>(null);
  const [picked, setPicked] = useState<string[]>([]);
  const [editing, setEditing] = useState<MyCompany | "new" | null>(null);
  const [removing, setRemoving] = useState<{ company: MyCompany; requests: number } | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const { busy, error, setError, run } = useAction();

  useEffect(() => {
    if (!query.trim()) {
      setFound(null);
      return;
    }
    let gone = false;
    unwrap(commands.downlinkSearchCompanies(query))
      .then((next) => {
        if (!gone) setFound(next);
      })
      .catch((err) => {
        if (!gone) setError(errorText(err));
      });
    return () => {
      gone = true;
    };
  }, [query]);

  async function addPicked() {
    await run(async () => {
      onCompanies(await unwrap(commands.downlinkPickCompanies(picked, today())));
      setNote(`Added ${picked.length === 1 ? "1 company" : `${picked.length} companies`} to your list.`);
      setPicked([]);
      setQuery("");
    });
  }

  async function askRemove(company: MyCompany) {
    await run(async () => {
      setRemoving({ company, requests: await unwrap(commands.downlinkCompanyRequests(company.id)) });
    });
  }

  async function remove(company: MyCompany) {
    await run(async () => {
      onCompanies(await unwrap(commands.downlinkRemoveCompany(company.id)));
      setRemoving(null);
      setNote(`Removed ${company.name}.`);
    });
  }

  if (editing) {
    return (
      <AddCompany
        company={editing === "new" ? null : editing}
        onDone={(saved, existing) => {
          setEditing(null);
          unwrap(commands.downlinkMyCompanies())
            .then(onCompanies)
            .catch((err) => setError(errorText(err)));
          if (saved) setNote(existing ? `${saved.name} is already on your list.` : `Saved ${saved.name}.`);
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
        <input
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
        <Results found={found} picked={picked} onPicked={setPicked} />
      ) : (
        <YourList
          companies={companies}
          busy={busy}
          onEdit={setEditing}
          onRemove={(company) => void askRemove(company)}
        />
      )}

      <div className={styles.actions}>
        {searching && (
          <Button variant="primary" disabled={busy || picked.length === 0} onClick={() => void addPicked()}>
            {picked.length > 1 ? `Add ${picked.length} companies` : picked.length === 1 ? "Add 1 company" : "Add companies"}
          </Button>
        )}
        <button type="button" className={styles.link} onClick={() => setEditing("new")}>
          <Icon name="add" />
          Add one that is not listed
        </button>
      </div>
      {note && <p className={styles.note} role="status">{note}</p>}
      <ErrorLine text={error} />

      {removing && (
        <ConfirmDialog
          title={`Remove ${removing.company.name}?`}
          confirmLabel="Remove"
          cancelLabel="Keep it"
          tone="danger"
          busy={busy}
          onConfirm={() => void remove(removing.company)}
          onCancel={() => setRemoving(null)}
        >
          {removing.requests === 0
            ? "Its contact goes from this computer."
            : `Its contact and its ${removing.requests === 1 ? "request" : `${removing.requests} requests`}, with their letters, dates, and notes, go from this computer.`}{" "}
          A letter already sent is not unsent, and the company is not contacted.
        </ConfirmDialog>
      )}
    </section>
  );
}

/** Search results to pick from (DR-03). */
function Results({
  found,
  picked,
  onPicked,
}: {
  found: ListSearch | null;
  picked: string[];
  onPicked: (next: string[]) => void;
}) {
  if (!found) return <p className={styles.empty}>Searching…</p>;
  if (found.matches.length === 0) {
    return <p className={styles.empty}>No company in the list matches. You can add it yourself.</p>;
  }
  return (
    <>
      <ul className={styles.rows}>
        {found.matches.map((match) => {
          const on = match.onList || picked.includes(match.slug);
          return (
            <li key={match.slug}>
              <label className={match.onList ? `${styles.row} ${styles.off}` : styles.row}>
                <input
                  type="checkbox"
                  checked={on}
                  disabled={match.onList}
                  onChange={() =>
                    onPicked(on ? picked.filter((slug) => slug !== match.slug) : [...picked, match.slug])
                  }
                />
                <span className={styles.grow}>
                  <span className={styles.name}>{match.name}</span>
                  <span className={styles.detail}>{matchLine(match)}</span>
                </span>
                <span className={match.onList ? styles.muted : styles.accent}>
                  {match.onList ? "On your list" : picked.includes(match.slug) ? "Picked" : ""}
                </span>
              </label>
            </li>
          );
        })}
      </ul>
      {found.more > 0 && (
        <p className={styles.muted}>
          {found.more} more match. Type more of the name to narrow the list.
        </p>
      )}
    </>
  );
}

/** The companies on the user's list, while the search is empty (DR-03, DR-04). */
function YourList({
  companies,
  busy,
  onEdit,
  onRemove,
}: {
  companies: MyCompany[];
  busy: boolean;
  onEdit: (company: MyCompany) => void;
  onRemove: (company: MyCompany) => void;
}) {
  if (companies.length === 0) {
    return <p className={styles.empty}>No companies yet. Search the list, or add one that is not listed.</p>;
  }
  return (
    <>
      <div className={styles.label}>Your list</div>
      <ul className={styles.rows}>
        {companies.map((company) => (
          <li key={company.id} className={styles.row}>
            <span className={styles.grow}>
              <span className={styles.name}>{company.name}</span>
              <span className={styles.detail}>{mineLine(company)}</span>
            </span>
            {company.origin === "own" && (
              <span className={styles.buttons}>
                <Button disabled={busy} onClick={() => onEdit(company)}>
                  Edit
                </Button>
                <Button disabled={busy} onClick={() => onRemove(company)}>
                  Remove
                </Button>
              </span>
            )}
          </li>
        ))}
      </ul>
    </>
  );
}
