import { Button, type ButtonVariant, Choices, Icon } from "@freeorbit/ui-kit";

import { type PieceSamples, type Sample, states } from "../types.ts";

const VARIANTS: [ButtonVariant, string, string][] = [
  ["quiet", "quiet, the default", "Choose"],
  ["primary", "primary", "Start"],
  ["outline", "outline", "Find a guide"],
  ["danger", "danger", "Delete"],
  ["dangerSolid", "solid danger", "Delete it"],
  ["text", "text", "Edit guide"],
  ["plain", "plain", "Remove"],
  ["bare", "bare", "Dropbox"],
];

/** A text, plain, or bare button has no pressed drawing of its own: pressed is as hover (docs/design/states.md). */
const asHover = (variant: ButtonVariant) => variant === "text" || variant === "plain" || variant === "bare";

function variantSamples([variant, title, words]: (typeof VARIANTS)[number]): Sample[] {
  return [
    ...states(title, <Button variant={variant}>{words}</Button>, asHover(variant) ? "hover pressed" : "pressed"),
    { title: `${title}, disabled`, node: <Button variant={variant} disabled>{words}</Button> },
    { title: `${title}, busy`, node: <Button variant={variant} busy>{words}</Button> },
  ];
}

export const buttonForms: PieceSamples = { piece: "Button", samples: VARIANTS.slice(0, 4).flatMap(variantSamples) };

export const buttonMore: PieceSamples = { piece: "Button", samples: VARIANTS.slice(4).flatMap(variantSamples) };

export const buttonSizes: PieceSamples = {
  piece: "Button",
  samples: [
    ...states("small", <Button size="small">Check now</Button>),
    { title: "small, disabled", node: <Button size="small" disabled>Check now</Button> },
    { title: "small, busy", node: <Button size="small" busy>Saving</Button> },
    { title: "small text", node: <Button variant="text" size="small">Search all services</Button> },
    { title: "small plain", node: <Button variant="plain" size="small">Not now</Button> },
    ...states("square, one glyph", <Button size="square" aria-label="Move up">↑</Button>),
    { title: "square, disabled", node: <Button size="square" aria-label="Move up, off" disabled>↑</Button> },
    {
      title: "with an icon",
      node: (
        <Button>
          <Icon name="folder" size="medium" />
          Change
        </Button>
      ),
    },
    {
      title: "with an icon after",
      node: (
        <Button size="small">
          Open Google Takeout
          <Icon name="external" size="small" />
        </Button>
      ),
    },
    {
      title: "text, inside a sentence",
      node: (
        <p>
          Change it in{" "}
          <Button variant="text" inline>
            Settings
          </Button>
        </p>
      ),
    },
    { title: "wrap, a long label", node: <Button wrap>Ask which of these providers suits someone who moves photos often</Button> },
    {
      title: "a row of choices, one pressed",
      span: 2,
      node: (
        <Choices label="What did you do?">
          <Button pressed>To do</Button>
          <Button pressed={false}>Changed the email</Button>
          <Button pressed={false}>Skip</Button>
        </Choices>
      ),
    },
    {
      title: "a tight row of choices",
      node: (
        <Choices label="Mark it" tight>
          <Button pressed>Recreate myself</Button>
          <Button pressed={false}>Ignore</Button>
        </Choices>
      ),
    },
  ],
};
