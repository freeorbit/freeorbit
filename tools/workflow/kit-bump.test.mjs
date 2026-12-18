import assert from "node:assert/strict";
import { test } from "node:test";

import {
  branchName,
  changesBetween,
  compareTags,
  pinPackageJson,
  pinSettings,
  pluginCommands,
  readPin,
  releaseTags,
  restoreOnFailure,
} from "./kit-bump.mjs";

const repo = "freeorbit/freeorbit-workflow";

test("the newest release tag is found by version, not by text", () => {
  const out = [
    "aaa\trefs/tags/v1.9.1",
    "bbb\trefs/tags/v1.9.1^{}",
    "ccc\trefs/tags/v1.10.0",
    "ddd\trefs/tags/v1.2.0",
    "eee\trefs/tags/v2.0.0-rc.1",
    "",
  ].join("\n");
  assert.deepEqual(releaseTags(out), ["v1.2.0", "v1.9.1", "v1.10.0"]);
  assert.ok(compareTags("v1.10.0", "v1.9.1") > 0);
  assert.equal(compareTags("v1.22.1", "v1.22.1"), 0);
});

test("the pin is read from package.json and moved with nothing else changed", () => {
  const text = `{\n  "devDependencies": {\n    "freeorbit-workflow": "github:${repo}#v1.20.1"\n  }\n}\n`;
  assert.deepEqual(readPin(text), { repo, tag: "v1.20.1" });
  assert.equal(pinPackageJson(text, repo, "v1.20.1", "v1.22.1"), text.replace("v1.20.1", "v1.22.1"));
  assert.throws(() => readPin(`{"devDependencies":{"freeorbit-workflow":"^1.0.0"}}`), /not github/);
});

test("the settings keep their key order, and name the kit's one plugin", () => {
  const text = `{
  "enabledPlugins": {
    "core@freeorbit-workflow": true,
    "review@freeorbit-workflow": true,
    "other@elsewhere": true
  },
  "extraKnownMarketplaces": {
    "freeorbit-workflow": {
      "source": {
        "source": "github",
        "repo": "${repo}",
        "ref": "v1.20.1"
      }
    }
  },
  "hooks": {}
}
`;
  const pinned = pinSettings(text, repo, "v1.22.1");
  assert.equal(pinned.text, text.replace('"ref": "v1.20.1"', '"ref": "v1.22.1"'));
  assert.equal(pinned.marketplace, "freeorbit-workflow");
  assert.equal(pinned.plugin, "wf@freeorbit-workflow");
  assert.throws(() => pinSettings("{}", repo, "v1.22.1"), /no marketplace/);
});

test("Claude Code gets the marketplace at the new tag, then the one wf plugin", () => {
  const cmds = pluginCommands(repo, "v2.6.0", "wf@freeorbit-workflow");
  assert.deepEqual(cmds.marketplace, ["plugin", "marketplace", "add", `${repo}#v2.6.0`, "--scope", "project"]);
  assert.deepEqual(cmds.update, ["plugin", "update", "wf@freeorbit-workflow", "--scope", "project"]);
  assert.deepEqual(cmds.install, ["plugin", "install", "wf@freeorbit-workflow", "--scope", "project"]);
});

test("a branch name has no dots", () => {
  assert.equal(branchName("v1.22.1"), "workflow/kit-v1-22-1");
});

test("the change log gives each version in range, with its upgrade lines", () => {
  const changelog = [
    "# Changelog",
    "## v1.22.1: Show password",
    "- Nothing to change in a project.",
    "## v1.22.0: team sign-in by password",
    "- **To upgrade:** send each person a new invite link.",
    "## v1.21.0: one page stays local",
    "## v1.20.1: health probe",
    "- **To upgrade:** never shown, already installed.",
  ].join("\n");
  assert.deepEqual(changesBetween(changelog, "v1.20.1", "v1.22.0"), [
    { heading: "v1.22.0: team sign-in by password", upgrade: ["**To upgrade:** send each person a new invite link."] },
    { heading: "v1.21.0: one page stays local", upgrade: [] },
  ]);
});

test("an Upgrading section gives each of its lines, and stops at the next heading", () => {
  const changelog = [
    "## v2.6.0: own settings",
    "",
    "Some prose.",
    "### Upgrading",
    "",
    "1. Pin `v2.6.0`.",
    "2. Run `npx wf docs sync`.",
    "",
    "## v2.5.0: Later asks again",
    "### Upgrading",
    "1. Pin `v2.5.0`.",
    "### Fixes",
    "- not an upgrade line",
  ].join("\n");
  assert.deepEqual(changesBetween(changelog, "v2.4.0", "v2.6.0"), [
    { heading: "v2.6.0: own settings", upgrade: ["1. Pin `v2.6.0`.", "2. Run `npx wf docs sync`."] },
    { heading: "v2.5.0: Later asks again", upgrade: ["1. Pin `v2.5.0`."] },
  ]);
});

test("a failed install puts the pinned files back, so a re-run starts again (ERR-090)", () => {
  const files = new Map([["package.json", "old pin"], ["settings.json", "old settings"], ["pnpm-lock.yaml", "old lock"]]);
  const io = { read: (p) => files.get(p), write: (p, text) => files.set(p, text) };
  assert.throws(
    () =>
      restoreOnFailure([...files.keys()], io, "v1.0.0", () => {
        files.set("package.json", "new pin");
        files.set("pnpm-lock.yaml", "half a lock");
        throw new Error("pnpm install failed");
      }),
    /pnpm install failed\n.*are back at v1\.0\.0/,
  );
  assert.deepEqual([...files.values()], ["old pin", "old settings", "old lock"]);
});

test("a step that succeeds keeps its writes", () => {
  const files = new Map([["package.json", "old pin"]]);
  restoreOnFailure([...files.keys()], { read: (p) => files.get(p), write: (p, t) => files.set(p, t) }, "v1.0.0", () => {
    files.set("package.json", "new pin");
  });
  assert.equal(files.get("package.json"), "new pin");
});
