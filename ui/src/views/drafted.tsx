// The bar over a view the reader changed and keeps to themselves until
// they save it for everybody (`drafts.ts`): it says so, offers Reset to
// anybody and Save for everyone to whoever may change the table. One bar
// for every page that lays a table out, a board's among them.

import { api } from '../api.ts';
import { drafted } from '../draftsapi.ts';
import type { Collection } from '../api.ts';
import { asDrafted, DRAFT_SAYS, goesTo, sameAs } from '../drafts.ts';
import { attempt } from '../store.ts';
import { changed } from '../table.ts';
import type { Carried, Change, Saved, View } from '../table.ts';
import { signs } from './signs.tsx';

/**
 * Sends a change to the views of `of` (`views`, with the look it is drawn
 * with where it keeps none) as the reader makes it to the one they look at:
 * into their own draft where that is a view everybody sees, which comes to
 * none where it comes back to the view as it is saved; else saved. What
 * was sent, and what the table then is (nothing, where it was refused).
 * `asSeen` saves a new view from the one looked at as the reader has it.
 */
export async function sendChange(project: string, of: Collection, views: View[], looking: string | null, change: Change, asSeen = false): Promise<{ next: Saved & Carried; done: Collection | undefined }> {
  const drawn = asDrafted(views, of.drafts);
  const next = changed(of.fields, drawn, looking, change);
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

export function DraftBar({ onSave, onReset }: { onSave?: () => void; onReset: () => void }) {
  return (
    // On the right, what is changed and whose it is over what can be done with it.
    <div class="view-drafted" role="status">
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
