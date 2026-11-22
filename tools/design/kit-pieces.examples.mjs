// The pieces the sample page draws (docs/design/frames/shared/pieces.html), each
// as the real ui-kit component with the props a frame most often needs. `kit`
// is the ui-kit's exports and `h` is React's createElement. Chunk 39b grows
// this list into the gallery of every piece in every state.

const nothing = () => {};

/** @returns {{ piece: string, title: string, node: unknown }[]} */
export function examples(kit, h) {
  const { Button, Choices, TextField, TextArea, SearchField, Select, Checkbox, Radio, OptionCard, Segmented, Switch, FormRow } = kit;
  const { Status, Pill, Progress, HelpStrip, ErrorLine, Placeholder, LoadFailed, RefusedLine } = kit;
  const { SelectableRow, ListGroup, InfoList, InfoRow, StepNumber, SectionLabel, Table, TableRow, TextLink, Tooltip, Icon } = kit;
  const { PageTabs, Panel, Inset, Rows, Row, GroupBox } = kit;
  const text = (words) => h("span", null, words);
  return [
    { piece: "Button", title: "quiet, the default", node: h(Button, null, "Choose") },
    { piece: "Button", title: "primary", node: h(Button, { variant: "primary" }, "Start") },
    { piece: "Button", title: "outline", node: h(Button, { variant: "outline" }, "Find a guide") },
    { piece: "Button", title: "danger", node: h(Button, { variant: "danger" }, "Delete") },
    { piece: "Button", title: "solid danger", node: h(Button, { variant: "dangerSolid" }, "Delete it") },
    { piece: "Button", title: "text", node: h(Button, { variant: "text" }, "Edit guide") },
    { piece: "Button", title: "plain", node: h(Button, { variant: "plain" }, "Remove") },
    { piece: "Button", title: "small", node: h(Button, { size: "small" }, "Check now") },
    { piece: "Button", title: "square, one glyph", node: h(Button, { size: "square", "aria-label": "Move up" }, "↑") },
    { piece: "Button", title: "with an icon", node: h(Button, null, h(Icon, { name: "folder", size: "medium" }), "Change") },
    { piece: "Button", title: "disabled", node: h(Button, { disabled: true }, "Allow and connect") },
    { piece: "Button", title: "busy", node: h(Button, { variant: "primary", busy: true }, "Saving") },
    {
      piece: "Button",
      title: "a row of choices, one pressed",
      node: h(Choices, { label: "What did you do?" }, h(Button, { pressed: true }, "To do"), h(Button, { pressed: false }, "Changed the email"), h(Button, { pressed: false }, "Skip")),
    },
    { piece: "Field", title: "text field", node: h(TextField, { "aria-label": "Server", defaultValue: "imap.fastmail.com" }) },
    { piece: "Field", title: "small", node: h(TextField, { size: "small", "aria-label": "Count", defaultValue: "412" }) },
    { piece: "Field", title: "refused", node: h(TextField, { invalid: true, "aria-label": "New address", defaultValue: "you@" }) },
    { piece: "Field", title: "disabled", node: h(TextField, { disabled: true, "aria-label": "Server", defaultValue: "imap.fastmail.com" }) },
    { piece: "Field", title: "text box", node: h(TextArea, { "aria-label": "Your note", defaultValue: "Open Settings, then Email." }) },
    { piece: "SearchField", title: "empty", node: h(SearchField, { value: "", onChange: nothing, label: "Search by name or domain" }) },
    { piece: "SearchField", title: "holding text", node: h(SearchField, { value: "bright", onChange: nothing, label: "Search by name or domain" }) },
    {
      piece: "Select",
      title: "closed",
      node: h(Select, { label: "Status", value: "todo", onChange: nothing, options: [{ value: "todo", label: "To do" }, { value: "done", label: "Done" }] }),
    },
    {
      piece: "Select",
      title: "small, nothing picked",
      node: h(Select, { label: "Model", look: "small", value: "", placeholder: "Pick a model", onChange: nothing, options: [{ value: "a", label: "Gemma" }] }),
    },
    { piece: "Choice", title: "tick box, off", node: h(Checkbox, { checked: false, onChange: nothing }, "Ada Brennan") },
    { piece: "Choice", title: "tick box, on", node: h(Checkbox, { checked: true, onChange: nothing }, "Ada Brennan") },
    { piece: "Choice", title: "tick box, disabled", node: h(Checkbox, { checked: true, disabled: true, onChange: nothing }, "Ada Brennan") },
    { piece: "Choice", title: "radio, off", node: h(Radio, { name: "sample-radio", checked: false, onChange: nothing }, "A Takeout archive") },
    { piece: "Choice", title: "radio, on", node: h(Radio, { name: "sample-radio", checked: true, onChange: nothing }, "Gmail over IMAP") },
    {
      piece: "Choice",
      title: "option card, picked",
      node: h(OptionCard, { name: "sample-card", value: "proton", checked: true, title: "Proton Mail", detail: "Privacy, wider ecosystem", onPick: nothing }),
    },
    {
      piece: "Choice",
      title: "joined buttons",
      node: h(Segmented, { label: "Theme", value: "dark", onChange: nothing, options: [{ value: "light", label: "Light" }, { value: "dark", label: "Dark" }] }),
    },
    { piece: "Switch", title: "off", node: h(Switch, { checked: false, label: "Check at launch", onChange: nothing }) },
    { piece: "Switch", title: "on", node: h(Switch, { checked: true, label: "Assistant", onChange: nothing }) },
    { piece: "Switch", title: "disabled", node: h(Switch, { checked: false, disabled: true, label: "Check at launch", onChange: nothing }) },
    {
      piece: "FormRow",
      title: "a setting with its note",
      node: h(FormRow, { label: "Data folder", note: "38 MB used." }, h(TextField, { "aria-label": "Data folder", defaultValue: "~/Freeorbit" }), h(Button, null, "Change")),
    },
    ...["done", "progress", "waiting", "failed", "none", "skipped"].map((state) => ({
      piece: "Status",
      title: state,
      node: h(Status, { state }, { done: "Done", progress: "In progress", waiting: "Waiting on you", failed: "Failed", none: "Not started", skipped: "Skipped" }[state]),
    })),
    { piece: "Pill", title: "neutral", node: h(Pill, null, "Finance") },
    { piece: "Pill", title: "accent", node: h(Pill, { tone: "accent" }, "Works without AI") },
    { piece: "Pill", title: "danger", node: h(Pill, { tone: "danger" }, "Not kept") },
    { piece: "Progress", title: "how far a job has run", node: h(Progress, { label: "Copying mail", value: 0.4 }) },
    {
      piece: "Progress",
      title: "shares of a list",
      node: h(Progress, { label: "Checklist", max: 12, segments: [{ value: 2, tone: "done" }, { value: 1, tone: "done-mid" }, { value: 1, tone: "done-light" }, { value: 1, tone: "muted" }] }),
    },
    { piece: "Progress", title: "busy, how far is not known", node: h(Progress, { label: "Reading the archive", busy: true }) },
    {
      piece: "HelpStrip",
      title: "shown",
      node: h(HelpStrip, { title: "About this step", hidden: false, onHide: nothing, onShow: nothing }, "These counts are a snapshot of the archive."),
    },
    { piece: "ErrorLine", title: "what went wrong", node: h(ErrorLine, { text: "The password was refused. Check it, then try again." }) },
    {
      piece: "RefusedLine",
      title: "a refused value",
      node: h(RefusedLine, null, "This is not a full address. It needs a name, an @, and a domain, such as name@proton.me."),
    },
    {
      piece: "RefusedLine",
      title: "one of many rows, not announced",
      node: h(RefusedLine, { announce: false }, "Failed. The connection dropped."),
    },
    {
      piece: "Placeholder",
      title: "empty",
      node: h(Placeholder, { state: "empty", icon: "checkCopy", title: "No services yet", action: h(Button, { variant: "primary" }, "Scan the archive") }, "Scan your archive to find the services tied to this address."),
    },
    { piece: "Placeholder", title: "loading", node: h(Placeholder, { state: "loading" }, "Reading your archive…") },
    {
      piece: "Placeholder",
      title: "failed",
      node: h(Placeholder, { state: "failed", title: "Could not read the archive", action: h(Button, null, "Try again") }, "The file was moved or renamed since you chose it."),
    },
    {
      piece: "Placeholder",
      title: "failed load, as LoadFailed draws it",
      node: h(LoadFailed, { title: "Could not load the move", error: "The app could not read its saved data. Restart it and try again.", onRetry: () => {} }),
    },
    {
      piece: "Placeholder",
      title: "paused",
      node: h(Placeholder, { state: "paused", title: "Copy paused", action: h(Button, { variant: "primary" }, "Resume") }, "1,240 of 8,300 messages copied. Nothing is lost."),
    },
    {
      piece: "SelectableRow",
      title: "card row",
      node: h(SelectableRow, { title: "Uplink", detail: "Move your email, for Gmail.", trailing: h(Pill, null, "Installed"), onSelect: nothing }),
    },
    {
      piece: "SelectableRow",
      title: "flat row, selected",
      node: h(SelectableRow, { flat: true, selected: true, title: "Netflix", detail: "Welcome and receipt mail.", trailing: text("To do"), onSelect: nothing }),
    },
    {
      piece: "ListGroup",
      title: "a group with its rows",
      node: h(
        ListGroup,
        { label: "Subscriptions", count: 2, onToggle: nothing },
        h(SelectableRow, { flat: true, title: "Netflix", detail: "Receipt mail.", trailing: text("To do"), onSelect: nothing }),
        h(SelectableRow, { flat: true, title: "Spotify", detail: "Welcome mail.", trailing: text("Done"), onSelect: nothing }),
      ),
    },
    {
      piece: "InfoList",
      title: "joined rows",
      node: h(
        InfoList,
        { variant: "joined", label: "What it will use" },
        h(InfoRow, { title: "Your new mailbox", detail: "The plugin can add and change what this account holds.", trailing: "Can change" }),
        h(InfoRow, { title: "A Takeout archive", detail: "Read-only.", trailing: "Read-only" }),
      ),
    },
    { piece: "StepNumber", title: "a step's number", node: h(StepNumber, null, "2") },
    { piece: "SectionLabel", title: "above a group", node: h(SectionLabel, null, "Connect to your new mailbox") },
    {
      piece: "Table",
      title: "plain",
      node: h(
        Table,
        null,
        h("thead", null, h("tr", null, h("th", null, "What"), h("th", null, "In the archive"), h("th", null, "Result"))),
        h("tbody", null, h(TableRow, null, h("td", null, "Inbox"), h("td", null, "8,201"), h("td", null, "Same.")), h(TableRow, { muted: true }, h("td", null, "Contacts"), h("td", null, "Not saved yet"), h("td", null, "Not counted"))),
      ),
    },
    {
      piece: "Table",
      title: "framed",
      node: h(Table, { framed: true }, h("thead", null, h("tr", null, h("th", null, "Folder"), h("th", null, "Messages"))), h("tbody", null, h("tr", null, h("td", null, "Inbox"), h("td", null, "8,201")), h("tr", null, h("td", null, "Sent Mail"), h("td", null, "2,310")))),
    },
    { piece: "Link", title: "quiet", node: h(TextLink, { href: "#/plugins/uplink" }, "Uplink") },
    { piece: "Link", title: "accent", node: h(TextLink, { tone: "accent", href: "#/settings" }, "Settings") },
    { piece: "Tooltip", title: "above an icon-only button", node: h(Tooltip, { text: "Clear the search" }, h(Button, { size: "square", "aria-label": "Clear the search" }, h(Icon, { name: "clear" }))) },
    {
      piece: "PageTabs",
      title: "one open",
      node: h(PageTabs, { label: "Accounts", active: "checklist", onSelect: nothing, tabs: [{ id: "scan", label: "Scan" }, { id: "checklist", label: "Checklist", note: "5 of 12" }] }),
    },
    { piece: "Box", title: "panel", node: h(Panel, null, "A card on the page.") },
    { piece: "Box", title: "inset well", node: h(Inset, null, "A note set into a panel.") },
    { piece: "Box", title: "framed rows", node: h(Rows, null, h(Row, null, "Search the web"), h(Row, null, "Read a web page")) },
    { piece: "GroupBox", title: "with a tag", node: h(GroupBox, { title: "Updates", icon: "running", tag: h(Pill, null, "Advanced") }, "Version 0.1.0") },
  ];
}
