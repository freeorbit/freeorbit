import { useEffect, useState } from "react";

import { commands, type CountryChoice, errorText, type Residence, unwrap, useAction } from "@freeorbit/plugin-client";
import { PartHeader, PartLayout, Pill, type PartStep } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { StepHelp } from "../../StepHelp.tsx";
import { residenceStep } from "../countries.ts";
import { WhereYouLive } from "./WhereYouLive.tsx";
import styles from "./Prepare.module.css";

type StepId = "residence" | "companies";

function steps(residence: Residence | null): PartStep<StepId>[] {
  return [
    {
      id: "residence",
      title: "Where you live",
      icon: "residence",
      ...residenceStep(residence),
    },
    {
      id: "companies",
      title: "Companies",
      icon: "company",
      // Picking and adding companies arrives with chunk 28 (DR-03, DR-04).
      note: residence ? "None yet" : "Needs where you live.",
      state: "none",
    },
  ];
}

// dr-prepare, dr-prepare-germany, and dr-prepare-not-covered: where the
// user lives, then the companies (DR-02). Works with the assistant off.
export function Prepare() {
  const [choices, setChoices] = useState<CountryChoice[] | null>(null);
  const [residence, setResidence] = useState<Residence | null>(null);
  const [step, setStep] = useState<StepId>("residence");
  const { busy, error, setError, run } = useAction();

  useEffect(() => {
    let gone = false;
    void (async () => {
      try {
        await unwrap(commands.downlinkStartJourney());
        const [nextChoices, saved] = await Promise.all([
          unwrap(commands.downlinkCountries()),
          unwrap(commands.downlinkResidence()),
        ]);
        if (gone) return;
        setChoices(nextChoices);
        setResidence(saved);
      } catch (err) {
        if (!gone) setError(errorText(err));
      }
    })();
    return () => {
      gone = true;
    };
  }, []);

  async function save(country: string, state: string | null) {
    await run(async () => {
      setResidence(await unwrap(commands.downlinkSetResidence(country, state)));
    });
  }

  return (
    <div>
      <PartHeader
        plugin="Downlink"
        pluginHref={`#/plugins/${PLUGIN}`}
        title="Prepare"
        pill={<Pill tone={residence ? "progress" : "none"}>{residence ? "In progress" : "Not started"}</Pill>}
        lead="Say where you live, then pick the companies to ask."
      />
      <PartLayout steps={steps(residence)} open={step} onOpen={setStep}>
        {step === "residence" && (
          <WhereYouLive
            choices={choices}
            residence={residence}
            busy={busy}
            error={error}
            onSave={(country, state) => void save(country, state)}
          />
        )}
        {step === "companies" && (
          <section>
            <h2 className={styles.title}>Companies</h2>
            <StepHelp stepId="companies" title="About companies">
              The companies you ask go here, from Downlink's list or added by you. Where you live comes first, because
              it decides the law each letter uses.
            </StepHelp>
            <p className={styles.empty}>{residence ? "No companies yet." : "Say where you live first."}</p>
          </section>
        )}
      </PartLayout>
    </div>
  );
}
