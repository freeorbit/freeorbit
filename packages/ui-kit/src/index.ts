// Shared React pieces from docs/design/design-system.md ("Pieces"). A piece is
// added with the stories that first use it, or just before, as Placeholder was
// (D-DS-067). Import "@freeorbit/ui-kit/tokens.css" once, in the shell entry.
/// <reference path="./css.d.ts" />
export { Button, Choices, type ButtonProps, type ButtonSize, type ButtonVariant } from "./controls/Button/Button.tsx";
export { ConfirmDialog, DialogInPlace } from "./feedback/ConfirmDialog/ConfirmDialog.tsx";
export { ConsequenceList } from "./feedback/ConsequenceList/ConsequenceList.tsx";
export { ErrorLine } from "./feedback/ErrorLine/ErrorLine.tsx";
export { Placeholder, type PlaceholderProps, type PlaceholderState } from "./feedback/Placeholder/Placeholder.tsx";
export { LoadFailed, type LoadFailedProps } from "./feedback/Placeholder/LoadFailed.tsx";
export { RefusedLine, type RefusedLineProps } from "./feedback/RefusedLine/RefusedLine.tsx";
export { Tooltip } from "./content/Tooltip/Tooltip.tsx";
export { Table, TableGap, TableRow, TableTick } from "./content/Table/Table.tsx";
export { linkClass, type LinkTone, TextLink } from "./content/Link/Link.tsx";
export { counted, grouped } from "./text/format.ts";
export {
  Guide,
  GuideNote,
  GuideSources,
  guideHolds,
  type GuideBodyItem,
  type GuideLinkItem,
  type GuideNoteProps,
  type GuideProps,
  type GuideSectionItem,
  type GuideSourcesProps,
} from "./content/Guide/Guide.tsx";
export { guideLinkOpens } from "./content/Guide/guideLink.ts";
export { InfoList, InfoRow } from "./content/InfoList/InfoList.tsx";
export { ReleaseNotes } from "./content/ReleaseNotes/ReleaseNotes.tsx";
export { BlockGrid } from "./layout/BlockGrid/BlockGrid.tsx";
export { ListDetail } from "./layout/ListDetail/ListDetail.tsx";
export { PaneHandle, type PaneHandleProps, type PaneSize, usePaneWidth, widthVar } from "./layout/PaneHandle/PaneHandle.tsx";
export { ASSISTANT_LIMITS, LIST_LIMITS, type PaneLimits } from "./layout/PaneHandle/paneWidth.ts";
export { type SplitPane, SplitPanes } from "./layout/SplitPanes/SplitPanes.tsx";
export { PartLayout, type PartStep } from "./layout/PartLayout/PartLayout.tsx";
export { OverviewBlock, type OverviewBlockProps, type OverviewStep } from "./content/OverviewBlock/OverviewBlock.tsx";
export { FormRow } from "./controls/FormRow/FormRow.tsx";
export { GroupBox } from "./layout/GroupBox/GroupBox.tsx";
export { GuideTabs, type GuideTabItem, type GuideTabsProps } from "./content/GuideTabs/GuideTabs.tsx";
export { HelpStrip, type HelpStripProps } from "./feedback/HelpStrip/HelpStrip.tsx";
export { Icon, ICON_NAMES, WindowGlyph, type IconName, type IconTone } from "./content/Icon/Icon.tsx";
export type { WindowGlyphName } from "./content/Icon/freeorbitGlyphs.ts";
export { SuggestedMark } from "./content/SuggestedMark/SuggestedMark.tsx";
export { PinnedFoot } from "./layout/PinnedFoot/PinnedFoot.tsx";
export { PageHeader, type PageHeaderProps, type PathStep } from "./layout/PageHeader/PageHeader.tsx";
export { PartHeader, type PartHeaderProps } from "./layout/PartHeader/PartHeader.tsx";
export { Reply } from "./content/Reply/Reply.tsx";
export { Menu } from "./controls/Menu/Menu.tsx";
export { Select, type SelectOption } from "./controls/Select/Select.tsx";
export { SelectableRow } from "./content/SelectableRow/SelectableRow.tsx";
export { Pill, type PillTone } from "./feedback/Pill/Pill.tsx";
export { Status, type StatusState } from "./feedback/Status/Status.tsx";
export { SectionLabel } from "./content/SectionLabel/SectionLabel.tsx";
export { SearchField } from "./controls/SearchField/SearchField.tsx";
export { Switch } from "./controls/Switch/Switch.tsx";
export { runsBy } from "./content/ListGroup/runsBy.ts";
export { useCloseOnOutside } from "./hooks/useCloseOnOutside.ts";
export { useLatest, useStableCallback } from "./hooks/useLatest.ts";
export { useScrollFade } from "./hooks/useScrollFade.ts";
export { crossfade, useSystemReducedMotion, useTurnedOn } from "./hooks/motion.ts";
export { Checkbox, OptionCard, Radio, Segmented } from "./controls/Choice/Choice.tsx";
export { DateField, type DateFieldProps } from "./controls/DateField/DateField.tsx";
export { readDay, showDay } from "./text/dayText.ts";
export { TextArea, TextField, type FieldSize, type TextAreaProps, type TextFieldProps } from "./controls/Field/Field.tsx";
export { Inset, insetClass, Panel, Row, rowClass, Rows, rowsClass, RowsFoot, RowsHead, rowsEnd, RowText } from "./layout/Box/Box.tsx";
export { type RowWindow, useRowWindow } from "./hooks/useRowWindow.ts";
export { type WindowedItems, WindowedList, WindowedRows } from "./layout/WindowedRows/WindowedRows.tsx";
export { PageTabs, type PageTab } from "./layout/PageTabs/PageTabs.tsx";
export { NumberedStep, NumberedSteps } from "./content/NumberedSteps/NumberedSteps.tsx";
export { StepNumber } from "./content/StepNumber/StepNumber.tsx";
export { NoWrap } from "./content/NoWrap/NoWrap.tsx";
export { ListGroup, type RowGroup, useShutGroups } from "./content/ListGroup/ListGroup.tsx";
export { Progress, type ProgressSegment, type ProgressTone } from "./feedback/Progress/Progress.tsx";
