import {
  Activity,
  Archive,
  ArrowRightLeft,
  ArrowUpDown,
  BadgeCheck,
  BookAlert,
  BookCheck,
  BookDashed,
  BookSearch,
  BookUser,
  Building2,
  Calendar,
  ChevronDown,
  ChevronRight,
  CircleAlert,
  CircleCheck,
  CircleDashed,
  CircleDot,
  CirclePause,
  CircleSlash,
  ClipboardList,
  Clock,
  Contact,
  Copy,
  DatabaseBackup,
  Eraser,
  Download,
  ExternalLink,
  Eye,
  FileDown,
  FileInput,
  FileText,
  FileX,
  Filter,
  Flag,
  Folder,
  Forward,
  Gauge,
  Globe,
  HardDrive,
  Heart,
  History,
  KeyRound,
  Hourglass,
  Info,
  LayoutGrid,
  Lightbulb,
  ListChecks,
  LoaderCircle,
  Lock,
  Mail,
  MailMinus,
  MailPen,
  MailPlus,
  MailSearch,
  MailX,
  Palette,
  PanelLeftClose,
  PanelLeftOpen,
  Pause,
  Pencil,
  Play,
  Plus,
  Printer,
  RefreshCw,
  RotateCw,
  SatelliteDish,
  Scale,
  Search,
  Send,
  Server,
  Settings,
  ShieldCheck,
  ShieldPlus,
  Sparkles,
  Star,
  Trash2,
  User,
  UserPlus,
  Users,
  UserX,
  Wrench,
  X,
  type LucideIcon,
} from "lucide-react";

import { createElement, type ReactNode } from "react";

import { Tooltip } from "../Tooltip/Tooltip.tsx";
import { FREEORBIT_GLYPHS, WINDOW_GLYPHS, type GlyphShape, type WindowGlyphName } from "./freeorbitGlyphs.ts";
import styles from "./Icon.module.css";

/**
 * Every icon the app draws, by what it stands for. One concept has one icon
 * everywhere (docs/design/design-system.md, "Icons"), so pages name the
 * concept and never import Lucide themselves.
 */
const ICONS = {
  accounts: Users,
  activity: Activity,
  add: Plus,
  archive: Archive,
  assistant: Sparkles,
  backup: DatabaseBackup,
  calendar: Calendar,
  catalog: LayoutGrid,
  checkCopy: ListChecks,
  collapse: PanelLeftClose,
  clear: X,
  cleanUp: Eraser,
  company: Building2,
  contacts: Contact,
  copy: Copy,
  dataRequests: SatelliteDish,
  deadline: Hourglass,
  delete: Trash2,
  done: CircleCheck,
  download: Download,
  edit: Pencil,
  expand: PanelLeftOpen,
  expanded: ChevronDown,
  export: FileDown,
  external: ExternalLink,
  failed: CircleAlert,
  filters: Filter,
  finish: Flag,
  folder: Folder,
  followUp: Send,
  forward: Forward,
  guideFlagged: BookAlert,
  guideFound: BookSearch,
  guideNone: BookDashed,
  guideOurs: BookCheck,
  guideYours: BookUser,
  history: History,
  info: Info,
  law: Scale,
  mail: Mail,
  mailDraft: MailPlus,
  move: ArrowRightLeft,
  next: ChevronRight,
  none: CircleDashed,
  palette: Palette,
  pause: Pause,
  paused: CirclePause,
  passwords: KeyRound,
  play: Play,
  prepare: ClipboardList,
  print: Printer,
  privacy: ShieldCheck,
  progress: CircleDot,
  provider: Server,
  reorder: ArrowUpDown,
  request: FileText,
  requestCopy: FileInput,
  requestDelete: FileX,
  residence: Globe,
  retire: MailX,
  retry: RotateCw,
  running: LoaderCircle,
  search: Search,
  settings: Settings,
  setup: UserPlus,
  size: Gauge,
  skipped: CircleSlash,
  star: Star,
  sourceList: BadgeCheck,
  sourceMail: MailSearch,
  sourceYou: User,
  signIns: Lock,
  storage: HardDrive,
  strengthen: ShieldPlus,
  support: Heart,
  suggested: Lightbulb,
  taskChangeEmail: MailPen,
  taskDeleteAccount: UserX,
  taskUnsubscribe: MailMinus,
  tools: Wrench,
  update: RefreshCw,
  waiting: Clock,
  watch: Eye,
} satisfies Record<string, LucideIcon>;

export type IconName = keyof typeof ICONS;

/** Every concept, for the gallery's sample of them all (MOD-331). */
export const ICON_NAMES = Object.keys(ICONS) as IconName[];

/** The Freeorbit look's own glyphs, by concept (D-DS-174). */
const OWN: Partial<Record<IconName, readonly GlyphShape[]>> = FREEORBIT_GLYPHS;

/** Each size's default; the look's `--icon-size-*` tokens set what is drawn (docs/design/looks/breeze.md). */
const SIZES = { small: 16, medium: 18, large: 22 } as const;

/** What a mark's color says, from the status colors (D-DS-153); `accent` is Suggested's (D-DS-159) and Support's (APP-47). */
export type IconTone = "done" | "waiting" | "failed" | "muted" | "accent";

/**
 * A Lucide line icon in the current text color, or in a tone that says what a
 * mark means. Without a label it is decoration, so screen readers skip it.
 *
 * With a label it is a mark that stands alone on a list row (D-DS-150): the
 * label is its name, read aloud with the row, and shows as a tooltip on hover.
 * It takes no focus, so a row keeps one tab stop (D-DS-161).
 */
export function Icon({
  name,
  size = "small",
  tone,
  label,
  turning = false,
}: {
  name: IconName;
  size?: keyof typeof SIZES;
  tone?: IconTone;
  label?: string;
  /** Turns, as a busy button's mark does, while something runs (D-DS-184); still under Reduce motion. */
  turning?: boolean;
}) {
  const Glyph = ICONS[name];
  const base = tone ? `${styles.icon} ${styles[size]} ${styles[tone]}` : `${styles.icon} ${styles[size]}`;
  const className = turning ? `${base} ${styles.turning}` : base;
  const own = OWN[name];
  const lucide = <Glyph size={SIZES[size]} aria-hidden focusable={false} className={own ? `${className} ${styles.standard}` : className} />;
  // A look with its own glyph for the concept shows it in Lucide's place (D-DS-169, D-DS-174).
  const glyph = own ? (
    <>
      {lucide}
      <DrawnGlyph shapes={own} size={SIZES[size]} className={`${className} ${styles.own}${name === "assistant" && !tone ? ` ${styles.star}` : ""}`} />
    </>
  ) : (
    lucide
  );
  if (!label) return glyph;
  return (
    <Tooltip text={label} describes={false}>
      <span role="img" aria-label={label} className={styles.mark}>
        {glyph}
      </span>
    </Tooltip>
  );
}

/** SVG's attribute names as React's: stroke-width is strokeWidth. */
const reactName = (attr: string) => attr.replace(/-([a-z])/g, (_, c: string) => c.toUpperCase());

function shapes(list: readonly GlyphShape[]): ReactNode[] {
  return list.map(([tag, attrs, children], i) => {
    const props: Record<string, string | number> = { key: i };
    for (const [k, v] of Object.entries(attrs)) props[reactName(k)] = v;
    return createElement(tag, props, children ? shapes(children) : undefined);
  });
}

/**
 * One of the window's own buttons' glyphs (D-DS-173), drawn both ways with the
 * same swap as a concept's own glyph: the look's `--icon-own` and
 * `--icon-standard` show Freeorbit's or Breeze's. Small, in the current color.
 */
export function WindowGlyph({ name }: { name: WindowGlyphName }) {
  const className = `${styles.icon} ${styles.small}`;
  return (
    <>
      <DrawnGlyph shapes={WINDOW_GLYPHS[name].standard} size={SIZES.small} className={`${className} ${styles.standard}`} />
      <DrawnGlyph shapes={WINDOW_GLYPHS[name].own} size={SIZES.small} className={`${className} ${styles.own}`} />
    </>
  );
}

/** A glyph drawn as Lucide draws: 24px grid, round ends, the current color. Capture skips it (data-own-glyph). */
function DrawnGlyph({ shapes: list, size, className }: { shapes: readonly GlyphShape[]; size: number; className: string }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
      focusable={false}
      className={className}
      data-own-glyph=""
    >
      {shapes(list)}
    </svg>
  );
}
