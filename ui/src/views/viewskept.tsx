// Whether who looks at what is kept, in Settings: each person's own
// (whether their views are kept, and they are shown among who looked at a
// board or a table), and, for whoever manages the factory, the factory's
// (whether anybody's are). Both on until somebody says otherwise, as
// Notion's are. Read once, and again as either is said to have changed.

import { useEffect, useState } from 'preact/hooks';
import { keepOwnViews, keepViews, viewsKept } from '../analytics.ts';
import type { ViewsKept } from '../analytics.ts';
import { attempt } from '../store.ts';
import { useEvents } from '../ui.tsx';

export function ViewsPanel() {
  const [now, setNow] = useState<ViewsKept | null>(null);
  const read = () => void viewsKept().then(setNow).catch(() => {});
  useEffect(read, []);
  useEvents(['system.views', 'identity.views'], read, []);
  if (!now) return null;
  const set = async (asked: () => Promise<ViewsKept>) => {
    const said = await attempt(asked);
    if (said) setNow(said);
  };
  return (
    <div class="panel views-setting">
      <div class="panel-head">
        <h2>Views</h2>
        <span class="muted grow">who looked at a board, a table or a card, shown on its Analytics</span>
      </div>
      <div class="stack" style="gap:10px;padding:12px 16px">
        <label class="row">
          <input type="checkbox" aria-label="Keep my views" checked={now.own} onChange={(event) => void set(() => keepOwnViews(event.currentTarget.checked))} />
          <span>Keep my views, and show me among who looked</span>
        </label>
        <span class="faint">Turned off, what you look at is not kept from now on, and what was kept of you is not shown.</span>
        {now.may && (
          <>
            <label class="row">
              <input type="checkbox" aria-label="Keep views in this factory" checked={now.kept} onChange={(event) => void set(() => keepViews(event.currentTarget.checked))} />
              <span>Keep who looks at what in this factory</span>
            </label>
            <span class="faint">Yours to say as its manager. Turned off, nobody's views are kept from now on; those kept stay.</span>
          </>
        )}
        {!now.kept && !now.may && <span class="faint">Views are not kept in this factory just now.</span>}
      </div>
    </div>
  );
}
