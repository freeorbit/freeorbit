import { useEffect, useState } from "react";

import { pickFolder, unwrap, useAction } from "@freeorbit/plugin-client";
import { commands, type ShipDialog as Loaded } from "@freeorbit/plugin-client/dev-bindings";
import { Button, ConfirmDialog, ErrorLine, Pill } from "@freeorbit/ui-kit";
import { shortDate } from "@freeorbit/ui-kit/format";

import { lineDiff } from "./lineDiff.ts";
import styles from "./Ship.module.css";

// gm-guides-ship. Add to shipped catalog, in a developer build only (GM-41,
// D-GM-134): the service's file in the repository copy, now and after. This
// module is loaded only behind __DEV_CATALOG__, so an everyday bundle has none
// of it (D-GM-136).
export default function ShipButton({ organization, name }: { organization: string; name: string }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button size="small" onClick={() => setOpen(true)}>
        Add to shipped catalog
      </Button>
      {open && <ShipDialog organization={organization} name={name} onClose={() => setOpen(false)} />}
    </>
  );
}

function ShipDialog({ organization, name, onClose }: { organization: string; name: string; onClose: () => void }) {
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [written, setWritten] = useState<string | null>(null);
  const { busy, error, run } = useAction();
  useEffect(() => {
    void run(async () => setLoaded(await unwrap(commands.uplinkShipPreview(organization))));
    // Loaded once, when the dialog opens.
  }, [organization]);
  const chooseRepo = () =>
    void run(async () => {
      const path = await pickFolder({ title: "Your copy of the Freeorbit repository" });
      if (path) setLoaded(await unwrap(commands.uplinkShipChooseRepo(organization, path)));
    });
  const preview = loaded?.preview ?? null;
  const diff = preview ? lineDiff(preview.before ?? "", preview.after) : null;
  const same = preview !== null && preview.before === preview.after;

  if (written) {
    return (
      <ConfirmDialog
        title={`${written} is written`}
        tone="primary"
        confirmLabel="Done"
        cancelLabel={null}
        onConfirm={onClose}
        onCancel={onClose}
      >
        <p className={styles.secondary}>Nothing is committed. Land it on a branch by pull request; the app shows it after a rebuild.</p>
      </ConfirmDialog>
    );
  }

  return (
    <ConfirmDialog
      title={`Add ${name} to the shipped catalog?`}
      aside={<Pill tone="accent">Developer build</Pill>}
      width="880px"
      tone="primary"
      busy={busy}
      confirmDisabled={!preview || same}
      confirmLabel={preview ? `Write ${preview.fileName}` : "Write"}
      extra={loaded?.repo ? { label: "Change folder", onClick: chooseRepo } : undefined}
      onConfirm={() =>
        void run(async () => {
          const done = await unwrap(commands.uplinkShipWrite(organization));
          setWritten(done.fileName);
        })
      }
      onCancel={onClose}
    >
      {loaded && !loaded.repo && (
        <>
          <p className={styles.secondary}>Choose your copy of the Freeorbit repository. The file is written into its services folder.</p>
          <Button onClick={chooseRepo} disabled={busy}>
            Choose the repository folder
          </Button>
        </>
      )}
      {preview && diff && (
        <>
          <p className={styles.secondary}>
            Writes <strong>{preview.path}</strong> in your repository copy at {loaded?.repo}. Nothing is committed: land it on a branch by pull
            request.
          </p>
          <div className={styles.ship}>
            <div>
              <div className={styles.label}>{preview.before === null ? "Now, not in the catalog" : "Now"}</div>
              <pre className={styles.code}>
                {diff.before.map((line, n) => (
                  <span key={n} className={line.changed ? styles.del : undefined}>
                    {line.text + "\n"}
                  </span>
                ))}
              </pre>
            </div>
            <div>
              <div className={styles.label}>After, checked by you {shortDate(preview.checked)}</div>
              <pre className={styles.code}>
                {diff.after.map((line, n) => (
                  <span key={n} className={line.changed ? styles.add : undefined}>
                    {line.text + "\n"}
                  </span>
                ))}
              </pre>
            </div>
          </div>
          <p className={styles.note}>
            Written: name, public domains, category, the guide's tasks, sources, and the checked date. Never written: message counts, kinds,
            mail dates, addresses, your unsubscribe links, or your flags.
          </p>
          {same && <p className={styles.note}>Your copy already holds this file, so there is nothing to write.</p>}
          {preview.leftOut.length > 0 && (
            <p className={styles.note}>Stays on this computer: {preview.leftOut.join(", ")}. Our guides never cover these.</p>
          )}
        </>
      )}
      <ErrorLine text={error} />
    </ConfirmDialog>
  );
}
