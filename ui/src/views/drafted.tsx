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
import { changed } from '../table.ts';
import type { Carried, Change, Saved, View } from '../table.ts';
import { signs } from './signs.tsx';
import { offer, offeredBy, putAway } from './rowmenu.tsx';
import type { Offered, Said } from './rowmenu.tsx';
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

/** The room between the draft and what stands after it at the row's end (New, the Layout gear). */
const BESIDE = 8;

/**
 * What the reader changed of a view and keeps to themselves, at the right end of the row of tools, just before New
 * (card 1113, the owner: "right side buttons look weird and jumbled"): one quiet line, the lock, whose the changes
 * are, Reset and Save for everyone as quiet buttons, the row's one orange button being New. It is drawn over the row's
 * own room, so that nothing under it moves as it comes and goes. Where the row has no room for that line beside its
 * own (a phone's width, the Tools panel open beside the table), it folds into a … with the lock, just before New,
 * whose menu says the same and offers the same: nothing of the row wraps.
 */
export function DraftBar({ onSave, onReset }: { onSave?: () => void; onReset: () => void }) {
  const own = useRef<HTMLDivElement>(null);
  const [folded, setFolded] = useState(false);
  // How wide the whole line is, measured while it was drawn whole: folded, it is that wide where it would unfold.
  const whole = useRef(0);
  useLayoutEffect(() => {
    const note = own.current;
    const row = note?.parentElement;
    if (!note || !row) return;
    const fit = () => {
      if (!note.classList.contains('view-drafted-folded')) whole.current = note.getBoundingClientRect().width;
      // What stands at the row's very end after it (New, card 885; the Layout gear, card 1052) keeps it: it stands just before them.
      const after = [...row.querySelectorAll<HTMLElement>(':scope > .view-new, :scope > .view-layout')];
      const edge = row.getBoundingClientRect().right;
      const end = after.length > 0 ? Math.min(...after.map((one) => one.getBoundingClientRect().left)) - BESIDE : edge;
      note.style.right = `${edge - end}px`;
      const others = [...row.children].filter((one) => one !== note && !after.includes(one as HTMLElement)).map((one) => one.getBoundingClientRect().right);
      setFolded(Math.max(row.getBoundingClientRect().left, ...others) > end - whole.current - BESIDE);
    };
    fit();
    const watch = new ResizeObserver(fit);
    for (const one of [row, ...row.children]) watch.observe(one);
    return () => watch.disconnect();
  });
  if (folded) {
    return (
      <div class="view-drafted view-drafted-folded" role="status" ref={own}>
        <button
          type="button"
          class="ghost view-draft-more"
          aria-label="Changes only you see"
          aria-haspopup="menu"
          title={`${DRAFT_SAYS.said}: ${DRAFT_SAYS.reset} or ${DRAFT_SAYS.save}`}
          onClick={(event) => {
            const from = event.currentTarget;
            if (offeredBy(from)) return putAway();
            const at = from.getBoundingClientRect();
            const lines: (Offered | Said)[] = [
              { said: <span class="menu-note">{DRAFT_SAYS.said}</span> },
              { label: DRAFT_SAYS.reset, act: onReset },
              ...(onSave ? [{ label: DRAFT_SAYS.save, act: onSave }] : []),
            ];
            offer({ x: at.left, y: at.bottom + 2 }, lines, { from, label: 'Changes only you see' });
          }}
        >
          {signs.lock(12)}
          {signs.dots()}
        </button>
      </div>
    );
  }
  return (
    <div class="view-drafted" role="status" ref={own}>
      <span class="view-drafted-said">
        {signs.lock(12)}
        {DRAFT_SAYS.said}
      </span>
      <button type="button" class="ghost" title="Back to the view as everybody sees it" onClick={onReset}>
        {DRAFT_SAYS.reset}
      </button>
      {onSave && (
        <button type="button" class="ghost view-drafted-save" title="Keep these changes with the view, for everybody who looks at it" onClick={onSave}>
          {DRAFT_SAYS.save}
        </button>
      )}
    </div>
  );
}
