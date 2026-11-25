import assert from "node:assert/strict";
import { test } from "node:test";

import type { PausedJourney, PluginReady } from "@freeorbit/plugin-client";

import { afterResume, journeyRoute, launchTarget } from "./resumeOffer.ts";

const journey = (state: PluginReady): PausedJourney => ({
  place: { pluginId: "uplink", part: "accounts", item: "APPMARK-uplink-0007" },
  state,
});

test("goes to the catalog when nothing is paused, whatever the choice", () => {
  for (const choice of ["ask", "resume", "catalog"] as const) {
    assert.deepEqual(launchTarget(choice, [], false), { to: "catalog" });
  }
});

test("offers to resume with Ask me, the default (APP-11.1)", () => {
  assert.deepEqual(launchTarget("ask", [journey("on")], false), { to: "offer" });
});

test("opens the last used journey with Resume (APP-11.6)", () => {
  const on = journey("on");
  assert.deepEqual(launchTarget("resume", [on, journey("on")], false), { to: "journey", place: on.place });
});

test("still offers with Resume when the plugin is off or waiting (APP-11.6)", () => {
  assert.deepEqual(launchTarget("resume", [journey("off")], false), { to: "offer" });
  assert.deepEqual(launchTarget("resume", [journey("waiting")], false), { to: "offer" });
});

test("goes to the catalog with Go to the catalog (APP-11.6)", () => {
  assert.deepEqual(launchTarget("catalog", [journey("on")], false), { to: "catalog" });
});

test("goes to the catalog once the offer was answered this launch", () => {
  assert.deepEqual(launchTarget("ask", [journey("on")], true), { to: "catalog" });
  assert.deepEqual(launchTarget("resume", [journey("on")], true), { to: "catalog" });
});

test("a journey opens at its part, or on the plugin's overview (APP-11.2)", () => {
  assert.deepEqual(journeyRoute({ pluginId: "uplink", part: "accounts", item: "x" }), {
    to: "/plugins/$pluginId/$part",
    params: { pluginId: "uplink", part: "accounts" },
  });
  assert.deepEqual(journeyRoute({ pluginId: "uplink", part: "", item: "" }), {
    to: "/plugins/$pluginId",
    params: { pluginId: "uplink" },
  });
});

test("with Resume, launch opens the journey once its jobs resume, or the offer once if they cannot (APP-11.6)", () => {
  const place = { pluginId: "uplink", part: "accounts", item: "x" };
  assert.deepEqual(afterResume(place, true), journeyRoute(place));
  assert.deepEqual(afterResume(place, false), { to: "/resume" });
});
