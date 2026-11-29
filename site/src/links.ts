// Every address the site links to outside itself, in one place.
export const repo = "https://github.com/freeorbit/freeorbit";
export const releases = `${repo}/releases`;
export const latestRelease = `${repo}/releases/latest`;
export const changelog = `${repo}/blob/main/CHANGELOG.md`;
export const newIssue = `${repo}/issues/new/choose`;
export const licence = `${repo}/blob/main/COPYING.md`;
export const contributing = `${repo}/blob/main/CONTRIBUTING.md`;
export const development = `${repo}/blob/main/docs/workflow/development.md`;
export const security = `${repo}/blob/main/SECURITY.md`;
export const conduct = `${repo}/blob/main/CODE_OF_CONDUCT.md`;

export const donate = [
  { name: "GitHub Sponsors", href: "https://github.com/sponsors/ordinarylinuxuser" },
  { name: "Liberapay", href: "https://liberapay.com/ordinarylinuxuser" },
  { name: "Ko-fi", href: "https://ko-fi.com/ordinarylinuxuser" },
];

export const hello = "hello@freeorbit.org";
export const securityMail = "security@freeorbit.org";

// Lines the site says in more than one place, kept once (MOD-382).
export const trademark = "Gmail and Google are trademarks of Google LLC. Freeorbit is not made by, or affiliated with, Google.";
/** Until CH-53 (D-APP-133): the app is a release candidate, and GitHub links open at launch. Remove at CH-53. */
export const prerelease = "A release candidate. The source and the downloads open to everyone at launch.";
