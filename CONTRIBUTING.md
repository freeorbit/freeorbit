# Contributing to Freeorbit

Thank you for helping. Freeorbit is a desktop app that helps you move your digital life out of the services it sits in, on your own computer. Bug reports, fixes, provider and company data, and docs are all welcome.

## How you can help

Most help needs no Rust. Issues labelled [good first issue](https://github.com/freeorbit/freeorbit/labels/good%20first%20issue) are a good start, and questions go to [Discussions](https://github.com/freeorbit/freeorbit/discussions).

- **Guides.** Each service in Uplink's checklist can have a step-by-step guide to change the email there. A guide is one TOML file in `plugins/uplink/data/services/`, written from the service's own help pages. Services from countries beyond the US, UK, Australia, Canada, Germany, and France are especially welcome.
- **Mail providers.** The providers Uplink offers are in `plugins/uplink/data/providers.toml`. Add one, or check a fact against the provider's own pages.
- **Companies.** Downlink's company list is in `plugins/downlink/data/companies.toml`. A missing company or a wrong privacy contact can be sent with the data issue form.
- **Testing.** Try the app on your Linux system or on Windows, and say what broke.
- **Law and letters.** Someone who knows data protection law can check Downlink's letters, or help add another country's law.
- **Code.** Bugs and features, after agreeing the approach in an issue first.

## Before you start

- **A bug.** Open an issue with the bug template, and say what you did, what you saw, and what you expected.
- **A security problem.** Do not open an issue. Follow [SECURITY.md](SECURITY.md).
- **A feature or a bigger change.** Open an issue first, so we can agree on the approach before you spend time on code.
- **Conduct.** Everyone here follows the [code of conduct](CODE_OF_CONDUCT.md).

## Build and test

[docs/workflow/development.md](docs/workflow/development.md) says what to install, how to run the app, and how to run the checks. Run `pnpm check` before you open a pull request.

- **No real personal data.** Tests and fixtures use only the synthetic data in `testdata/` and each plugin's `testdata/`, as [test-data-process.md](docs/workflow/test-data-process.md) says. Never put a real mailbox, address, or account in an issue, a test, or a screenshot.
- **Code** follows [code-standards.md](docs/workflow/code-standards.md).

## Pull requests

- Work on a branch, and open a pull request against `main`. Pull requests are squash-merged.
- The title is `<scope>: <what changed>`, such as `uplink: keep the scan going after a dropped connection`.
- Keep one change to one pull request.

## Sign your work (DCO)

Freeorbit uses the [Developer Certificate of Origin](https://developercertificate.org/) (D-APP-100), and there is no CLA. By adding a `Signed-off-by` line to a commit, you certify the following for that commit:

> Developer Certificate of Origin, Version 1.1
>
> By making a contribution to this project, I certify that:
>
> (a) The contribution was created in whole or in part by me and I have the right to submit it under the open source license indicated in the file; or
>
> (b) The contribution is based upon previous work that, to the best of my knowledge, is covered under an appropriate open source license and I have the right under that license to submit that work with modifications, whether created in whole or in part by me, under the same open source license (unless I am permitted to submit under a different license), as indicated in the file; or
>
> (c) The contribution was provided directly to me by some other person who certified (a), (b) or (c) and I have not modified it.
>
> (d) I understand and agree that this project and the contribution are public and that a record of the contribution (including all personal information I submit with it, including my sign-off) is maintained indefinitely and may be redistributed consistent with this project or the open source license(s) involved.

Sign each commit with `-s`:

```bash
git commit -s -m "uplink: keep the scan going after a dropped connection"
```

That adds a line with the name and email from your git config:

```
Signed-off-by: Your Name <you@example.com>
```

The line must match the commit's author. GitHub's noreply address works if you would rather not publish your email. A check on each pull request from a fork looks for the line. To sign commits you already made, run `git rebase --signoff main` and force-push the branch.

## Licence of your contribution

Your contribution is licensed under the licence of the folder it lands in, as [COPYING.md](COPYING.md) maps them: GPL-3.0-or-later with the plugin exception for the core and plugins, MIT OR Apache-2.0 for the plugin SDK, CC BY-SA 4.0 for docs, and CC0 for provider and company data. You keep the copyright in your work.

## The name

Forks are welcome under the licences. A modified version must carry a different name, as [TRADEMARK.md](TRADEMARK.md) says.
