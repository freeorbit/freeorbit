import { useEffect, useState } from "react";

import { appWindow, commands, unwrap, type Accent, type AppState, type Appearance, type Look, type LookName } from "@freeorbit/plugin-client";
import { Button, FormRow, GroupBox, OptionCard, Segmented, Switch } from "@freeorbit/ui-kit";

import { useAppState } from "../../app/appState.tsx";
import { hasSchemes, panelsNote, titleBarNote } from "../../app/lookRules.ts";
import type { SaveGroupProps } from "./saveGroup.ts";
import breezePicture from "./looks/breeze.svg";
import freeorbitPicture from "./looks/freeorbit.svg";
import styles from "./Settings.module.css";

const ACCENTS: { id: Accent; label: string }[] = [
  { id: "blue", label: "Blue" },
  { id: "sage", label: "Sage" },
  { id: "violet", label: "Violet" },
  { id: "amber", label: "Amber" },
];

/** The built-in looks (APP-39), Freeorbit first as a new install's. */
const LOOKS: { id: LookName; label: string; detail: string; picture: string }[] = [
  { id: "freeorbit", label: "Freeorbit", detail: "The app's own: a calm night sky.", picture: freeorbitPicture },
  { id: "breeze", label: "Breeze", detail: "In the style of KDE Plasma.", picture: breezePicture },
];

/** Which of the section's groups a row of choices sits in (D-DS-177). */
type LookGroup = "colour" | "text";

/** The APP-26 rows: each choice, its label, and its options in order. Scheme
 *  shows only on Breeze, since Freeorbit has one scheme (D-DS-165). */
const LOOK_ROWS: {
  key: Exclude<keyof Look, "name" | "motion">;
  group: LookGroup;
  label: string;
  note?: string;
  options: { value: string; label: string }[];
}[] = [
  {
    key: "scheme",
    group: "colour",
    label: "Scheme",
    note: "The greys behind everything. Sage tints them green.",
    options: [
      { value: "breeze", label: "Breeze" },
      { value: "sage", label: "Sage" },
    ],
  },
  {
    key: "density",
    group: "text",
    label: "Density",
    note: "Compact fits more rows on a screen.",
    options: [
      { value: "comfortable", label: "Comfortable" },
      { value: "compact", label: "Compact" },
    ],
  },
  {
    key: "font",
    group: "text",
    label: "Font",
    note: "Noto Sans comes with the app. The system font is your desktop's.",
    options: [
      { value: "noto", label: "Noto Sans" },
      { value: "system", label: "System font" },
    ],
  },
  {
    key: "textSize",
    group: "text",
    label: "Text size",
    options: [
      { value: "small", label: "Small" },
      { value: "normal", label: "Normal" },
      { value: "large", label: "Large" },
    ],
  },
  {
    key: "corners",
    group: "text",
    label: "Corners",
    options: [
      { value: "square", label: "Square" },
      { value: "own", label: "The look's own" },
      { value: "round", label: "Round" },
    ],
  },
];

// The rows below are shared with the first-run setup (APP-46), so a choice
// there is the same setting as here.

/** Save a theme and accent, or one look choice, through a page's one `save` (MOD-386). */
export function useLookSave(save: (action: () => Promise<AppState>) => Promise<unknown>) {
  const { state } = useAppState();
  return {
    choose: (appearance: Appearance, accent: Accent) => void save(() => unwrap(commands.setAppearance(appearance, accent))),
    setLook: (key: keyof Look, value: string) => void save(() => unwrap(commands.setLook({ ...state.look, [key]: value } as Look))),
  };
}

/** The Look row: a card for each built-in look, with its picture (APP-39). */
export function LookPicker({
  look,
  busy,
  onPick,
  note = "How every piece is drawn. Nothing on a screen moves.",
}: {
  look: LookName;
  busy: boolean;
  onPick: (value: string) => void;
  note?: string;
}) {
  return (
    <FormRow label="Look" note={note}>
      <div className={styles.looks} role="radiogroup" aria-label="Look">
        {LOOKS.map((item) => (
          <OptionCard
            key={item.id}
            name="look"
            value={item.id}
            checked={look === item.id}
            disabled={busy}
            title={item.label}
            onPick={onPick}
          >
            <img className={styles.lookPicture} src={item.picture} alt="" width={120} height={76} />
            <span className={styles.lookDetail}>{item.detail}</span>
          </OptionCard>
        ))}
      </div>
    </FormRow>
  );
}

/** Light or Dark (APP-22). */
export function ThemeRow({ busy, onChoose }: { busy: boolean; onChoose: (appearance: Appearance, accent: Accent) => void }) {
  const { state } = useAppState();
  return (
    <FormRow label="Theme" note="The app and every plugin use it.">
      <Segmented
        label="Theme"
        options={[
          { value: "light", label: "Light" },
          { value: "dark", label: "Dark" },
        ]}
        value={state.appearance}
        disabled={busy}
        onChange={(value) => onChoose(value as Appearance, state.accent)}
      />
    </FormRow>
  );
}

/** One accent from the built-in set, named beside the swatches (APP-22). */
export function AccentRow({ busy, onChoose }: { busy: boolean; onChoose: (appearance: Appearance, accent: Accent) => void }) {
  const { state } = useAppState();
  const accentName = ACCENTS.find((item) => item.id === state.accent)?.label ?? "Amber";
  return (
    <FormRow label="Accent" note="The main button and the selected item.">
      <div className={styles.swatches} role="radiogroup" aria-label="Accent">
        {ACCENTS.map((item) => (
          <button
            key={item.id}
            type="button"
            role="radio"
            aria-checked={state.accent === item.id}
            aria-label={item.label}
            className={styles.swatch}
            disabled={busy}
            onClick={() => onChoose(state.appearance, item.id)}
          >
            <span className={styles.dot} data-swatch={item.id} />
          </button>
        ))}
        <span className={styles.accentName}>{accentName}</span>
      </div>
    </FormRow>
  );
}

/** One APP-26 choice, such as density or text size, as a segmented row. */
export function LookChoiceRow({
  choice,
  busy,
  onChange,
}: {
  choice: "density" | "textSize";
  busy: boolean;
  onChange: (key: keyof Look, value: string) => void;
}) {
  const { state } = useAppState();
  const item = LOOK_ROWS.find((row) => row.key === choice)!;
  return (
    <FormRow label={item.label} note={item.note}>
      <Segmented
        label={item.label}
        options={item.options}
        value={state.look[item.key]}
        disabled={busy}
        onChange={(value) => onChange(item.key, value)}
      />
    </FormRow>
  );
}

/** The Reduce motion row: on while motion is reduced, by the user or the system they follow. */
export function MotionRow({
  motion,
  reduced,
  busy,
  onChange,
}: {
  motion: Look["motion"];
  reduced: boolean;
  busy: boolean;
  onChange: (on: boolean) => void;
}) {
  const note =
    motion === "system" ? "Follows your system until you change it." : "Nothing slides, rises, or draws itself. Progress still shows.";
  return (
    <FormRow label="Reduce motion" note={note}>
      <Switch label="Reduce motion" checked={reduced} disabled={busy} showState onChange={onChange} />
    </FormRow>
  );
}

/**
 * How the window was framed at launch, and whether the system always frames
 * it here, as on macOS (D-DS-220). `framed` is null until the window has said.
 */
export type Frame = { framed: boolean | null; fixed: boolean };

/** Reads, once a page, how the window was framed at launch and whether the
 *  system fixes the frame here; a failed read counts as not known, not fixed. */
export function useFrame(): Frame {
  const [frame, setFrame] = useState<Frame>({ framed: null, fixed: false });
  useEffect(() => {
    let live = true;
    Promise.all([appWindow.framed(), appWindow.titleBarFixed()])
      .then(([framed, fixed]) => live && setFrame({ framed, fixed }))
      .catch(() => live && setFrame({ framed: null, fixed: false }));
    return () => {
      live = false;
    };
  }, []);
  return frame;
}

/**
 * Use the system title bar (APP-39.14). The window keeps the frame it opened
 * with, so a change waits for the next launch, and Restart now applies it
 * (D-DS-176). The setup offers the restart once it is finished instead (APP-46).
 * Where the system always draws the frame, the row is not shown (APP-39.15).
 * The page reads `frame` once, with `useFrame`, and passes it in (MOD-430).
 */
export function TitleBarRow({
  titleBar,
  frame,
  busy,
  onChange,
  restart = true,
}: {
  titleBar: Look["titleBar"];
  frame: Frame;
  busy: boolean;
  onChange: (on: boolean) => void;
  restart?: boolean;
}) {
  const { fixed } = frame;
  const { waiting, note } = titleBarNote(titleBar, frame.framed, fixed);
  if (fixed) return null;
  return (
    <FormRow label="Use the system title bar" note={note}>
      <Switch label="Use the system title bar" checked={titleBar === "system"} disabled={busy} showState onChange={onChange} />
      {waiting && restart && (
        <Button size="small" disabled={busy} onClick={() => void commands.restartApp()}>
          Restart now
        </Button>
      )}
    </FormRow>
  );
}

/** The Solid panels row (APP-26.15): the look's sky and glass off. It stays on
 *  a look with no glass, whose note says so (D-DS-214). Settings' own: the
 *  setup does not offer it (D-APP-167). */
function PanelsRow({
  look,
  panels,
  busy,
  onChange,
}: {
  look: LookName;
  panels: Look["panels"];
  busy: boolean;
  onChange: (on: boolean) => void;
}) {
  return (
    <FormRow label="Solid panels" note={panelsNote(look)}>
      <Switch label="Solid panels" checked={panels === "solid"} disabled={busy} showState onChange={onChange} />
    </FormRow>
  );
}

// The Appearance section's groups on app-settings-appearance and app-settings-custom.
// APP-22 is Light or Dark and one accent, and APP-26 the rest of the look, each
// applied at once; APP-39 is the look and the title bar.
export function AppearanceSection({ busy, save }: SaveGroupProps) {
  const { state, reducedMotion: reduced } = useAppState();
  const frame = useFrame();

  const { choose, setLook } = useLookSave(save);

  const row = (item: (typeof LOOK_ROWS)[number]) =>
    item.key === "scheme" && !hasSchemes(state.look.name) ? (
      <FormRow key={item.key} label={item.label} note="Nebula is the Freeorbit look's one scheme.">
        <span className={styles.oneScheme}>Nebula</span>
      </FormRow>
    ) : (
      <FormRow key={item.key} label={item.label} note={item.note}>
        <Segmented
          label={item.label}
          options={item.options}
          value={state.look[item.key]}
          disabled={busy}
          onChange={(value) => setLook(item.key, value)}
        />
      </FormRow>
    );

  // Three groups on the Appearance page, every row in view (D-DS-177).
  return (
    <>
      <GroupBox title="Look and colour" icon="palette">
        <LookPicker look={state.look.name} busy={busy} onPick={(value) => setLook("name", value)} />
        <ThemeRow busy={busy} onChoose={choose} />
        <AccentRow busy={busy} onChoose={choose} />
        {LOOK_ROWS.filter((item) => item.group === "colour").map(row)}
        <PanelsRow
          look={state.look.name}
          panels={state.look.panels}
          busy={busy}
          onChange={(on) => setLook("panels", on ? "solid" : "glass")}
        />
      </GroupBox>
      <GroupBox title="Text and layout">{LOOK_ROWS.filter((item) => item.group === "text").map(row)}</GroupBox>
      <GroupBox title="Window and motion">
        <MotionRow
          motion={state.look.motion}
          reduced={reduced}
          busy={busy}
          onChange={(on) => setLook("motion", on ? "reduce" : "full")}
        />
        <TitleBarRow titleBar={state.look.titleBar} frame={frame} busy={busy} onChange={(on) => setLook("titleBar", on ? "system" : "own")} />
      </GroupBox>
      <FormRow label="" note="Puts every appearance choice back, theme and accent too.">
        <Button size="small" disabled={busy} onClick={() => void save(() => unwrap(commands.resetAppearance()))}>
          Reset to defaults
        </Button>
      </FormRow>
    </>
  );
}
