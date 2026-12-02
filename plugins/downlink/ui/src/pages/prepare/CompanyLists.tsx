import { useEffect, useMemo, useState } from "react";

import { commands, errorText, type Handover, type ListSearch, type MyCompany, unwrap, useAfterPause } from "@freeorbit/plugin-client";
import { Button, Checkbox, Icon, Inset, Placeholder, rowClass, rowsClass, RowText, SectionLabel, WindowedList } from "@freeorbit/ui-kit";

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
  const empty = !query.trim();
  // An empty box clears at once; a search waits for typing to pause.
  useEffect(() => {
    if (empty) {
      setFound(null);
      setFailed(null);
    }
  }, [empty]);
  useAfterPause(query, SEARCH_PAUSE_MS, (value, current) => {
    if (!value.trim()) return;
    unwrap(commands.downlinkSearchCompanies(value))
      .then((next) => {
        if (!current()) return;
        setFound(next);
        setFailed(null);
      })
      .catch((err) => {
        if (!current()) return;
        setFound(null);
        setFailed(errorText(err));
      });
  });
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
  // Worked out once a list, for both parts below (PERF-102).
  const groups = useMemo(() => uplinkGroups(companies), [companies]);
  if (!handover) {
    return <YourList companies={companies} hasUplink={false} busy={busy} onEdit={onEdit} onRemove={onRemove} />;
  }
  return (
    <div className={styles.lists}>
      <FromUplink handover={handover} groups={groups} busy={busy} onEdit={onEdit} />
      <YourList companies={groups.rest} hasUplink busy={busy} onEdit={onEdit} onRemove={onRemove} />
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
              <label className={match.onList ? `${rowClass(false, true)} ${styles.pick} ${styles.off}` : `${rowClass(false, true)} ${styles.pick}`}>
                <Checkbox
                  checked={on}
                  disabled={match.onList}
                  onChange={() =>
                    onPicked(on ? picked.filter((slug) => slug !== match.slug) : [...picked, match.slug])
                  }
                />
                <RowText title={match.name} detail={matchLine(match)} />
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
  groups,
  busy,
  onEdit,
}: {
  handover: Handover;
  groups: { matched: MyCompany[]; needContact: MyCompany[] };
  busy: boolean;
  onEdit: (company: MyCompany) => void;
}) {
  const [allMatched, setAllMatched] = useState(false);
  const { matched, needContact } = groups;
  const shown = matched.slice(0, MATCHED_SHOWN);
  return (
    <>
      <Inset className={styles.arrived} role="status">
        <Icon name="mail" />
        <span className={styles.arrivedTitle}>{arrivedTitle(handover)}</span>
        <span className={styles.detail}>{arrivedDetail(handover)}</span>
      </Inset>
      {matched.length > 0 && (
        <>
          <SectionLabel className={styles.label}>Matched to the company list</SectionLabel>
          {allMatched ? (
            // Every matched one, up to 600: only the rows in view are built (PERF-101).
            <WindowedList
              as="ul"
              className={`${rowsClass()} ${styles.rows}`}
              aria-label="Matched to the company list"
              items={matched}
              rowKey={(company) => company.id}
              estimate={52}
              renderRow={(company) => <MatchedRow company={company} />}
            />
          ) : (
            <ul className={`${rowsClass()} ${styles.rows}`}>
              {shown.map((company) => (
                <MatchedRow key={company.id} company={company} />
              ))}
              {matched.length > shown.length && (
                <li className={rowClass(false, true)}>
                  <Button variant="text" size="small" onClick={() => setAllMatched(true)}>
                    {matched.length - shown.length} more matched
                  </Button>
                </li>
              )}
            </ul>
          )}
        </>
      )}
      {needContact.length > 0 && (
        <>
          <SectionLabel className={styles.label}>No contact yet</SectionLabel>
          {/* A hand-over can bring up to 600: only the rows in view are built (PERF-WINDOW, PERF-082). */}
          <WindowedList
            as="ul"
            className={`${rowsClass()} ${styles.rows}`}
            aria-label="No contact yet"
            items={needContact}
            rowKey={(company) => company.id}
            estimate={52}
            renderRow={(company) => (
              <li className={rowClass(false, true)}>
                <RowText title={company.name} detail={uplinkLine(company)} />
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
      <SectionLabel className={styles.label}>Your list</SectionLabel>
      {/* With a hand-over this list can pass 500: only the rows in view are built (PERF-WINDOW, PERF-082). */}
      <WindowedList
        as="ul"
        className={`${rowsClass()} ${styles.rows}`}
        aria-label="Your list"
        items={companies}
        rowKey={(company) => company.id}
        estimate={52}
        renderRow={(company) => (
          <li className={rowClass(false, true)}>
            <RowText title={company.name} detail={mineLine(company)} />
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

/** One company from Uplink that the shipped list matched. */
function MatchedRow({ company }: { company: MyCompany }) {
  return (
    <li className={rowClass(false, true)}>
      <RowText title={company.name} detail={uplinkLine(company)} />
      <span className={styles.muted}>From Uplink</span>
    </li>
  );
}
