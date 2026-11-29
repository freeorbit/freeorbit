// The app's own files, read at build (D-APP-132): pages take plugin names,
// summaries, providers, and the Coming later ideas from here, never by hand.
import uplinkManifest from "../../plugins/uplink/manifest.toml?raw";
import downlinkManifest from "../../plugins/downlink/manifest.toml?raw";
import providersToml from "../../plugins/uplink/data/providers.toml?raw";
import { LATER } from "../../apps/desktop/src/routes/catalog/later.ts";
import roadmapMd from "../../docs/app/roadmap.md?raw";
import { listOf, pluginFacts, pluginUses, providerNames, providerRows, roadmapSections, tomlTopString } from "./appFacts";

export const uplink = pluginFacts(uplinkManifest);
export const downlink = pluginFacts(downlinkManifest);
export const providers = providerNames(providersToml);
/** "Proton Mail, Tuta, Mailfence, Zoho Mail, and Fastmail". */
export const providerList = listOf(providers);
export const ideas = LATER;
export const uplinkUses = pluginUses(uplinkManifest);
export const downlinkUses = pluginUses(downlinkManifest);
export const providerTable = providerRows(providersToml);
/** When the provider facts were last checked, such as "October 2026". */
export const providersChecked = tomlTopString(providersToml, "snapshot");
/** The roadmap's Done, Now, Next, Later, and Ideas, from docs/app/roadmap.md (D-APP-136). */
export const roadmap = roadmapSections(roadmapMd);
