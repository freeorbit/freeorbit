# Crosslink user flows

Flows for the phases in [overview.md](overview.md). Story IDs point at [user-stories.md](user-stories.md). The main path has AI off. Pause and resume are the app flows in [the app user flows](../../app/user-flows.md) and can happen on any step below. So can step help (APP-23): every step opens with its help unless the user hid it there.

## Journey

Prepare runs once. Move and Clean up run for each source on its own. Strengthen runs for each site, over weeks. The overview is where the user starts and comes back to.

```mermaid
flowchart LR
  overview[Overview] --> prepare[Prepare]
  prepare --> move[Move, per source]
  move --> clean[Clean up, per source]
  clean --> strengthen[Strengthen, per site]
  strengthen --> overview
  move --> strengthen
```

## Overview

Covers PW-01. The suggested step is the first of these that applies.

```mermaid
flowchart TD
  open[Open Crosslink] --> any{Any source ticked?}
  any -- No --> where[Where your sign-ins are]
  any -- Yes --> file{An export brought in and not deleted?}
  file -- Yes --> wipe[Delete the export]
  file -- No --> prep{Prepare done?}
  prep -- No --> prepNext[The first Prepare step not done]
  prep -- Yes --> moving{A source still in Move?}
  moving -- Yes --> furthest[The source furthest along]
  moving -- No --> cleaning{A source still in Clean up?}
  cleaning -- Yes --> cleanNext[Its next Clean up step]
  cleaning -- No --> site[The most important site with a task]
```

## Prepare

Covers PW-02 to PW-04.

```mermaid
flowchart LR
  tick[Tick browsers, phones, and authenticators] --> name[Name each profile]
  name --> compare[Compare managers]
  compare --> pick{Pick}
  pick -- Bitwarden, KeePassXC, Proton Pass --> guide[Its setup guide]
  pick -- One I already use --> general[The general guide]
  guide --> extension[Add the extension to each browser kept]
  general --> extension
  extension --> done[Mark set up]
```

## A browser's move

Covers PW-05 to PW-10. Bringing the export in is optional; without it, the counts are typed.

```mermaid
flowchart TD
  export[Export, into a folder not synced] --> bring{Bring it in?}
  bring -- Yes --> read[Read once: count, sites, usernames, shared groups]
  read --> ok{A known export?}
  ok -- No --> refused[Refused, nothing kept] --> bring
  ok -- Yes --> import[Import into the manager]
  bring -- No --> import
  import --> compare[Compare counts]
  compare --> match{Match?}
  match -- No --> reasons[The usual reasons] --> checked[Mark checked]
  match -- Yes --> checked
  checked --> passkeys{Passkeys?}
  passkeys -- App to app --> moved[Move them on a phone or Mac]
  passkeys -- Not possible --> perSite[New passkey per site, added to Strengthen]
  passkeys -- None --> wipe
  moved --> wipe[Delete the export]
  perSite --> wipe
  wipe --> clean[Clean up]
```

## Two-factor codes

Covers PW-11 to PW-13, and PW-17 at the end.

```mermaid
flowchart TD
  choose[Choose a separate app or the manager] --> which{Old app}
  which -- Google Authenticator --> qr[Transfer by QR, scanned by the new app]
  which -- Apple Passwords --> withPw[With the passwords, or app to app]
  which -- Microsoft, Authy --> list[Add each account to the site-by-site list]
  qr --> count{Counts match?}
  withPw --> count
  count -- No --> list
  count -- Yes --> done[Codes moved]
  list --> site[Per site: add new app, check a code, save recovery codes, remove old app]
  site --> left{Any left?}
  left -- Yes --> site
  left -- No --> done
  done --> cloud[End the old app's cloud]
```

## Clean up

Covers PW-14 to PW-17. Removing a browser's passwords waits on its checks.

```mermaid
flowchart TD
  behind[What stays behind: passkeys, cards, addresses] --> sso[Sites signed in with Google, Apple, Facebook]
  sso --> gate{Checked, export deleted, passkeys not left?}
  gate -- No --> missing[Say what is missing]
  gate -- Yes --> remove[The browser's own delete, here and in its sync]
  remove --> offer[Turn off its offer to save]
  offer --> removed[Mark removed]
```

## Strengthen

Covers PW-18 to PW-23. Each site's tasks run in any order, and a site can be skipped.

```mermaid
flowchart TD
  list[Sites: important, starred, then the rest] --> open[Open a site]
  open --> reused{Shared a password?}
  reused -- Yes --> change[Change it in the manager]
  reused -- No --> twofa
  change --> twofa{Supports two-factor or passkeys?}
  twofa -- Yes --> turnOn[Turn it on, save recovery codes]
  twofa -- Unknown --> general[The general guide]
  twofa -- No --> close
  turnOn --> close{Still use it?}
  general --> close
  close -- No --> closeIt[Close it, or send to Downlink]
  close -- Yes --> done[Mark done]
  closeIt --> done
  done --> list
  add[Add a site by hand, or a newer export] --> list
```

## Optional assistant

Covers PW-24. The assistant gets the step's name, help, and guide text only.

```mermaid
flowchart LR
  step[Any step] --> ai{AI on?}
  ai -- No --> help[Step help and guide]
  ai -- Yes --> ask[Ask about this step] --> answer[Answer beside the help]
```
