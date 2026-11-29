// The app's own files, read at build (D-APP-132): pages take plugin names,
// summaries, providers, and the Coming later ideas from here, never by hand.
import uplinkManifest from "../../plugins/uplink/manifest.toml?raw";
import downlinkManifest from "../../plugins/downlink/manifest.toml?raw";
import providersToml from "../../plugins/uplink/data/providers.toml?raw";
import { LATER } from "../../apps/desktop/src/routes/catalog/later.ts";
import { listOf, pluginFacts, providerNames } from "./appFacts";

export const uplink = pluginFacts(uplinkManifest);
export const downlink = pluginFacts(downlinkManifest);
export const providers = providerNames(providersToml);
/** "Proton Mail, Tuta, Mailfence, Zoho Mail, and Fastmail". */
export const providerList = listOf(providers);
export const ideas = LATER;
