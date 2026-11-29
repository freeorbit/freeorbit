// Where to give (APP-47.8): the same list as freeorbit.org's and the README's.
// site/src/appFacts.test.ts fails when they differ. Plain data, so the site's
// test can read it.

export const SUPPORT_LINKS = [
  { name: "GitHub Sponsors", href: "https://github.com/sponsors/ordinarylinuxuser" },
  { name: "Liberapay", href: "https://liberapay.com/ordinarylinuxuser" },
  { name: "Ko-fi", href: "https://ko-fi.com/ordinarylinuxuser" },
] as const;
