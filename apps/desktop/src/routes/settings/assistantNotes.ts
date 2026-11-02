import type { AssistantSettings, FoundModels, ModelStatus } from "@dealphabet/plugin-client";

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
  const count = served === 1 ? "1 model" : `${served} models`;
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
