import {
  Activity,
  Archive,
  ArrowRightLeft,
  ArrowUpDown,
  Calendar,
  ChevronDown,
  ChevronRight,
  CircleAlert,
  CircleCheck,
  CircleDashed,
  CircleDot,
  CircleSlash,
  ClipboardList,
  Clock,
  Contact,
  Download,
  ExternalLink,
  Eye,
  Filter,
  Flag,
  Folder,
  Forward,
  Gauge,
  HardDrive,
  Info,
  LayoutGrid,
  ListChecks,
  LoaderCircle,
  Mail,
  MailX,
  Palette,
  Pause,
  Pencil,
  Play,
  Plus,
  RefreshCw,
  RotateCw,
  Server,
  Settings,
  ShieldCheck,
  Sparkles,
  Trash2,
  UserPlus,
  Users,
  Wrench,
  type LucideIcon,
  Search,
} from "lucide-react";

import styles from "./Icon.module.css";

/**
 * Every icon the app draws, by what it stands for. One concept has one icon
 * everywhere (docs/design/design-system.md, "Icons"), so pages name the
 * concept and never import Lucide themselves.
 */
const ICONS = {
  activity: Activity,
  archive: Archive,
  assistant: Sparkles,
  backup: Archive,
  calendar: Calendar,
  catalog: LayoutGrid,
  checkCopy: ListChecks,
  contacts: Contact,
  delete: Trash2,
  done: CircleCheck,
  download: Download,
  edit: Pencil,
  expanded: ChevronDown,
  external: ExternalLink,
  failed: CircleAlert,
  filters: Filter,
  finish: Flag,
  folder: Folder,
  forward: Forward,
  info: Info,
  mail: Mail,
  move: ArrowRightLeft,
  next: ChevronRight,
  none: CircleDashed,
  palette: Palette,
  pause: Pause,
  play: Play,
  prepare: ClipboardList,
  privacy: ShieldCheck,
  progress: CircleDot,
  provider: Server,
  add: Plus,
  reorder: ArrowUpDown,
  retire: MailX,
  retry: RotateCw,
  running: LoaderCircle,
  search: Search,
  settings: Settings,
  setup: UserPlus,
  size: Gauge,
  skipped: CircleSlash,
  storage: HardDrive,
  takeout: Archive,
  tools: Wrench,
  update: RefreshCw,
  accounts: Users,
  waiting: Clock,
  watch: Eye,
} satisfies Record<string, LucideIcon>;

export type IconName = keyof typeof ICONS;

/** Sizes from design-system.md: 16 inline and in rows, 18 in buttons, 22 in the sidebar. */
const SIZES = { small: 16, medium: 18, large: 22 } as const;

/** A Lucide line icon in the current text color. It is decoration, so screen readers skip it. */
export function Icon({ name, size = "small" }: { name: IconName; size?: keyof typeof SIZES }) {
  const Glyph = ICONS[name];
  return <Glyph size={SIZES[size]} strokeWidth={1.75} aria-hidden focusable={false} className={styles.icon} />;
}
