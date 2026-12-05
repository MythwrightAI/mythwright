// A project's page, run live: an `.html` file of a project opened as the
// page it is, in a tab of its own (`PageView`) or drawn among the words of
// a document or a topic whose line is nothing but a link to it
// (`PageAmong`). Either way it is the same frame (`LiveFrame`).
//
// A page is somebody's, or an agent's, and its scripts run. It is served
// by the daemon through a way in that is its reader's (`api.pageWay`),
// with what it uses from anywhere in the project, and the frame is a
// place of its own: `sandbox` without `allow-same-origin`, here and in
// the policy every file of it is sent with, so it has no cookie, no
// storage and no way to this page, and fetches from its way in alone, so
// nothing of the daemon's API is asked as whoever looks at it.

import { useEffect, useRef, useState } from 'preact/hooks';
import { api, shown as saying } from '../api.ts';
import { coalesce } from '../events.ts';
import { CHANGES, EMBED_HEIGHT, heldHeight, keptAs, redraws, renewIn, servedAt } from '../livepage.ts';
import { widthCalled } from '../mockups.ts';
import { drawer, openFolder, openTab, projectName } from '../store.ts';
import { goneBy } from '../drawerkept.ts';
import { useEvents } from '../ui.tsx';
import { hello, heardAt, simHeard } from '../simframes.ts';
import { stateSaid } from '../simproto.ts';
import { LinkButton, PinButton, Titled } from './pagehead.tsx';
import { DrawerGear, openPageDrawer, pageOfDrawer, PageTop, useDrawerGoesWith } from './pagetop.tsx';
import { forgetLivePage, LIVE_GEAR, LiveDrawer, sayLivePage } from './livedrawer.tsx';
import type { LivePane } from './livedrawer.tsx';
import { useKept } from './returned.tsx';

/** How many times a page of a project has been asked to be drawn again since it was shown: by Reload, or by a file it may be made of changing. */
export function useDrawn(project: string): [number, () => void] {
  const [drawn, setDrawn] = useState(0);
  const again = useRef(coalesce(() => setDrawn((was) => was + 1), 250));
  useEvents(CHANGES, (event) => redraws(event, project) && again.current(), [project]);
  return [drawn, () => setDrawn((was) => was + 1)];
}

/**
 * A page, in a frame that is a place of its own, from a way in asked for
 * as it is shown and asked again as it is drawn again (so that one that
 * ran out while it was open is not what is drawn again). A way in lasts a
 * while and is kept by the daemon in memory alone: what the page fetches
 * after its way in ran out, or after the daemon started again, is refused,
 * and drawn again then it came without its scripts and styles. So before
 * its own runs out (`renewIn`) the page has the daemon keep it on, and goes
 * on running as it was (a simulation left running went back to its start
 * every hour, under a new one each time: card 703); and whenever the daemon
 * has started again (`system.started`, a stored event a page cut off
 * meanwhile is told as its stream resumes), when the one it held is gone, it
 * is given a new one and drawn again under it.
 */
export function LiveFrame({ project, path, drawn, height }: { project: string; path: string; drawn: number; height?: number }) {
  const { way, why } = useWayIn((holds) => api.pageWay(project, path, holds), [project, path, drawn]);
  const style = height ? { height: `${height}px` } : undefined;
  if (why) return <div class="live-missing faint" style={style}>{why}</div>;
  if (!way) return <div class="live-missing faint" style={style}>Opening</div>;
  // Under a new way in it is another frame, drawn from the start; under the same one, as it was.
  // Asked as it loads whether it follows the protocol it may be played by keys in (`simproto.ts`).
  return <iframe key={`${way}:${drawn}`} class="live-frame" title={`${path} running`} sandbox="allow-scripts allow-forms allow-modals" src={way} style={style} onLoad={(event) => hello(event.currentTarget)} />;
}

/**
 * A way in, asked by `ask` as it is first wanted and whenever `asked`
 * changes, and again before it runs out and whenever the daemon has started
 * again (`LiveFrame` says why): where it is, or why it could not be had.
 * Asked again, it is handed the one it holds (`holds`), which the daemon
 * keeps on where it still can: the same way in, lasting longer, so that a
 * frame keyed by it is not drawn again. A mockup's frame is shown through
 * one the same way.
 */
export function useWayIn(ask: (holds?: string) => Promise<{ path: string; left: number }>, asked: unknown[]): { way: string | null; why: string } {
  const [way, setWay] = useState<{ path: string; left: number } | null>(null);
  const [why, setWhy] = useState('');
  const [renewed, setRenewed] = useState(0);
  const renew = () => setRenewed((was) => was + 1);
  // What it holds as it asks: read when it asks, not as it was when the asking was made.
  const holding = useRef<string | undefined>(undefined);
  holding.current = way?.path;
  // And where the stream says it may have missed something, the daemon may have started again meanwhile.
  useEvents(['system.started'], renew, [], renew);
  useEffect(() => {
    let live = true;
    setWhy('');
    ask(holding.current).then(
      (found) => live && setWay({ path: found.path, left: found.left }),
      (failed: unknown) => live && setWhy(failed instanceof Error ? failed.message : String(failed)),
    );
    return () => {
      live = false;
    };
  }, [...asked, renewed]);
  useEffect(() => {
    const wait = way ? renewIn(way.left) : null;
    if (wait === null) return;
    const timer = window.setTimeout(renew, wait);
    return () => window.clearTimeout(timer);
  }, [way]);
  return { way: way?.path ?? null, why };
}

/** Where a page is in its project: the project and each folder open the project's files there, and the file's name opens its source. */
function Place({ project, path }: { project: string; path: string }) {
  const parts = path.split('/');
  const name = parts.pop() ?? path;
  return (
    <span class="crumbs truncate live-place">
      <button class="ghost link" onClick={() => openFolder(project, '')}>
        {projectName(project)}
      </button>
      {parts.map((part, index) => (
        <span key={index}>
          {' / '}
          <button class="ghost link" onClick={() => openFolder(project, parts.slice(0, index + 1).join('/'))}>
            {part}
          </button>
        </span>
      ))}
      {' / '}
      <button class="ghost link live-file" title={`Its source: ${path}`} onClick={() => openTab({ kind: 'file', project, path })}>
        {name}
      </button>
    </span>
  );
}

/** Opens a page by itself, in a tab of the browser's own: its served address, for whoever is signed in there. */
function openApart(project: string, path: string): void {
  window.open(saying(servedAt(project, path)), '_blank', 'noopener');
}

/**
 * A page of a project in a tab, with the top row a page of a wiki has (`pagetop.tsx`): where it is at the left; Reload,
 * Source and Open in a browser tab, its address and its pin at the right, and the gear, which opens its drawer at
 * Settings (at the width of a phone, a tablet or the room there is, kept by the tab) and Details (`livedrawer.tsx`).
 */
export function PageView({ project, path }: { project: string; path: string }) {
  const [drawn, again] = useDrawn(project);
  const [width, setWidth] = useKept('live.width', 'whole');
  const [pane, setPane] = useKept<LivePane>('live.pane', 'settings');
  const across = widthCalled(width).across;
  const of = `page:${project}:${path}`;
  const open = pageOfDrawer(drawer.value) === of;
  useDrawerGoesWith(of);
  const openAt = (at: LivePane) => {
    setPane(at);
    if (!open) openPageDrawer(of, { title: path.split('/').pop() ?? path, body: () => <LiveDrawer key={of} of={of} />, gone: goneBy(() => api.fileThere(project, path)) });
  };
  // What it has said to its drawer, as it is drawn.
  useEffect(() => sayLivePage(of, { project, path, pane, choose: setPane, width, onWidth: setWidth }));
  // Let go of as it goes: what it said holds what it draws.
  useEffect(() => () => forgetLivePage(of), [of]);
  const tab = { kind: 'livepage', project, path } as const;
  return (
    <div class="split live-page">
      <PageTop
        class="live-top"
        where={
          <Titled>
            <Place project={project} path={path} />
            <span class="faint">running{across ? ` · ${widthCalled(width).label}` : ''}</span>
          </Titled>
        }
      >
        <button type="button" class="ghost" title="Run it again from the start, as its files are now" onClick={again}>
          Reload
        </button>
        <button type="button" class="ghost" title={`Its source, to read and write in: ${path}`} onClick={() => openTab({ kind: 'file', project, path })}>
          Source
        </button>
        <button type="button" class="ghost" title={`Open it by itself, in a tab of the browser's own: ${location.origin}${servedAt(project, path)}, for whoever is signed in and may read this project`} onClick={() => openApart(project, path)}>
          Open in a browser tab
        </button>
        <LinkButton tab={tab} />
        <PinButton tab={tab} />
        <DrawerGear open={open} label={LIVE_GEAR} onPress={() => (open ? (drawer.value = null) : openAt(pane))} />
      </PageTop>
      <div class="live-stage">
        <div class="live-holder" style={{ width: across ? `${across}px` : '100%' }}>
          <LiveFrame project={project} path={path} drawn={drawn} />
        </div>
      </div>
    </div>
  );
}

function keptHeight(key: string): number | null {
  try {
    const said = Number(localStorage.getItem(key));
    return Number.isFinite(said) && said > 0 ? heldHeight(said) : null;
  } catch {
    return null;
  }
}

function keepHeight(key: string, height: number): void {
  try {
    localStorage.setItem(key, String(height));
  } catch {
    /* not kept: it is as tall as it was asked to be the next time */
  }
}

/**
 * A page drawn among the words of a document or a topic, where a line is
 * nothing but a link to it: a bar over it (where it is, Reload, Open in
 * a tab) and the page as tall as its link says (`?h=`), as its reader
 * last made it, or 640. Its foot is dragged, or moved by the arrows, to
 * make it taller or shorter, kept in this browser for that page where it
 * is drawn (`where`).
 */
export function PageAmong({ project, path, height, where }: { project: string; path: string; height: number | null; where: string }) {
  const [drawn, again] = useDrawn(project);
  const key = keptAs(project, path, where);
  const [tall, setTall] = useState(() => keptHeight(key) ?? height ?? EMBED_HEIGHT);
  const held = useRef<{ from: number; was: number } | null>(null);
  const [holding, setHolding] = useState(false);
  const set = (next: number, keep: boolean) => {
    const at = heldHeight(next);
    setTall(at);
    if (keep) keepHeight(key, at);
  };
  // What it said of itself where it follows the protocol, drawn in its bar; it is played by keys where the keyboard is on it.
  const holder = useRef<HTMLDivElement>(null);
  void simHeard.value;
  const sim = heardAt(holder.current);
  return (
    <div
      class={`live-among${holding ? ' held' : ''}`}
      data-page={`${project}:${path}`}
      contentEditable={false}
      ref={holder}
      tabIndex={0}
      data-keys-apart=""
      role="group"
      aria-label={`${path} running${sim ? ', played by keys' : ''}`}
    >
      <div class="live-bar">
        <Place project={project} path={path} />
        <span class="grow" />
        {sim && (
          <span class="sim-said faint" aria-live="polite">
            {stateSaid(sim.state)}
          </span>
        )}
        <button type="button" class="ghost" title="Run it again from the start, as its files are now" onClick={again}>
          Reload
        </button>
        <button type="button" class="ghost" title="Open it in a tab of its own, with its widths and its source" onClick={() => openTab({ kind: 'livepage', project, path })}>
          Open in a tab
        </button>
      </div>
      <LiveFrame project={project} path={path} drawn={drawn} height={tall} />
      <div
        class="live-foot"
        role="separator"
        aria-orientation="horizontal"
        aria-label="How tall the page is"
        aria-valuenow={tall}
        tabIndex={0}
        title="Drag to make it taller or shorter"
        onPointerDown={(event) => {
          event.preventDefault();
          event.currentTarget.setPointerCapture(event.pointerId);
          held.current = { from: event.clientY, was: tall };
          setHolding(true);
        }}
        onPointerMove={(event) => held.current && set(held.current.was + event.clientY - held.current.from, false)}
        onPointerUp={(event) => {
          if (held.current) set(held.current.was + event.clientY - held.current.from, true);
          held.current = null;
          setHolding(false);
        }}
        onPointerCancel={() => {
          if (held.current) set(held.current.was, false);
          held.current = null;
          setHolding(false);
        }}
        onKeyDown={(event) => {
          const step = event.key === 'ArrowDown' ? 40 : event.key === 'ArrowUp' ? -40 : 0;
          if (!step) return;
          event.preventDefault();
          set(tall + step, true);
        }}
      />
    </div>
  );
}
