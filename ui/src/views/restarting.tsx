// The start's quiet screen (`booting.ts`) over an open page while the daemon is not answering it (card 869): it is being
// started again, as an install does, and what the page shows is not being kept up meanwhile. It comes as the start's
// does, only once that has lasted a moment, saying what it waits on; it fades out as the events arrive again, when
// the page has read again what it missed. A daemon that drained and stopped is not waited on: the page says so itself
// (`draining.tsx`), and nothing is put over that.

import { useEffect, useRef, useState } from 'preact/hooks';
import { goes } from '../booting.ts';
import { standing } from '../store.ts';
import { drainedAndStopped } from './draining.tsx';

/** The product's mark, as the page's start draws it (`index.html`), cut to the drawing (the icon's ground left out), in whatever colour the screen gives it. */
export function BootMark() {
  return (
    <svg viewBox="99 88 360 360" aria-hidden="true">
      <path d="M122.16,399.13c8.52-16.43,23.64-29.29,42-33.03,155.22,10.52,225.18-140.63,282.51-260.91-20.11,126.9-86.55,292.83-239.19,286.96-24.45.25-61.81-1.9-85.32,6.97Z" />
      <path d="M111.99,431.97c55.31-78.9,218.25,72.77,316.44-206.89-33.29,235.35-116.96,206.98-316.44,206.89Z" />
    </svg>
  );
}

/** What the screen says it waits on. */
export const WAITING_SAID = 'Waiting for the daemon';

/** The screen over the page while the daemon is away; nothing while it answers. */
export function Restarting() {
  const away = standing.value === 'lost' && !drainedAndStopped();
  // Each time it is away again is a screen of its own, which comes as the first did.
  const [round, setRound] = useState(away ? 1 : 0);
  const [shown, setShown] = useState(away);
  const screen = useRef<HTMLDivElement>(null);
  // Whether it is fading out: away again meanwhile, a fresh screen takes its place, and the fading one is let go.
  const going = useRef(false);
  useEffect(() => {
    if (away) {
      if (!shown || going.current) setRound((was) => was + 1);
      going.current = false;
      setShown(true);
    } else if (shown) {
      going.current = true;
      goes(
        screen.current,
        () => {
          if (!going.current) return;
          going.current = false;
          setShown(false);
        },
        false,
      );
    }
  }, [away]);
  if (!shown) return null;
  return (
    <div key={round} ref={screen} class="booting booting-again" role="status" aria-label={WAITING_SAID}>
      <BootMark />
      <p class="booting-said">{WAITING_SAID}</p>
    </div>
  );
}
