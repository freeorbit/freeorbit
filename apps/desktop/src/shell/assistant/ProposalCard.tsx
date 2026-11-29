import { useState } from "react";

import {
  commands,
  notifyAssistantSaved,
  unwrap,
  useAction,
  type ProposalState,
  type ToolAsk,
  type ToolGap,
} from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, Guide, Icon, Panel, Status } from "@freeorbit/ui-kit";

import styles from "./ProposalCard.module.css";

/** Why this answer rests only on what the model knows, in fixed words. */
const GAPS: Record<ToolGap, { title: string; note: string } | null> = {
  none: null,
  notConnected: {
    title: "No tool connected",
    note: "This comes from what the model already knows, so it may be out of date. You can connect a tool server in Settings, under Assistant, Advanced.",
  },
  notAnswering: {
    title: "Tool server not answering",
    note: "This comes from what the model already knows, so it may be out of date. You can check your tool servers in Settings, under Assistant, Advanced.",
  },
  notAllowed: {
    title: "No tool used",
    note: "This comes from what the model already knows, so it may be out of date. What this plugin may use is on its page in the Catalog.",
  },
  pickSearch: {
    title: "Pick a search tool",
    note: "Your tool servers have no search tool picked for this plugin, so this comes from what the model already knows and may be out of date. Pick one on this plugin's page in the Catalog.",
  },
  needsSearch: {
    title: "Search is off",
    note: "Reading a page needs the search first, so this comes from what the model already knows and may be out of date. What this plugin may use is on its page in the Catalog.",
  },
};

/** What the app did for this proposal, in fixed words. */
function ToolLine({ proposal }: { proposal: ProposalState }) {
  const gap = GAPS[proposal.gap];
  if (gap) {
    return (
      <div>
        <Status state="waiting">{gap.title}</Status>
        <p className={styles.note}>{gap.note}</p>
      </div>
    );
  }
  return (
    <div>
      <p className={styles.toolLine}>
        <Icon name="search" />
        Used your tool: {proposal.tools.join(", ")}
      </p>
      {proposal.pagesRead === 0 && (
        <p className={styles.note}>
          No page was read, so this rests on the search results alone and may be out of date.
        </p>
      )}
    </div>
  );
}

/** gm-ai-tool-ask (APP-33): exactly what would go, before it does. */
function ToolQuestion({ pluginId, asking }: { pluginId: string; asking: ToolAsk }) {
  const { busy, error, run } = useAction();
  const answer = (send: boolean) =>
    void run(async () => {
      await unwrap(commands.answerToolAsk(pluginId, send));
    });
  return (
    <Panel inner className={styles.question}>
      <strong>{asking.label}?</strong>
      <p className={styles.note}>
        This goes to {asking.tool} on {new URL(asking.server).hostname}, and nothing else
        {asking.dataFrom ? ` from ${asking.dataFrom}` : ""}:
      </p>
      {asking.sending.map((line) => (
        <div key={line} className={styles.sending}>
          {line}
        </div>
      ))}
      <div className={styles.questionButtons}>
        <Button size="small" variant="primary" disabled={busy} onClick={() => answer(true)}>
          Send
        </Button>
        <Button size="small" disabled={busy} onClick={() => answer(false)}>
          Not this time
        </Button>
      </div>
      <p className={styles.note}>You can change this for each plugin in the Catalog.</p>
      <ErrorLine text={error} />
    </Panel>
  );
}

// A plugin's proposal, in the box of what it proposes, so what shows here is what Save stores. An address shows
// whole and does not open, and the marks come from the plugin's check, not from
// a model. The words around it are the plugin's own (ARCH-008).
export function ProposalCard({ pluginId, proposal }: { pluginId: string; proposal: ProposalState }) {
  const [asking, setAsking] = useState(false);
  const { busy, error, run } = useAction();

  if (proposal.asking) return <ToolQuestion pluginId={pluginId} asking={proposal.asking} />;
  if (proposal.running) return <p className={styles.waiting}>Thinking…</p>;
  if (proposal.unreadable) {
    return <ErrorLine text="This reply could not be read. Press the button again to retry." />;
  }
  const view = proposal.view;
  if (!view) return null;
  const { wording } = view;
  const replace = wording.replace;

  const save = (replace: boolean) =>
    void run(async () => {
      await unwrap(commands.saveAssistantProposal(pluginId, replace));
      setAsking(false);
      notifyAssistantSaved();
    });

  const sections = view.sections.map((section) => ({
    heading: section.heading,
    body:
      section.steps.length > 0
        ? { form: "steps" as const, steps: section.steps }
        : { form: "paragraph" as const, text: section.text ?? "" },
    links: section.links.map((link) => ({ label: link.label, address: link.before + link.host + link.after })),
  }));
  const hasSources = view.sources.length > 0;
  if (hasSources) {
    sections.push({
      heading: "Sources",
      body: { form: "paragraph", text: "" },
      links: view.sources.map((link) => ({ label: link.label, address: link.before + link.host + link.after })),
    });
  }
  const hasLinks = sections.some((section) => section.links.length > 0);

  return (
    <div className={styles.card}>
      <ToolLine proposal={proposal} />
      <Guide
        sections={sections}
        renderLink={(sectionIndex, linkIndex) => {
          const links = view.sections[sectionIndex]?.links ?? view.sources;
          const link = links[linkIndex];
          if (!link) return null;
          return (
            <div className={styles.link}>
              <div>{link.label}</div>
              <div className={styles.address}>
                {link.before}
                <strong className={styles.host}>{link.host}</strong>
                {link.after}
              </div>
              {link.marked && <Status state="waiting">{wording.marked}</Status>}
              {link.leftOut && <Status state="waiting">Not https, so Save leaves it out</Status>}
            </div>
          );
        }}
      />
      <div>
        <Button variant="primary" disabled={busy} onClick={() => (replace ? setAsking(true) : save(false))}>
          {wording.save}
        </Button>
      </div>
      <p className={styles.note}>
        {hasLinks && "Check each address first. "}
        {wording.note}
      </p>
      <ErrorLine text={error} />
      {asking && replace && (
        <ConfirmDialog
          title={replace.title}
          confirmLabel={replace.confirm}
          cancelLabel={replace.keep}
          tone="primary"
          busy={busy}
          onConfirm={() => save(true)}
          onCancel={() => setAsking(false)}
        >
          {replace.lines.map((line) => (
            <p key={line}>{line}</p>
          ))}
        </ConfirmDialog>
      )}
    </div>
  );
}
