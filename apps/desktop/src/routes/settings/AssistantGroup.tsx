import { commands, unwrap, type AssistantSettings, type FoundModels, type ModelChoice, type ModelOption } from "@freeorbit/plugin-client";
import { Button, ErrorLine, FormRow, GroupBox, Icon, Pill, Progress, Select, Switch, TextField } from "@freeorbit/ui-kit";

import { downloadNote, modelNote, modelPlan, whereLabel, whereNote } from "./assistantNotes.ts";
import { ClaudeGroup } from "./ClaudeGroup.tsx";
import { CloudGroup } from "./CloudGroup.tsx";
import { useAssistantModels } from "./useAssistantModels.ts";
import styles from "./Settings.module.css";

// The Assistant group on app-settings and the app-settings-ai frames. APP-12:
// off on a fresh install, and nothing is looked for while off. APP-13: a
// download only when the user presses it, with the size, memory, and sources
// first. APP-17: the default model and, marked Advanced, where Ollama is.
export function AssistantGroup() {
  const models = useAssistantModels();
  const { settings, found, status, error, running, act, change } = models;

  if (!settings || !status) {
    return error ? (
      <GroupBox title="Assistant" icon="assistant">
        <ErrorLine text={error} />
      </GroupBox>
    ) : null;
  }
  const download = status.download;
  const plan = modelPlan(found, settings, status, models.picked);

  return (
    <>
    <GroupBox title="Assistant" icon="assistant">
      <FormRow
        label="Assistant"
        note={
          settings.on
            ? "Plugins work the same without it. Your progress is not reset."
            : "Plugins work the same without it. When on, Explain and Draft buttons appear next to the things they help with."
        }
      >
        <div className={styles.buttons}>
          <Switch
            label="Assistant"
            checked={settings.on}
            onChange={(on) => void change(() => unwrap(commands.setAssistantOn(on)))}
          />
          <span>{settings.on ? "On" : "Off"}</span>
        </div>
      </FormRow>
      <FormRow label="Where it runs" off={!settings.on} note={whereNote(settings)}>
        <span className={styles.plainValue}>{whereLabel(settings)}</span>
      </FormRow>
      {settings.on && running && download ? (
        <FormRow
          label="Model"
          note={`${download.message}. You can keep using Freeorbit, or close it and the download carries on next time.`}
        >
          <div className={styles.wide}>
            <div className={styles.buttons}>
              <span>{download.size ? `${download.label}, ${download.size}` : download.label}</span>
              <Pill tone="progress">Downloading</Pill>
              <Button size="small" onClick={() => void act(() => unwrap(commands.cancelModelDownload()))}>Cancel</Button>
            </div>
            <Progress className={styles.progress} label="Downloaded so far" value={download.percent} max={100} tone="progress" />
          </div>
        </FormRow>
      ) : (
        <ModelRow
          settings={settings}
          found={found}
          chosen={plan.chosen}
          canRemove={plan.canRemove}
          note={modelNote(found, settings, plan.freed, models.looking)}
          looking={models.looking}
          onLook={models.lookAgain}
          onChoose={models.choose}
          onSetModel={(model) => void change(() => unwrap(commands.setDefaultModel(model)))}
          onRemove={() => void change(() => unwrap(commands.removeModel(plan.chosen)))}
        />
      )}
      {settings.on && !running && status.canDownload && plan.option && (
        <DownloadRow
          option={plan.option}
          options={plan.toFetch}
          onPick={models.setPicked}
          failed={download?.failed === true && download.modelId === plan.option.id}
          onDownload={(id) => void act(() => unwrap(commands.startModelDownload(id)))}
        />
      )}
      {download?.failed && <ErrorLine text={download.message} />}
      {settings.on && (
        <OllamaRow
          settings={settings}
          address={models.address}
          onAddress={models.setAddress}
          onSave={models.saveAddress}
        />
      )}
      <ErrorLine text={error} />
    </GroupBox>
    {settings.on && <ClaudeGroup />}
    {settings.on && <CloudGroup isDefault={settings.cloudHost !== null} onChange={() => void models.load()} />}
    {models.dialog}
    </>
  );
}

/** The Model row: the list and Check again, or a plain line while the assistant is off. */
function ModelRow({
  settings,
  found,
  chosen,
  canRemove,
  note,
  looking,
  onLook,
  onChoose,
  onSetModel,
  onRemove,
}: {
  settings: AssistantSettings;
  found: FoundModels;
  chosen: string;
  canRemove: boolean;
  note: string;
  looking: boolean;
  onLook: () => void;
  onChoose: (choice: ModelChoice | undefined, proceed: () => void) => void;
  onSetModel: (model: string) => void;
  onRemove: () => void;
}) {
  return (
    <FormRow label="Model" off={!settings.on} note={settings.on ? note : "Picked when you turn the assistant on."}>
      {settings.on ? (
        <div className={styles.buttons}>
          {found.choices.length > 0 ? (
            <Select
              label="Model"
              placeholder="Pick a model"
              value={chosen}
              options={found.choices.map((choice) => ({ value: choice.id, label: choice.label }))}
              onChange={(model) =>
                onChoose(found.choices.find((choice) => choice.id === model), () => onSetModel(model))
              }
            />
          ) : (
            <span>None found</span>
          )}
          <Button size="small" disabled={looking} onClick={onLook}>
            Check again
          </Button>
          {canRemove && (
            <Button size="small" variant="danger" onClick={onRemove}>
              Remove
            </Button>
          )}
        </div>
      ) : (
        <span className={styles.plainValue}>None chosen</span>
      )}
    </FormRow>
  );
}

/** The Download row, with the size, memory, and sources shown before anything starts (APP-13). */
function DownloadRow({
  option,
  options,
  failed,
  onPick,
  onDownload,
}: {
  option: ModelOption;
  options: ModelOption[];
  /** The last download of this model failed its check; it was deleted, and this tries again (APP-13.10). */
  failed: boolean;
  onPick: (id: string) => void;
  onDownload: (id: string) => void;
}) {
  return (
    <FormRow label="Download" note={downloadNote(option)}>
      <div className={styles.buttons}>
        <Select
          label="Model to download"
          value={option.id}
          options={options.map((item) => ({ value: item.id, label: `${item.label}, ${item.sizeLabel}` }))}
          onChange={onPick}
        />
        {option.recommended && <Pill tone="accent">Recommended</Pill>}
        <Button size="small" onClick={() => onDownload(option.id)}>
          {failed ? (
            "Try again"
          ) : (
            <>
              <Icon name="download" />
              Download
            </>
          )}
        </Button>
      </div>
    </FormRow>
  );
}

/** Where Ollama is. Saved on Enter or on leaving the field. */
function OllamaRow({
  settings,
  address,
  onAddress,
  onSave,
}: {
  settings: AssistantSettings;
  address: string;
  onAddress: (address: string) => void;
  onSave: () => void;
}) {
  return (
    <FormRow
      label="Ollama address"
      note={
        settings.onThisComputer || settings.cloudHost
          ? "Change this if Ollama runs on another computer."
          : "This is another computer. The app sends it what you ask, only while the assistant is on."
      }
    >
      <div className={styles.buttons}>
        <TextField
          className={styles.address}
          aria-label="Ollama address"
          spellCheck={false}
          value={address}
          onChange={(event) => onAddress(event.target.value)}
          onBlur={onSave}
          onKeyDown={(event) => {
            if (event.key === "Enter") onSave();
          }}
        />
        <Pill>Advanced</Pill>
      </div>
    </FormRow>
  );
}
