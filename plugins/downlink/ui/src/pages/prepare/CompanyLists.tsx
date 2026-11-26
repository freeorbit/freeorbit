import { useEffect, useState } from "react";

import { commands, errorText, type Handover, type ListSearch, type MyCompany, unwrap } from "@freeorbit/plugin-client";
import { Button, Checkbox, Icon, Inset, Placeholder, rowClass, rowsClass, WindowedList } from "@freeorbit/ui-kit";

import { arrivedDetail, arrivedTitle, matchLine, mineLine, uplinkGroups, uplinkLine } from "../../text/companyLines.ts";
import styles from "./Companies.module.css";

/** How long typing pauses before the list is searched, so each keystroke does not (PERF-053). */
const SEARCH_PAUSE_MS = 150;

/**
 * The shipped list's matches for what the user typed, read once typing pauses
 * (DR-03), or why the last search failed, until one works (UI-029).
 */
export function useListSearch(query: string): { found: ListSearch | null; failed: string | null } {
  const [found, setFound] = useState<ListSearch | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  useEffect(() => {
    if (!query.trim()) {
      setFound(null);
      setFailed(null);
      return;
    }
    let gone = false;
    const wait = setTimeout(() => {
      unwrap(commands.downlinkSearchCompanies(query))
        .then((next) => {
          if (gone) return;
          setFound(next);
          setFailed(null);
        })
        .catch((err) => {
          if (gone) return;
          setFound(null);
          setFailed(errorText(err));
        });
    }, SEARCH_PAUSE_MS);
    return () => {
      gone = true;
      clearTimeout(wait);
    };
  }, [query]);
  return { found, failed };
}

/**
 * The lists while the search is empty: after a hand-over, the services from
 * Uplink and then the rest, scrolling as one so none is squeezed (DR-03 to DR-05).
 */
export function CompanyLists({
  companies,
  handover,
  busy,
  onEdit,
  onRemove,
}: {
  companies: MyCompany[];
  handover: Handover | null;
  busy: boolean;
  onEdit: (company: MyCompany) => void;
  onRemove: (company: MyCompany) => void;
}) {
  if (!handover) {
    return <YourList companies={companies} hasUplink={false} busy={busy} onEdit={onEdit} onRemove={onRemove} />;
  }
  return (
    <div className={styles.lists}>
      <FromUplink handover={handover} companies={companies} busy={busy} onEdit={onEdit} />
      <YourList companies={uplinkGroups(companies).rest} hasUplink busy={busy} onEdit={onEdit} onRemove={onRemove} />
    </div>
  );
}

/** Search results to pick from (DR-03). */
export function Results({
  found,
  picked,
  onPicked,
  onListed,
}: {
  found: ListSearch | null;
  picked: string[];
  onPicked: (next: string[]) => void;
  onListed: (name: string) => void;
}) {
  if (!found) return <Placeholder state="loading">Searching…</Placeholder>;
  if (found.matches.length === 0) {
    return (
      <Placeholder state="empty" icon="search" title="No company in the list matches">
        You can add it yourself.
      </Placeholder>
    );
  }
  return (
    <>
      <ul className={`${rowsClass()} ${styles.rows}`}>
        {found.matches.map((match) => {
          const on = match.onList || picked.includes(match.slug);
          return (
            <li key={match.slug}>
              <label className={match.onList ? `${rowClass()} ${styles.row} ${styles.off}` : `${rowClass()} ${styles.row}`}>
                <Checkbox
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
                {match.onList ? (
                  <Button variant="text" size="small" onClick={() => onListed(match.name)}>
                    On your list
                  </Button>
                ) : (
                  <span className={styles.accent}>{picked.includes(match.slug) ? "Picked" : ""}</span>
                )}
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

/** How many matched rows show before "N more matched". */
const MATCHED_SHOWN = 3;

/**
 * dr-prepare-from-uplink: the last hand-over, then the services from Uplink,
 * matched or asking for a contact (DR-05). Downlink did not read Uplink.
 */
function FromUplink({
  handover,
  companies,
  busy,
  onEdit,
}: {
  handover: Handover;
  companies: MyCompany[];
  busy: boolean;
  onEdit: (company: MyCompany) => void;
}) {
  const [allMatched, setAllMatched] = useState(false);
  const { matched, needContact } = uplinkGroups(companies);
  const shown = allMatched ? matched : matched.slice(0, MATCHED_SHOWN);
  return (
    <>
      <Inset className={styles.arrived} role="status">
        <Icon name="mail" />
        <span className={styles.arrivedTitle}>{arrivedTitle(handover)}</span>
        <span className={styles.detail}>{arrivedDetail(handover)}</span>
      </Inset>
      {matched.length > 0 && (
        <>
          <div className={styles.label}>Matched to the company list</div>
          <ul className={`${rowsClass()} ${styles.rows}`}>
            {shown.map((company) => (
              <li key={company.id} className={`${rowClass()} ${styles.row}`}>
                <span className={styles.grow}>
                  <span className={styles.name}>{company.name}</span>
                  <span className={styles.detail}>{uplinkLine(company)}</span>
                </span>
                <span className={styles.muted}>From Uplink</span>
              </li>
            ))}
            {matched.length > shown.length && (
              <li className={`${rowClass()} ${styles.row}`}>
                <Button variant="text" size="small" onClick={() => setAllMatched(true)}>
                  {matched.length - shown.length} more matched
                </Button>
              </li>
            )}
          </ul>
        </>
      )}
      {needContact.length > 0 && (
        <>
          <div className={styles.label}>No contact yet</div>
          {/* A hand-over can bring up to 600: only the rows in view are built (PERF-WINDOW, PERF-082). */}
          <WindowedList
            as="ul"
            className={`${rowsClass()} ${styles.rows}`}
            aria-label="No contact yet"
            items={needContact}
            rowKey={(company) => company.id}
            estimate={52}
            renderRow={(company) => (
              <li className={`${rowClass()} ${styles.row}`}>
                <span className={styles.grow}>
                  <span className={styles.name}>{company.name}</span>
                  <span className={styles.detail}>{uplinkLine(company)}</span>
                </span>
                <Button size="small" disabled={busy} onClick={() => onEdit(company)}>
                  Add a contact
                </Button>
              </li>
            )}
          />
          <p className={styles.note}>
            A letter can be written once a company has a contact. Downlink did not read Uplink: you sent this list from
            there.
          </p>
        </>
      )}
    </>
  );
}

/** The companies on the user's list, while the search is empty (DR-03, DR-04). */
function YourList({
  companies,
  hasUplink,
  busy,
  onEdit,
  onRemove,
}: {
  companies: MyCompany[];
  /** The services from Uplink show above, so an empty rest says nothing. */
  hasUplink: boolean;
  busy: boolean;
  onEdit: (company: MyCompany) => void;
  onRemove: (company: MyCompany) => void;
}) {
  if (companies.length === 0) {
    if (hasUplink) return null;
    return (
      <Placeholder state="empty" icon="company" title="No companies yet">
        Search the list, or add one that is not listed.
      </Placeholder>
    );
  }
  return (
    <>
      <div className={styles.label}>Your list</div>
      {/* With a hand-over this list can pass 500: only the rows in view are built (PERF-WINDOW, PERF-082). */}
      <WindowedList
        as="ul"
        className={`${rowsClass()} ${styles.rows}`}
        aria-label="Your list"
        items={companies}
        rowKey={(company) => company.id}
        estimate={52}
        renderRow={(company) => (
          <li className={`${rowClass()} ${styles.row}`}>
            <span className={styles.grow}>
              <span className={styles.name}>{company.name}</span>
              <span className={styles.detail}>{mineLine(company)}</span>
            </span>
            {company.editable && (
              <span className={styles.buttons}>
                <Button size="small" disabled={busy} onClick={() => onEdit(company)}>
                  Edit
                </Button>
                <Button size="small" disabled={busy} onClick={() => onRemove(company)}>
                  Remove
                </Button>
              </span>
            )}
          </li>
        )}
      />
    </>
  );
}
