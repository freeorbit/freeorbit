// How `pnpm try` groups each plugin's scenarios in the kit's picker: like the
// storyboard, from the screen lists. The picker itself is the kit's (`wf try`).

/**
 * Each scenario's group, from the screen lists: the section of the first
 * framed row it reaches, or else the part its first row opens, such as
 * "Prepare" for `go #/plugins/uplink/prepare`. Groups keep the screen lists'
 * order; a scenario on no row goes under "Other".
 */
export function groupScenarios(scenarios, screens, placeOf, parseReach) {
  const groupOf = new Map();
  const order = [];
  const note = (name) => {
    if (!order.includes(name)) order.push(name);
  };
  for (const framed of [true, false]) {
    for (const screen of screens.filter((each) => each.framed === framed)) {
      const reach = parseReach(screen.reach);
      if (!reach || groupOf.has(reach.scenario)) continue;
      const name = (framed && screen.section) || partName(placeOf(reach)) || "Other";
      groupOf.set(reach.scenario, name);
      note(name);
    }
  }
  note("Other");
  return order
    .map((name) => ({ name, items: scenarios.filter((scenario) => (groupOf.get(scenario.id) ?? "Other") === name) }))
    .filter((group) => group.items.length > 0);
}

/** A place as a heading: "uplink|prepare" to "Prepare", "#/settings" to "Settings". */
export function partName(place) {
  if (!place) return null;
  const word = place.includes("|") ? place.split("|")[1] : place.replace(/^#\//, "").split(/[/?]/)[0];
  return word ? word[0].toUpperCase() + word.slice(1) : null;
}
