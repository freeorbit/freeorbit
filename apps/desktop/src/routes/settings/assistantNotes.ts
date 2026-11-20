import type { AssistantSettings, FoundModels, ModelOption, ModelStatus } from "@freeorbit/plugin-client";
import { counted } from "@freeorbit/ui-kit/format";

/** What the Model row says under the list. */
export function modelNote(found: FoundModels, settings: AssistantSettings, freed: string | null, looking: boolean): string {
  if (looking) return "Looking for models…";
  if (settings.cloudHost) return "Every plugin uses this one unless you pick another. Your local models stay in this list.";
  if (freed) {
    return `Downloaded, and answering on this computer. Every plugin uses this one unless you pick another. Remove frees ${freed}.`;
  }
  const served = found.choices.filter((choice) => !choice.downloaded && !choice.cloud).length;
  if (!found.ollamaAnswering) {
    return found.choices.length > 0
      ? "Ollama is not answering, so its models are not listed."
      : "Ollama is not answering at the address below. Start it, then check again.";
  }
  if (served === 0) return "Ollama is answering, and has no models yet. Pull one, then check again.";
  const count = counted(served, "model", "models");
  const where = settings.onThisComputer ? "on this computer" : "at that address";
  return `${count} found in Ollama ${where}. Every plugin uses this one unless you pick another.`;
}

/** What the Where it runs row says under its value. */
export function whereNote(settings: AssistantSettings): string {
  if (!settings.on) return "A cloud model is a separate choice.";
  if (settings.cloudHost) return `What you ask, and anything a button adds to it, goes to ${settings.cloudHost}.`;
  return settings.onThisComputer ? "Nothing leaves this computer." : "What you ask goes to the address below.";
}

/** Where the assistant runs, in the row's own words. */
export function whereLabel(settings: AssistantSettings): string {
  if (settings.cloudHost) return "In the cloud";
  return settings.onThisComputer ? "On this computer" : "Another computer";
}

/** The models the user can choose among, and what Remove would free. */
export function modelPlan(found: FoundModels, settings: AssistantSettings, status: ModelStatus, picked: string | null) {
  const chosen = settings.defaultModel ?? "";
  const toFetch = status.options.filter((option) => !option.downloaded);
  const option = toFetch.find((item) => item.id === picked) ?? toFetch.find((item) => item.recommended) ?? toFetch[0];
  const downloaded = found.choices.find((choice) => choice.id === chosen && choice.downloaded);
  const freed = downloaded ? (status.options.find((item) => item.id === chosen)?.sizeLabel ?? null) : null;
  return { chosen, toFetch, option, canRemove: Boolean(downloaded), freed };
}

/**
 * The Download row's note: what the model needs and where it comes from, and
 * a warning, never a block, when this computer is short of memory (APP-13.11)
 * or the data folder's disk is short of room (D-APP-061).
 */
export function downloadNote(option: ModelOption): string {
  const warnings = [
    option.shortOfMemory && `This computer has less memory than that, so the model may run slowly or not start.`,
    option.shortOfDisk && `The disk with your data folder has less free space than the ${option.sizeLabel} download. Free some space first.`,
  ].filter(Boolean);
  const base = `Needs ${option.memoryLabel} of memory. Comes from Hugging Face and GitHub, which see your internet address. Saved in your data folder, not in backups.`;
  return [base, ...warnings].join(" ");
}
