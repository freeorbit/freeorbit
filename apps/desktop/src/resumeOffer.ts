/** True after Not now, until the app is opened again. */
let dismissed = false;

export function resumeDismissed(): boolean {
  return dismissed;
}

export function dismissResumeOffer(): void {
  dismissed = true;
}
