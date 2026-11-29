import { useEffect, useRef, useState } from "react";

import { DialogInPlace } from "@freeorbit/ui-kit";

import styles from "./Gallery.module.css";
import type { Act, Sample, Sheet } from "./types.ts";

/** A wait long enough for React to draw what the last act changed. */
const nextDraw = () => new Promise((done) => setTimeout(done, 0));

function find(drawn: HTMLElement, selector: string): HTMLElement {
  const found = selector === "" ? drawn.firstElementChild : drawn.querySelector(selector);
  if (!(found instanceof HTMLElement)) throw new Error(`The gallery found nothing at "${selector}".`);
  return found;
}

async function perform(drawn: HTMLElement, act: Act) {
  if ("click" in act) find(drawn, act.click).click();
  else {
    const [selector, words] = act.type;
    const input = find(drawn, selector) as HTMLInputElement;
    // React reads what was typed from the element's own setter and an input event.
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set?.call(input, words);
    input.dispatchEvent(new Event("input", { bubbles: true }));
    await nextDraw();
    input.dispatchEvent(new FocusEvent("focusout", { bubbles: true }));
  }
  await nextDraw();
}

/** One sample under its title, opened and marked as it asks, then flagged ready. */
function Drawn({ sample }: { sample: Sample }) {
  const drawn = useRef<HTMLDivElement>(null);
  const [ready, setReady] = useState<string>();
  useEffect(() => {
    let gone = false;
    void (async () => {
      await nextDraw();
      const box = drawn.current;
      if (gone || !box) return;
      try {
        for (const act of sample.act ?? []) await perform(box, act);
        if (sample.show) find(box, sample.show[0]).setAttribute("data-show", sample.show[1]);
        setReady("yes");
      } catch (err) {
        setReady(String(err));
      }
    })();
    return () => {
      gone = true;
    };
  }, [sample]);
  return (
    <figure className={styles.sample} style={sample.span ? { gridColumn: `span ${sample.span}` } : undefined} data-sample={sample.title} data-ready={ready}>
      <figcaption className={styles.caption}>{sample.title}</figcaption>
      <div ref={drawn} className={styles.drawn} style={sample.box} data-drawn="">
        {/* A sample dialog stays in its box, not over the page. */}
        <DialogInPlace.Provider value={true}>{sample.node}</DialogInPlace.Provider>
      </div>
    </figure>
  );
}

/** The gallery: one sheet as a screen, or every sheet as one page (D-DS-065, D-DS-111). */
export function Gallery({ sheets }: { sheets: Sheet[] }) {
  return (
    <main className={styles.page}>
      {sheets.map((sheet) => (
        <div key={sheet.id} data-sheet={sheet.id}>
          <h1 className={styles.heading}>{sheet.title}</h1>
          {sheet.pieces.map(({ piece, samples }) => (
            <section key={piece} className={styles.section} data-piece={piece}>
              <h2 className={styles.piece}>{piece}</h2>
              <div className={styles.samples}>
                {samples.map((sample) => (
                  <Drawn key={sample.title} sample={sample} />
                ))}
              </div>
            </section>
          ))}
        </div>
      ))}
    </main>
  );
}
