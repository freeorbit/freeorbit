import { useEffect, useRef, useState } from "react";

import {
  commands,
  errorText,
  notifyHandoverSent,
  onOpenHandover,
  unwrap,
  type HandoverOffer,
  type HandoverRequest,
} from "@freeorbit/plugin-client";
import { today } from "@freeorbit/plugin-client/today";

import { approvedItems, startTicked, toggled } from "./handoverLines.ts";

/** The open handover: the request a page sent, the offer core loaded for it, the ticks, and Send and close. */
export function useHandoverOffer() {
  const [request, setRequest] = useState<HandoverRequest | null>(null);
  const [offer, setOffer] = useState<HandoverOffer | null>(null);
  const [ticked, setTicked] = useState<Set<string>>(() => new Set());
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Each open gets a number, so a late reply for an earlier open is dropped (ERR-016).
  const opened = useRef(0);

  function load(next: HandoverRequest) {
    const at = ++opened.current;
    setRequest(next);
    setOffer(null);
    setError(null);
    unwrap(commands.handoverOffer(next.from, next.to, next.kind)).then(
      (loaded) => {
        if (at !== opened.current) return;
        setOffer(loaded);
        setTicked(startTicked(loaded));
      },
      (err: unknown) => {
        if (at === opened.current) setError(errorText(err));
      },
    );
  }

  useEffect(() => onOpenHandover(load), []);

  const retry = () => {
    if (request) load(request);
  };

  const close = () => {
    opened.current++;
    setRequest(null);
  };

  async function send() {
    if (!offer) return;
    setBusy(true);
    setError(null);
    try {
      const day = today();
      const sent = await unwrap(
        commands.handoverSend(offer.from, offer.to, offer.kind, approvedItems(offer, ticked), day),
      );
      notifyHandoverSent({ from: offer.from, to: offer.to, toName: offer.toName, kind: offer.kind, sent: sent.sent, day });
      close();
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  const toggle = (key: string) => setTicked((before) => toggled(before, key));

  return { request, offer, ticked, busy, error, close, retry, send, toggle };
}
