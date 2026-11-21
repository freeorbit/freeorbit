import { useEffect, useState } from "react";

import { unwrap, useAction } from "@freeorbit/plugin-client";
import { commands, type ShipDialog as Loaded } from "@freeorbit/plugin-client/dev-bindings";
import { Button, ConfirmDialog, ErrorLine, Pill } from "@freeorbit/ui-kit";

import { chooseRepo, ChooseRepoPrompt } from "./ChooseRepo.tsx";
import { ShipFile } from "./ShipFile.tsx";
import styles from "./Ship.module.css";

// gm-guides-ship. Add to shipped catalog, in a developer build only (GM-41,
// D-GM-134): the service's file in the repository copy, now and after. This
// module is loaded only behind __DEV_CATALOG__, so an everyday bundle has none
// of it (D-GM-136).
//
// With `task`, it is on my own guide and shows only when that guide was saved
// from a side-panel proposal and still has a source (GM-41.19, D-GM-162).
export default function ShipButton({ organization, name, task }: { organization: string; name: string; task?: string }) {
  const [open, setOpen] = useState(false);
  const [offered, setOffered] = useState(task === undefined);
  useEffect(() => {
    if (task === undefined) return;
    let live = true;
    void unwrap(commands.uplinkShipPanelTasks(organization))
      .then((tasks) => live && setOffered(tasks.includes(task)))
      .catch(() => live && setOffered(false));
    return () => {
      live = false;
    };
  }, [organization, task]);
  if (!offered) return null;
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
  const onChoose = () =>
    void run(() => chooseRepo(async (path) => setLoaded(await unwrap(commands.uplinkShipChooseRepo(organization, path)))));
  const preview = loaded?.preview ?? null;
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
      extra={loaded?.repo ? { label: "Change folder", onClick: onChoose } : undefined}
      onConfirm={() =>
        void run(async () => {
          if (!preview) return;
          const [done] = await unwrap(commands.uplinkShipWrite([{ organization, before: preview.before }]));
          if (done?.problem) throw new Error(done.problem);
          setWritten(done?.fileName ?? preview.fileName);
        })
      }
      onCancel={onClose}
    >
      {loaded && !loaded.repo && <ChooseRepoPrompt why="The file is written into its services folder." busy={busy} onChoose={onChoose} />}
      {preview && (
        <>
          <p className={styles.secondary}>
            Writes <strong>{preview.path}</strong> in your repository copy at {loaded?.repo}. Nothing is committed: land it on a branch by pull
            request.
          </p>
          <ShipFile preview={preview} />
          {same && <p className={styles.note}>Your copy already holds this file, so there is nothing to write.</p>}
        </>
      )}
      <ErrorLine text={error} />
    </ConfirmDialog>
  );
}
