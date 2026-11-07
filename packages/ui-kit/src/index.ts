// Shared React pieces from docs/design/design-system.md ("Pieces"). They are added
// with the stories that first use them. Import "@freeorbit/ui-kit/tokens.css"
// once, in the shell entry.
/// <reference path="./css.d.ts" />
export { Button, Choices, type ButtonProps, type ButtonSize, type ButtonVariant } from "./Button.tsx";
export { ConfirmDialog } from "./ConfirmDialog.tsx";
export { ErrorLine } from "./ErrorLine.tsx";
export { counted, grouped } from "./format.ts";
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
} from "./Guide.tsx";
export { InfoList, InfoRow } from "./InfoList.tsx";
export { BlockGrid } from "./BlockGrid.tsx";
export { ListDetail } from "./ListDetail.tsx";
export { PartLayout, type PartStep } from "./PartLayout.tsx";
export { OverviewBlock, type OverviewBlockProps, type OverviewStep } from "./OverviewBlock.tsx";
export { FormRow } from "./FormRow.tsx";
export { GroupBox } from "./GroupBox.tsx";
export { GuideTabs, type GuideTabItem, type GuideTabsProps } from "./GuideTabs.tsx";
export { HelpStrip, type HelpStripProps } from "./HelpStrip.tsx";
export { Icon, type IconName } from "./Icon.tsx";
export { PinnedFoot } from "./PinnedFoot.tsx";
export { PageHeader, type PageHeaderProps, type PathStep } from "./PageHeader.tsx";
export { PartHeader, type PartHeaderProps } from "./PartHeader.tsx";
export { Reply } from "./Reply.tsx";
export { Select, type SelectOption } from "./Select.tsx";
export { SelectableRow } from "./SelectableRow.tsx";
export { Pill, type PillTone } from "./Pill.tsx";
export { Status, type StatusState } from "./Status.tsx";
export { SectionLabel } from "./SectionLabel.tsx";
export { Switch } from "./Switch.tsx";
export { useCloseOnOutside } from "./useCloseOnOutside.ts";
export { Checkbox, OptionCard, Radio, Segmented } from "./Choice.tsx";
export { DateField, type DateFieldProps } from "./DateField.tsx";
export { readDay, showDay } from "./dayText.ts";
export { TextArea, TextField, type FieldSize, type TextAreaProps, type TextFieldProps } from "./Field.tsx";
export { Inset, Panel, Row, Rows } from "./Box.tsx";
export { PageTabs, type PageTab } from "./PageTabs.tsx";
export { StepNumber } from "./StepNumber.tsx";
export { ListGroup } from "./ListGroup.tsx";
export { Progress, type ProgressSegment, type ProgressTone } from "./Progress.tsx";
