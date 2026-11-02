import { useState } from "react";

import { commands, notifyAssistantSaved, unwrap, useAction, type ProposalState } from "@dealphabet/plugin-client";
import { Button, ConfirmDialog, ErrorLine, Guide, Icon, Status } from "@dealphabet/ui-kit";

import styles from "./ProposalCard.module.css";

/** What the app did for this proposal, in fixed words. */
function ToolLine({ proposal }: { proposal: ProposalState }) {
  if (proposal.tool) {
    return (
      <p className={styles.toolLine}>
        <Icon name="search" />
        Used your tool: {proposal.tool}
      </p>
    );
  }
  return (
    <div>
      <Status state="waiting">No tool connected</Status>
      <p className={styles.note}>
        This comes from what the model already knows, so it may be out of date. You can connect a tool in Settings,
        under Advanced.
      </p>
    </div>
  );
}

// gm-accounts-ai and gm-accounts-ai-find (GM-29). The guide's own box, so what
// shows here is what Save stores. An address shows whole and does not open, and
// the marks come from the plugin's check, not from a model.
export function ProposalCard({ pluginId, proposal }: { pluginId: string; proposal: ProposalState }) {
  const [asking, setAsking] = useState(false);
  const { busy, error, run } = useAction();

  if (proposal.running) {
    return <p className={styles.waiting}>{proposal.tool ? "Asking your tool…" : "Thinking…"}</p>;
  }
  if (proposal.unreadable) {
    return <ErrorLine text="This reply could not be read as a guide. Press the button again to retry." />;
  }
  const view = proposal.view;
  if (!view) return null;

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
              {link.marked && <Status state="waiting">Not a domain from your mail</Status>}
              {link.leftOut && <Status state="waiting">Not https, so Save leaves it out</Status>}
            </div>
          );
        }}
      />
      <div>
        <Button variant="primary" disabled={busy} onClick={() => (view.replacesOwn ? setAsking(true) : save(false))}>
          Save as my guide
        </Button>
      </div>
      <p className={styles.note}>
        {hasLinks && "Check each address first. "}Nothing on the left changes until you save, and {view.subject} is not
        marked done.
      </p>
      <ErrorLine text={error} />
      {asking && (
        <ConfirmDialog
          title={`Replace your guide for ${view.subject}?`}
          confirmLabel="Replace"
          cancelLabel="Keep mine"
          tone="primary"
          busy={busy}
          onConfirm={() => save(true)}
          onCancel={() => setAsking(false)}
        >
          <p>The proposal takes the place of the guide you wrote. What you wrote is deleted from this computer.</p>
          <p>Our guide stays, and Use our guide still brings it back. {view.subject} is not marked done.</p>
        </ConfirmDialog>
      )}
    </div>
  );
}
