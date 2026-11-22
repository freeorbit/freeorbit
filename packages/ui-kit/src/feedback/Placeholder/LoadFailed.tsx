import { Button } from "../../controls/Button/Button.tsx";
import { Placeholder } from "./Placeholder.tsx";

export interface LoadFailedProps {
  /** What failed, such as "Could not load the move". */
  title: string;
  /** The reason, as the command gave it. */
  error: string;
  /** Run the same load again. */
  onRetry: () => void;
}

/** A pane whose load failed and can run again: a failed Placeholder with Try again (D-DS-103, MOD-298). */
export function LoadFailed({ title, error, onRetry }: LoadFailedProps) {
  return (
    <Placeholder state="failed" title={title} action={<Button onClick={onRetry}>Try again</Button>}>
      {error}
    </Placeholder>
  );
}
