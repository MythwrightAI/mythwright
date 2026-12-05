// The bar over a view the reader changed and keeps to themselves until
// they save it for everybody (`drafts.ts`): it says so, offers Reset to
// anybody and Save for everyone to whoever may change the table. One bar
// for every page that lays a table out, a board's among them.

import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { drafted } from '../draftsapi.ts';
import type { Collection } from '../api.ts';
import { asDrafted, DRAFT_SAYS, goesTo, sameAs } from '../drafts.ts';
import { attempt } from '../store.ts';
import { classes } from '../util.ts';
import { changed } from '../table.ts';
import type { Carried, Change, Saved, View } from '../table.ts';
import { signs } from './signs.tsx';
import type { ViewsDoor } from '../listviews.ts';

/**
 * Sends a change to the views of `of` (`views`, with the look it is drawn
 * with where it keeps none) as the reader makes it to the one they look at:
 * into their own draft where that is a view everybody sees, which comes to
 * none where it comes back to the view as it is saved; else saved. What
 * was sent, and what the table then is (nothing, where it was refused).
 * `asSeen` saves a new view from the one looked at as the reader has it.
 * A list that is no table (`door`, `listviews.ts`) saves every change as it is made: it has no drafts.
 */
export async function sendChange(project: string, of: Collection, views: View[], looking: string | null, change: Change, asSeen = false, door?: ViewsDoor): Promise<{ next: Saved & Carried; done: Collection | undefined }> {
  const drawn = asDrafted(views, of.drafts);
  const next = changed(of.fields, drawn, looking, change);
  if (door) return { next, done: await attempt(() => door.save(of, next)) };
  if (goesTo(of.views, drawn, next) === 'save') {
    // Renamed, a view everybody sees keeps what it is saved as: what the reader changed of it stays theirs, and follows
    // it. A new view carries what the one looked at is saved as, not what the reader changed of it, but for a copy of
    // the view as they have it (`asSeen`, Duplicate).
    const sent = asSeen ? next : changed(of.fields, views, looking, change);
    return { next: sent, done: await attempt(() => api.saveView(project, of.name, sent)) };
  }
  const plain = changed(of.fields, views, next.name, (view) => ({ name: view.name, kind: view.kind }));
  return { next, done: await attempt(() => drafted(project, of.name, next.name, sameAs(next, plain) ? null : next)) };
}

/** The room the note takes at the row's end, beside its words and its buttons: its own room to the left of them. */
const BESIDE = 8;

export function DraftBar({ onSave, onReset }: { onSave?: () => void; onReset: () => void }) {
  const own = useRef<HTMLDivElement>(null);
  // Drawn over the row of tools' own room at its end, it would lie over the row's own where that room is too narrow
  // (the Tools panel open beside the table): there it is a line of its own under the row, as on a phone.
  const [under, setUnder] = useState(false);
  useLayoutEffect(() => {
    const note = own.current;
    const row = note?.parentElement;
    if (!note || !row) return;
    const fit = () => {
      // Its words and its buttons are as wide as they are wherever it stands; the row's own stand where they are too.
      const need = Math.max(...[...note.children].map((one) => one.getBoundingClientRect().width)) + BESIDE;
      // A New button at the row's very end (card 885) keeps it: the note stands just before it.
      const adds = row.querySelector(':scope > .view-new');
      const edge = row.getBoundingClientRect().right;
      const end = adds ? adds.getBoundingClientRect().left - BESIDE : edge;
      note.style.right = adds ? `${edge - end}px` : '';
      const others = [...row.children].filter((one) => one !== note && one !== adds).map((one) => one.getBoundingClientRect().right);
      setUnder(Math.max(row.getBoundingClientRect().left, ...others) > end - need);
    };
    fit();
    const watch = new ResizeObserver(fit);
    for (const one of [row, ...row.children]) watch.observe(one);
    return () => watch.disconnect();
  });
  return (
    // On the right, what is changed and whose it is over what can be done with it.
    <div class={classes('view-drafted', under && 'view-drafted-under')} role="status" ref={own}>
      <span class="view-drafted-said">
        {signs.lock(12)}
        {DRAFT_SAYS.said}
      </span>
      <span class="view-drafted-acts">
        <button type="button" class="ghost" title="Back to the view as everybody sees it" onClick={onReset}>
          {DRAFT_SAYS.reset}
        </button>
        {onSave && (
          <button type="button" class="primary" title="Keep these changes with the view, for everybody who looks at it" onClick={onSave}>
            {DRAFT_SAYS.save}
          </button>
        )}
      </span>
    </div>
  );
}
