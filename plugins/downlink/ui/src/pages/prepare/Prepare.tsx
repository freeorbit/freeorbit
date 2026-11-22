import { useEffect, useState } from "react";

import {
  commands,
  type CountryChoice,
  errorText,
  type Handover,
  type MyCompany,
  type Residence,
  unwrap,
  useAction,
} from "@freeorbit/plugin-client";
import { PartHeader, PartLayout, type PartStep, Pill, Placeholder } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { uplinkGroups } from "../../text/companyLines.ts";
import { residenceStep } from "../../text/countries.ts";
import { Companies } from "./Companies.tsx";
import { WhereYouLive } from "./WhereYouLive.tsx";
import styles from "./Prepare.module.css";

type StepId = "residence" | "companies";
type Picked = "covered" | "uncovered" | null;

function steps(residence: Residence | null, picked: Picked, companies: MyCompany[]): PartStep<StepId>[] {
  return [
    {
      id: "residence",
      title: "Where you live",
      icon: "residence",
      ...residenceStep(residence, picked),
      // Prepare names the law beside the place; the overview does not (D-DS-057).
      ...(residence?.law ? { note: `${residenceStep(residence).note}, ${residence.law.name}` } : {}),
    },
    {
      id: "companies",
      title: "Companies",
      icon: "company",
      ...companiesStep(residence, companies),
    },
  ];
}

/** The Companies step's note: how many need a contact, else how many are on the list (DR-05). */
function companiesStep(residence: Residence | null, companies: MyCompany[]): Pick<PartStep<StepId>, "note" | "state"> {
  if (!residence) return { note: "Needs where you live.", state: "none" };
  const needContact = uplinkGroups(companies).needContact.length;
  if (needContact) return { note: `${needContact} need a contact`, state: "waiting" };
  return companies.length ? { note: `${companies.length} on your list`, state: "done" } : { note: "None yet", state: "none" };
}

// dr-prepare, dr-prepare-germany, and dr-prepare-not-covered: where the
// user lives, then the companies (DR-02). Works with the assistant off.
export function Prepare() {
  const [choices, setChoices] = useState<CountryChoice[] | null>(null);
  const [residence, setResidence] = useState<Residence | null>(null);
  const [companies, setCompanies] = useState<MyCompany[]>([]);
  const [handover, setHandover] = useState<Handover | null>(null);
  const [step, setStep] = useState<StepId>("residence");
  // A country picked but not yet saved: the step has started (D-DR-057).
  const [picked, setPicked] = useState<Picked>(null);
  const { busy, error, setError, run } = useAction();

  useEffect(() => {
    let gone = false;
    void (async () => {
      try {
        await unwrap(commands.downlinkStartJourney());
        const [nextChoices, saved, mine, last] = await Promise.all([
          unwrap(commands.downlinkCountries()),
          unwrap(commands.downlinkResidence()),
          unwrap(commands.downlinkMyCompanies()),
          unwrap(commands.downlinkLastHandover()),
        ]);
        if (gone) return;
        setHandover(last);
        setChoices(nextChoices);
        setResidence(saved);
        setCompanies(mine);
        // Open where the user left off: Companies once where they live is said.
        if (saved?.law) setStep("companies");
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

  const partSteps = steps(residence, picked, companies);
  return (
    <div className={styles.page}>
      <PartHeader
        plugin="Downlink"
        pluginHref={`#/plugins/${PLUGIN}`}
        title="Prepare"
        pill={<PreparePill steps={partSteps} started={Boolean(residence || picked)} />}
        lead="Say where you live, then pick the companies to ask."
      />
      <PartLayout steps={partSteps} open={step} onOpen={setStep}>
        {step === "residence" && (
          <WhereYouLive
            choices={choices}
            residence={residence}
            busy={busy}
            error={error}
            onSave={(country, state) => void save(country, state)}
            onPicked={setPicked}
          />
        )}
        {step === "companies" &&
          (residence ? (
            <Companies companies={companies} handover={handover} onCompanies={setCompanies} />
          ) : (
            <section className={styles.emptyStep}>
              <h2 className={styles.title}>Companies</h2>
              <Placeholder state="empty" icon="residence" title="Say where you live first">
                It decides the law each letter uses.
              </Placeholder>
            </section>
          ))}
      </PartLayout>
    </div>
  );
}

/** Done once both steps are done, as the frames draw it (D-DS-057); else In progress once started. */
function PreparePill({ steps: list, started }: { steps: PartStep<StepId>[]; started: boolean }) {
  if (list.every((one) => one.state === "done")) return <Pill tone="done">Done</Pill>;
  return <Pill tone={started ? "progress" : "none"}>{started ? "In progress" : "Not started"}</Pill>;
}
