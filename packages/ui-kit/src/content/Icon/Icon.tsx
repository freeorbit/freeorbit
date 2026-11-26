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
  History,
  Hourglass,
  Info,
  LayoutGrid,
  Lightbulb,
  ListChecks,
  LoaderCircle,
  Mail,
  MailMinus,
  MailPen,
  MailPlus,
  MailSearch,
  MailX,
  Palette,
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
  Sparkles,
  Trash2,
  User,
  UserPlus,
  Users,
  UserX,
  Wrench,
  X,
  type LucideIcon,
} from "lucide-react";

import { Tooltip } from "../Tooltip/Tooltip.tsx";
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
  clear: X,
  company: Building2,
  contacts: Contact,
  copy: Copy,
  dataRequests: SatelliteDish,
  deadline: Hourglass,
  delete: Trash2,
  done: CircleCheck,
  download: Download,
  edit: Pencil,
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
  sourceList: BadgeCheck,
  sourceMail: MailSearch,
  sourceYou: User,
  storage: HardDrive,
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

/** Each size's default; the look's `--icon-size-*` tokens set what is drawn (docs/design/looks/breeze.md). */
const SIZES = { small: 16, medium: 18, large: 22 } as const;

/** What a mark's color says, from the status colors (D-DS-153); `accent` is Suggested's alone (D-DS-159). */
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
}: {
  name: IconName;
  size?: keyof typeof SIZES;
  tone?: IconTone;
  label?: string;
}) {
  const Glyph = ICONS[name];
  const className = tone ? `${styles.icon} ${styles[size]} ${styles[tone]}` : `${styles.icon} ${styles[size]}`;
  const glyph = <Glyph size={SIZES[size]} aria-hidden focusable={false} className={className} />;
  if (!label) return glyph;
  return (
    <Tooltip text={label} describes={false}>
      <span role="img" aria-label={label} className={styles.mark}>
        {glyph}
      </span>
    </Tooltip>
  );
}
