import { memo, useMemo } from "react";

import { replyBlocks, type ReplyBlock, type ReplySpan } from "./replyBlocks.ts";
import styles from "./Reply.module.css";
import { StepNumber } from "../StepNumber/StepNumber.tsx";

/** Words, some of them bold. React draws them as text, never as markup. */
function Spans({ spans }: { spans: ReplySpan[] }) {
  return (
    <>
      {spans.map((span, index) => (span.bold ? <strong key={index}>{span.text}</strong> : span.text))}
    </>
  );
}

/**
 * One block of a reply. Parsing makes new blocks each time the text grows, so
 * blocks compare by content: one whose content is the same is not drawn again
 * (PERF-027).
 */
const Block = memo(
  function Block({ block }: { block: ReplyBlock }) {
    switch (block.kind) {
      case "paragraph":
        return (
          <p className={styles.paragraph}>
            <Spans spans={block.spans} />
          </p>
        );
      case "heading":
        return (
          <h3 className={styles.heading}>
            <Spans spans={block.spans} />
          </h3>
        );
      case "bullets":
        return (
          <ul className={styles.bullets}>
            {block.items.map((item, index) => (
              <li key={index}>
                <Spans spans={item} />
              </li>
            ))}
          </ul>
        );
      case "numbered":
        return (
          <ol className={styles.numbered}>
            {block.items.map((item, index) => (
              <li key={index}>
                <StepNumber>{index + 1}</StepNumber>
                <span>
                  <Spans spans={item} />
                </span>
              </li>
            ))}
          </ol>
        );
      case "table":
        return (
          <div className={styles.tableWrap} tabIndex={0}>
            <table className={styles.table}>
              <thead>
                <tr>
                  {block.head.map((cell, index) => (
                    <th key={index} scope="col">
                      <Spans spans={cell} />
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {block.rows.map((row, rowIndex) => (
                  <tr key={rowIndex}>
                    {row.map((cell, index) => (
                      <td key={index}>
                        <Spans spans={cell} />
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        );
    }
  },
  (before, after) => JSON.stringify(before.block) === JSON.stringify(after.block),
);

/**
 * A model's reply, laid out on the panel with no box of its own. The reply is
 * parsed once per change of its text, and a block whose content is the same
 * as before is not drawn again (PERF-013, PERF-027).
 */
export const Reply = memo(function Reply({ text }: { text: string }) {
  const blocks = useMemo(() => replyBlocks(text), [text]);
  return (
    <div className={styles.reply}>
      {blocks.map((block, index) => (
        <Block key={index} block={block} />
      ))}
    </div>
  );
});
