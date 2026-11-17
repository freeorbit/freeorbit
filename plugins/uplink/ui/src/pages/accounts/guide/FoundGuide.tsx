/// <reference path="../../../devCatalog.d.ts" />
import { lazy, Suspense, useState } from "react";

import {
  commands,
  unwrap,
  useAction,
  type GuideTab,
  type ServiceGuide as Loaded,
} from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, Guide, GuideSources, Segmented } from "@freeorbit/ui-kit";

import { shortDate } from "@freeorbit/ui-kit/format";

import { FlagButton, FlagMark } from "./Flag.tsx";
import { switchOptions, type Shown } from "./foundView.ts";
import { GuideEditor } from "./GuideEditor.tsx";
import { seededFromFound, useReplaceFound } from "./useReplaceFound.tsx";
import styles from "./ServiceGuide.module.css";

// Add to shipped catalog, in a developer build only (GM-41, D-GM-136): an
// everyday bundle drops the import, so none of its code or text ships.
const ShipButton = __DEV_CATALOG__ ? lazy(() => import("./ship/ShipButton.tsx")) : null;

/** The switch, when a tab has more than one guide; switching changes only what is shown. */
export function GuideSwitch({ tab, shown, onShow }: { tab: GuideTab; shown: Shown; onShow: (next: Shown) => void }) {
  const options = switchOptions(tab);
  if (options.length < 2) return null;
  return <Segmented label="Which guide" options={options} value={shown} onChange={onShow} />;
}

/** The mark on a found guide, as GM-38.1 and GM-38.2 word it. */
function mark(found: NonNullable<GuideTab["found"]>): string {
  return found.checked
    ? `Found by the assistant, checked by you on ${shortDate(found.checked)}.`
    : `Found by the assistant on ${shortDate(found.found)}. Not checked yet.`;
}

// gm-accounts-found. A found guide on its task tab, with its mark: Mark
// checked, Edit, and Discard (GM-38.1, GM-38.2, GM-38.12, GM-38.13).
export function FoundGuide({
  organization,
  name,
  tab,
  onOpenLink,
  onChanged,
}: {
  organization: string;
  name: string;
  tab: GuideTab;
  onOpenLink: (address: string) => void;
  onChanged: (guide: Loaded) => void;
}) {
  const [editing, setEditing] = useState(false);
  const [discarding, setDiscarding] = useState(false);
  const { busy, error, run } = useAction();
  // A found guide's tab id is its task: a built-in task's, or one the user added,
  // whose found guide has no flag (GM-36.4).
  const replace = useReplaceFound(organization, tab.id, !!tab.own, `${name}, ${tab.label}`);
  const found = tab.found;
  if (!found) return null;
  const pick = [{ organization, task: tab.id }];
  const reload = async () => onChanged(await unwrap(commands.uplinkServiceGuide(organization)));

  if (editing) {
    // Edit starts from the found guide; Save makes it the user's own, and the found copy goes (GM-38.2).
    return (
      <>
        <GuideEditor
          organization={organization}
          tab={seededFromFound(tab) ?? tab}
          start="sections"
          saveTo={replace.saveTo}
          onSaved={(guide) => {
            setEditing(false);
            onChanged(guide);
          }}
          onCancel={() => setEditing(false)}
        />
        {replace.dialog}
      </>
    );
  }

  return (
    <>
      <div className={styles.foundMark}>
        <span>{mark(found)}</span>
      </div>
      {!tab.added && <FlagMark organization={organization} tab={tab} which="found" onChanged={() => void reload()} />}
      <div className={styles.buttons}>
        {!found.checked && (
          <Button
            size="small"
            variant="primary"
            disabled={busy}
            onClick={() =>
              void run(async () => {
                await unwrap(commands.uplinkMarkGuidesChecked(pick));
                await reload();
              })
            }
          >
            Mark checked
          </Button>
        )}
        <Button size="small" disabled={busy} onClick={() => setEditing(true)}>
          Edit
        </Button>
        <Button size="small" disabled={busy} onClick={() => setDiscarding(true)}>
          Discard
        </Button>
        {ShipButton && found.checked && !tab.added && (
          <Suspense fallback={null}>
            <ShipButton organization={organization} name={name} />
          </Suspense>
        )}
      </div>
      {found.sections.length > 0 ? (
        <Guide
          sections={found.sections}
          onOpenLink={onOpenLink}
          footer={
            <GuideSources
              sources={found.sources}
              checked={found.checked ?? found.found}
              dateLabel={found.checked ? "Checked" : "Read"}
              onOpen={onOpenLink}
              action={
                // Any found guide on a built-in task can be flagged; one not checked yet stays in Review (GM-39.12).
                !tab.added && (
                  <FlagButton organization={organization} name={name} tab={tab} which="found" onChanged={() => void reload()} />
                )
              }
            />
          }
        />
      ) : (
        <p className={styles.mine}>The pages it read do not cover this task.</p>
      )}
      <ErrorLine text={error} />
      {discarding && (
        <ConfirmDialog
          title={`Discard the found guide for ${name}, ${tab.label}?`}
          confirmLabel="Discard"
          busy={busy}
          onConfirm={() =>
            void run(async () => {
              setDiscarding(false);
              await unwrap(commands.uplinkDiscardFoundGuides(pick));
              await reload();
            })
          }
          onCancel={() => setDiscarding(false)}
        >
          <p>Only the found guide goes. Our guide and your own for this tab stay as they are.</p>
          <p>This cannot be undone. A new run can fetch it again, at its cost.</p>
        </ConfirmDialog>
      )}
    </>
  );
}
