// What an agent activates beyond the hard rules (decision 0026, card
// 1204), said where it is set: what `usual` stands for here, each with what
// it is for, `none`, and what runs for the agent now. Its words are
// `activated.ts`'s.

import { activatesSaid, activatesUsual, notRunning } from '../activated.ts';
import type { Activates } from '../activated.ts';

/** What the words of `activates` mean, and what runs for the agent now, where the daemon says. */
export function ActivatesAbout({ activates }: { activates?: Activates }) {
  const usual = activatesUsual.value;
  const missing = activates ? notRunning(activates) : [];
  return (
    <div class="faint activates-about">
      <p>
        Empty, or <code>usual</code>: those that ship for every agent{usual.length > 0 ? ':' : '.'}
      </p>
      {usual.length > 0 && (
        <ul>
          {usual.map((one) => (
            <li key={one.name}>
              <code>{one.name}</code>
              {one.description && `: ${one.description}`}
            </li>
          ))}
        </ul>
      )}
      <p>
        <code>none</code> alone: nothing. A blueprint’s name: that one, beside <code>usual</code> or in its place. A change holds from when it is saved.
      </p>
      {activates && (
        <p class="activates-now">
          It activates {activatesSaid(activates)} now{missing.length > 0 ? `; not running: ${missing.join(', ')}` : ''}.
        </p>
      )}
    </div>
  );
}
