// The drawer of a project's page run live in a tab of its own
// (`PageView` in `livepage.tsx`), opened from the gear at the end of its
// top row as a topic's drawer is (`pagetop.tsx`):
//
// - **Settings**: how it is shown here. Shown at: as wide as a phone, a
//   tablet, or the room there is (`WIDTHS`), kept by the page's tab.
// - **Details**: what it is: where it is in its project, how big its file
//   is, when that was last changed, and the address it is served at.
//
// A page is a file of no library, so it has nothing said on it and no
// history kept of it; its source is its file, opened from the top row.

import { WIDTHS } from '../mockups.ts';
import { servedAt } from '../livepage.ts';
import { projectName, trees } from '../store.ts';
import { fileSize } from '../util.ts';
import { saidOf } from '../edited.ts';
import { useFileEdited } from './filehead.tsx';
import { DrawerTabs, saidTo } from './pagetop.tsx';

/** A tab of a running page's drawer. */
export type LivePane = 'settings' | 'details';

const PANES: { id: LivePane; name: string }[] = [
  { id: 'settings', name: 'Settings' },
  { id: 'details', name: 'Details' },
];

/** What the gear that opens it is called. */
export const LIVE_GEAR = 'Settings and details';

/** What a running page says of itself to its drawer, as it is drawn. */
export interface LiveSaid {
  project: string;
  path: string;
  pane: LivePane;
  choose: (pane: LivePane) => void;
  /** How wide it is shown (`WIDTHS`), and what shows it at another width. */
  width: string;
  onWidth: (width: string) => void;
}

const { said: live, say, forget } = saidTo<LiveSaid>();

/** Lets go of what a running page said, as the page goes. */
export const forgetLivePage = forget;

/** Says what a running page has of itself now, for its drawer to draw. */
export const sayLivePage = say;

/** The drawer of the running page its tab `of` shows. */
export function LiveDrawer({ of }: { of: string }) {
  const now = live.value[of];
  if (!now) return <p class="faint">Reading the page</p>;
  const shown = PANES.some((one) => one.id === now.pane) ? now.pane : 'settings';
  return (
    <div class="record-tabs topic-drawer live-drawer" data-page={of} data-pane={shown}>
      <DrawerTabs panes={PANES} shown={shown} label={LIVE_GEAR} kind="live" of={of} onChoose={now.choose} />
      <div role="tabpanel" id={`live-${shown}-${of}`} aria-labelledby={`live-pane-${shown}-${of}`}>
        {shown === 'settings' ? <Settings now={now} /> : <Details now={now} />}
      </div>
    </div>
  );
}

/** How it is shown here: at the width of a phone, a tablet, or the room there is. */
function Settings({ now }: { now: LiveSaid }) {
  return (
    <dl class="topic-details-list live-settings">
      <dt id={`live-width-${now.project}-${now.path}`}>Shown at</dt>
      <dd>
        <div class="pills" role="radiogroup" aria-labelledby={`live-width-${now.project}-${now.path}`}>
          {WIDTHS.map((one) => (
            <button key={one.name} type="button" role="radio" aria-checked={one.name === now.width} title={one.says} onClick={() => now.onWidth(one.name)}>
              {one.label}
            </button>
          ))}
        </div>
      </dd>
    </dl>
  );
}

/** What it is: where, how big, when it was changed, and where it is served. */
function Details({ now }: { now: LiveSaid }) {
  const { project, path } = now;
  const edited = useFileEdited(project, path, null);
  const entry = (trees.value[project] ?? []).find((one) => one.path === path);
  const served = `${location.origin}${servedAt(project, path)}`;
  return (
    <dl class="topic-details-list live-details">
      <dt>In</dt>
      <dd>{projectName(project)}</dd>
      <dt>Path</dt>
      <dd>
        <code>{path}</code>
      </dd>
      {entry && (
        <>
          <dt>Size</dt>
          <dd>{fileSize(entry.size)}</dd>
        </>
      )}
      {edited && (
        <>
          <dt>Changed</dt>
          <dd>{saidOf(edited).whole}</dd>
        </>
      )}
      <dt>Served at</dt>
      <dd>
        <code>{served}</code>
        <span class="faint">for whoever is signed in and may read this project</span>
      </dd>
    </dl>
  );
}
