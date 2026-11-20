import { commands, unwrap, type Accent, type AppState, type Appearance, type Look } from "@freeorbit/plugin-client";
import { Button, FormRow, GroupBox, Segmented as SharedSegmented } from "@freeorbit/ui-kit";

import { useAppState } from "../../app/appState.tsx";
import styles from "./Settings.module.css";

const ACCENTS: { id: Accent; label: string }[] = [
  { id: "blue", label: "Blue" },
  { id: "sage", label: "Sage" },
  { id: "violet", label: "Violet" },
  { id: "amber", label: "Amber" },
];

/** The APP-26 rows: each choice, its label, and its options in order. */
const LOOK_ROWS: {
  key: keyof Look;
  label: string;
  note?: string;
  options: { id: string; label: string }[];
}[] = [
  {
    key: "scheme",
    label: "Scheme",
    note: "The greys behind everything. Sage tints them green.",
    options: [
      { id: "breeze", label: "Breeze" },
      { id: "sage", label: "Sage" },
    ],
  },
  {
    key: "density",
    label: "Density",
    note: "Compact fits more rows on a screen.",
    options: [
      { id: "comfortable", label: "Comfortable" },
      { id: "compact", label: "Compact" },
    ],
  },
  {
    key: "font",
    label: "Font",
    note: "Noto Sans comes with the app. The system font is your desktop's.",
    options: [
      { id: "noto", label: "Noto Sans" },
      { id: "system", label: "System font" },
    ],
  },
  {
    key: "textSize",
    label: "Text size",
    options: [
      { id: "small", label: "Small" },
      { id: "normal", label: "Normal" },
      { id: "large", label: "Large" },
    ],
  },
  {
    key: "corners",
    label: "Corners",
    options: [
      { id: "square", label: "Square" },
      { id: "breeze", label: "Breeze" },
      { id: "round", label: "Round" },
    ],
  },
];

type Props = { busy: boolean; save: (action: () => Promise<AppState>) => Promise<boolean> };

// The Appearance group on app-settings and app-settings-custom. APP-22 is Light
// or Dark and one accent, and APP-26 the rest of the look, each applied at once.
export function AppearanceGroup({ busy, save }: Props) {
  const { state } = useAppState();

  const choose = (appearance: Appearance, accent: Accent) =>
    void save(() => unwrap(commands.setAppearance(appearance, accent)));
  const setLook = (key: keyof Look, value: string) =>
    void save(() => unwrap(commands.setLook({ ...state.look, [key]: value } as Look)));

  const accentName = ACCENTS.find((item) => item.id === state.accent)?.label ?? "Blue";

  return (
    <GroupBox title="Appearance" icon="palette">
      <FormRow label="Theme" note="The app and every plugin use it.">
        <Segmented
          label="Theme"
          options={[
            { id: "light", label: "Light" },
            { id: "dark", label: "Dark" },
          ]}
          value={state.appearance}
          busy={busy}
          onChoose={(id) => choose(id as Appearance, state.accent)}
        />
      </FormRow>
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
              onClick={() => choose(state.appearance, item.id)}
            >
              <span className={styles.dot} data-swatch={item.id} />
            </button>
          ))}
          <span className={styles.accentName}>{accentName}</span>
        </div>
      </FormRow>
      {LOOK_ROWS.map((row) => (
        <FormRow key={row.key} label={row.label} note={row.note}>
          <Segmented
            label={row.label}
            options={row.options}
            value={state.look[row.key]}
            busy={busy}
            onChoose={(id) => setLook(row.key, id)}
          />
        </FormRow>
      ))}
      <FormRow label="" note="Puts every appearance choice back, theme and accent too.">
        <Button size="small" disabled={busy} onClick={() => void save(() => unwrap(commands.resetAppearance()))}>
          Reset to defaults
        </Button>
      </FormRow>
    </GroupBox>
  );
}

/** A row of buttons for one choice, as a Breeze segmented button. The words say which is chosen. */
function Segmented({
  label,
  options,
  value,
  busy,
  onChoose,
}: {
  label: string;
  options: { id: string; label: string }[];
  value: string;
  busy: boolean;
  onChoose: (id: string) => void;
}) {
  return (
    <SharedSegmented
      label={label}
      options={options.map((option) => ({ value: option.id, label: option.label }))}
      value={value}
      disabled={busy}
      onChange={onChoose}
    />
  );
}
