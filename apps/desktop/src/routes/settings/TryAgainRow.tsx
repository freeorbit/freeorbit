import { Button, FormRow } from "@freeorbit/ui-kit";

/** Under a group's error line, after a read failed: Try again, in the value column (MOD-401). */
export function TryAgainRow({ onRetry }: { onRetry: () => void }) {
  return (
    <FormRow label="">
      <Button size="small" onClick={onRetry}>
        Try again
      </Button>
    </FormRow>
  );
}
