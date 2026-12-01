// What a document of a topic shows where a save of it and a change made
// elsewhere changed the same lines differently: nothing of either was
// written, and both are never kept silently. Over the document, each such
// place with what this page wrote there (Yours) and what was written
// elsewhere (Theirs), one pressed for each; Save puts the document
// together from what both agree on and what was chosen, and saves it from
// what is there now (`topicdoc.tsx`). Saving waits till then.

import { useState } from 'preact/hooks';
import type { Choosing } from '../topicsread.ts';

/** The text `places` come to with a side chosen at each place both changed: by its number among those places. */
export function chosenText(places: Choosing['places'], sides: Record<number, 'mine' | 'theirs'>): string {
  let nth = -1;
  return places
    .map((place) => {
      if ('agreed' in place) return place.agreed;
      nth += 1;
      return sides[nth] === 'theirs' ? place.theirs : place.mine;
    })
    .join('');
}

export function ChooseBetween({ choosing, onChosen }: { choosing: Choosing; onChosen: (text: string) => void }) {
  const [sides, setSides] = useState<Record<number, 'mine' | 'theirs'>>({});
  const both = choosing.places.filter((place) => !('agreed' in place)) as { mine: string; was: string; theirs: string }[];
  const done = both.every((_, nth) => sides[nth] !== undefined);
  return (
    <section class="topic-choose" role="group" aria-label="Choose what it says">
      <p class="topic-choose-says">
        {both.length === 1 ? 'Somebody else changed the same lines while you wrote.' : `Somebody else changed the same lines in ${both.length} places while you wrote.`} Nothing of either is saved until you choose
        what each says.
      </p>
      {both.map((place, nth) => (
        <div key={nth} class="topic-choose-place" role="radiogroup" aria-label={`Place ${nth + 1} of ${both.length}`}>
          {(['mine', 'theirs'] as const).map((side) => (
            <button key={side} type="button" role="radio" class="topic-choose-side" aria-checked={sides[nth] === side} onClick={() => setSides((was) => ({ ...was, [nth]: side }))}>
              <span class="faint">{side === 'mine' ? 'Yours' : 'Theirs'}</span>
              <pre>{(side === 'mine' ? place.mine : place.theirs).trim() || '(nothing)'}</pre>
            </button>
          ))}
        </div>
      ))}
      <div class="topic-choose-acts">
        <button type="button" class="primary" disabled={!done} onClick={() => onChosen(chosenText(choosing.places, sides))}>
          Save what you chose
        </button>
      </div>
    </section>
  );
}
