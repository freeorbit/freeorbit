import { useNavigate, useParams } from "@tanstack/react-router";
import { useCallback, useEffect, useState, type ReactNode } from "react";

import {
  commands,
  errorText,
  openWebAddress,
  pickFolder,
  unwrap,
  useAction,
  type MoveTarget,
  type AppState,
  type DataFolder,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, FormRow, GroupBox, Icon, PageHeader, SelectableRow, Switch } from "@freeorbit/ui-kit";

import { useAppState } from "../../app/appState.tsx";
import { SUPPORT_LINKS, useSupport } from "../../app/support.tsx";
import { AppearanceSection } from "./AppearanceSection.tsx";
import { LaunchGroup } from "./LaunchGroup.tsx";
import { ToolServerRows } from "./ToolServerRows.tsx";
import { AssistantGroup } from "./AssistantGroup.tsx";
import { BackupDialog, MoveFolderDialog, RestoreDialog } from "../../parts/DataDialogs.tsx";
import type { SaveGroupProps } from "./saveGroup.ts";
import { SECTIONS, sectionOf, settingsLink, type SectionId } from "./sections.ts";
import styles from "./Settings.module.css";
import { SignInsGroup } from "./SignInsGroup.tsx";
import { StorageGroup } from "./StorageGroup.tsx";
import { UpdatesGroup } from "./UpdatesGroup.tsx";

// app-settings and its sections (D-DS-177): a list of sections on the left,
// and one section's groups beside it, each section at #/settings/<id>.
// General holds Read again (APP-01) and Opening the app (APP-11.6); Appearance
// is APP-22, APP-26, and APP-39; Assistant is APP-12 and APP-17, with the tool
// server (APP-32) under Advanced while it is on; Data is APP-18 and APP-21;
// Updates is APP-20; About holds the licence, the links, and APP-19's note.
export function Settings() {
  const { section: id } = useParams({ from: "/shell/settings/$section" });
  const section = sectionOf(id);
  const navigate = useNavigate();

  return (
    <div>
      <PageHeader path={[{ label: "Settings" }, { label: section.label }]} title={section.label} lead={section.lead} />
      <div className={styles.sections}>
        <div role="listbox" aria-label="Settings" className={styles.sectionList}>
          {SECTIONS.map((item) => (
            <SelectableRow
              key={item.id}
              title={item.label}
              leading={<Icon name={item.icon} size="medium" />}
              selected={item.id === section.id}
              onSelect={() => void navigate(settingsLink(item.id))}
            />
          ))}
        </div>
        <div className={styles.form}>
          <SectionPage id={section.id} />
        </div>
      </div>
    </div>
  );
}

function SectionPage({ id }: { id: SectionId }): ReactNode {
  switch (id) {
    case "general":
      return <GeneralSection />;
    case "appearance":
      return <SaveSection>{(props) => <AppearanceSection {...props} />}</SaveSection>;
    case "assistant":
      return <AssistantSection />;
    case "data":
      return <DataSection />;
    case "updates":
      return <UpdatesGroup />;
    case "about":
      return <AboutSection />;
  }
}

/** One change at a time; the new state applies to the whole app at once. */
function SaveSection({ children }: { children: (props: SaveGroupProps) => ReactNode }) {
  const { setState } = useAppState();
  const { busy, error, run } = useAction();
  const save = (action: () => Promise<AppState>) => run(async () => setState(await action()));
  return (
    <>
      {children({ busy, save })}
      <ErrorLine text={error} />
    </>
  );
}

function GeneralSection() {
  const navigate = useNavigate();
  return (
    <>
      <GroupBox title="Privacy" icon="privacy">
        <FormRow label="Privacy promise" note="What Freeorbit does with your data.">
          <Button size="small" onClick={() => void navigate({ to: "/first-run" })}>
            Read again
          </Button>
        </FormRow>
        <FormRow label="First-run setup" note="The look, comfort, and update choices from the first launch.">
          <Button size="small" onClick={() => void navigate({ to: "/setup/again" })}>
            Run setup again
          </Button>
        </FormRow>
      </GroupBox>
      <SaveSection>{(props) => <LaunchGroup {...props} />}</SaveSection>
    </>
  );
}

function AssistantSection() {
  const { state } = useAppState();
  return (
    <>
      <AssistantGroup />
      {state.assistantOn && (
        <GroupBox title="Advanced" icon="tools">
          <ToolServerRows />
        </GroupBox>
      )}
    </>
  );
}

// APP-18 moves the folder and APP-21 is backup and restore.
function DataSection() {
  const [folder, setFolder] = useState<DataFolder | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [dialog, setDialog] = useState<"backup" | "restore" | null>(null);
  const [moveTo, setMoveTo] = useState<{ path: string; target: MoveTarget } | null>(null);
  const [folderError, setFolderError] = useState<string | null>(null);

  const loadFolder = useCallback(() => {
    unwrap(commands.dataFolder())
      .then(setFolder)
      .catch((err: unknown) => setError(errorText(err)));
  }, []);

  useEffect(loadFolder, [loadFolder]);

  async function chooseFolder() {
    const picked = await pickFolder({ title: "Choose a new data folder" });
    if (!picked) return;
    setFolderError(null);
    // APP-18.7: checked before anything is copied.
    unwrap(commands.checkMoveTarget(picked))
      .then((target) => setMoveTo({ path: picked, target }))
      .catch((err: unknown) => setFolderError(errorText(err)));
  }

  return (
    <>
      <StorageGroup
        folder={folder}
        folderError={folderError}
        onChange={() => void chooseFolder()}
        onBackup={() => setDialog("backup")}
        onRestore={() => setDialog("restore")}
      />
      <SignInsGroup />
      <ErrorLine text={error} />
      {dialog === "backup" && (
        <BackupDialog
          onDone={() => {
            setDialog(null);
            loadFolder();
          }}
          onCancel={() => setDialog(null)}
        />
      )}
      {dialog === "restore" && <RestoreDialog onCancel={() => setDialog(null)} />}
      {folder && moveTo && (
        <MoveFolderDialog
          from={folder.path}
          to={moveTo.path}
          freeorbit={moveTo.target === "freeorbit"}
          usedLabel={folder.usedLabel}
          onCancel={() => setMoveTo(null)}
        />
      )}
    </>
  );
}

const REPO = "https://github.com/freeorbit/freeorbit";

/**
 * app-settings-about-support and app-settings-about-given (APP-47): where to
 * give, Ask once a year, and I already gave, which ends the yearly card.
 */
function SupportGroup() {
  const { state, change, busy, error, loadError, retry } = useSupport();
  return (
    <GroupBox title="Support" icon="support">
      <FormRow label="Give" note="Free, with no ads and no investors. Nothing is locked for anyone who does not give.">
        <div className={styles.buttons}>
          {SUPPORT_LINKS.map((link) => (
            <Button key={link.name} size="small" onClick={() => void openWebAddress(link.href)}>
              {link.name}
              <Icon name="external" />
            </Button>
          ))}
        </div>
      </FormRow>
      {state?.given ? (
        <>
          <FormRow label="Thank you">
            <span className={styles.plainValue}>You said you gave. Freeorbit will not ask again.</span>
          </FormRow>
          <FormRow label="">
            <Button variant="text" size="small" disabled={busy} onClick={() => change(() => commands.setSupportGiven(false))}>
              Undo
            </Button>
          </FormRow>
        </>
      ) : (
        <>
          <FormRow label="Ask once a year" note="A quiet card in the sidebar, at most once a year. Decided on this computer.">
            <Switch
              label="Ask once a year"
              checked={state?.noticeOn ?? true}
              disabled={!state || busy}
              showState
              onChange={(on) => change(() => commands.setSupportAskYearly(on))}
            />
          </FormRow>
          <FormRow label="" note="Freeorbit will not ask again.">
            <Button variant="text" size="small" disabled={!state || busy} onClick={() => change(() => commands.setSupportGiven(true))}>
              I already gave
            </Button>
          </FormRow>
        </>
      )}
      <ErrorLine text={error ?? loadError} />
      {loadError && !state && (
        <FormRow label="">
          <Button size="small" onClick={retry}>
            Try again
          </Button>
        </FormRow>
      )}
    </GroupBox>
  );
}

/** Freeorbit itself: its licence, where to find out more, and Support (APP-47). */
function AboutSection() {
  const link = (label: string, address: string) => (
    <Button size="small" onClick={() => void openWebAddress(address)}>
      {label}
      <Icon name="external" />
    </Button>
  );
  return (
    <>
      <GroupBox title="Freeorbit" icon="info">
        <FormRow label="Licence" note="Free software: you may use, study, share, and change it.">
          <div className={styles.buttons}>
            <span className={styles.plainValue}>GNU GPL 3.0 or later</span>
            {link("Read it", `${REPO}/blob/main/COPYING.md`)}
          </div>
        </FormRow>
        <FormRow label="Find out more" note="Each opens in your browser.">
          <div className={styles.buttons}>
            {link("freeorbit.org", "https://freeorbit.org")}
            {link("Source code", REPO)}
            {link("Report a problem", `${REPO}/issues/new/choose`)}
          </div>
        </FormRow>
      </GroupBox>
      <SupportGroup />
      {/* APP-19: the app's own advanced settings, none yet. */}
      <GroupBox title="Advanced" icon="tools">
        <p className={styles.empty}>
          No advanced settings yet. The app's own technical settings will go here. A plugin shows its advanced options
          where they belong, marked Advanced.
        </p>
      </GroupBox>
    </>
  );
}
