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
import { CHANGES, EMBED_HEIGHT, heldHeight, keptAs, redraws, servedAt } from '../livepage.ts';
import { WIDTHS, widthCalled } from '../mockups.ts';
import { openFolder, openTab, projectName } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { Titled } from './pagehead.tsx';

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
 * ran out while it was open is not what is drawn again).
 */
export function LiveFrame({ project, path, drawn, height }: { project: string; path: string; drawn: number; height?: number }) {
  const [way, setWay] = useState<string | null>(null);
  const [why, setWhy] = useState('');
  useEffect(() => {
    let live = true;
    setWhy('');
    api.pageWay(project, path).then(
      (found) => live && setWay(found.path),
      (failed: unknown) => live && setWhy(failed instanceof Error ? failed.message : String(failed)),
    );
    return () => {
      live = false;
    };
  }, [project, path, drawn]);
  const style = height ? { height: `${height}px` } : undefined;
  if (why) return <div class="live-missing faint" style={style}>{why}</div>;
  if (!way) return <div class="live-missing faint" style={style}>Opening</div>;
  return <iframe key={`${way}:${drawn}`} class="live-frame" title={`${path} running`} sandbox="allow-scripts allow-forms allow-modals" src={way} style={style} />;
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

/** A page of a project in a tab, at the width of a phone, a tablet or the room there is. */
export function PageView({ project, path }: { project: string; path: string }) {
  const [drawn, again] = useDrawn(project);
  const [width, setWidth] = useState('whole');
  const across = widthCalled(width).across;
  return (
    <div class="split">
      <div class="view-head live-head">
        <Titled>
          <Place project={project} path={path} />
          <span class="faint">running</span>
        </Titled>
        <span class="grow" />
        <div class="pills" role="radiogroup" aria-label="How wide it is shown">
          {WIDTHS.map((one) => (
            <button key={one.name} role="radio" aria-checked={one.name === width} title={one.says} onClick={() => setWidth(one.name)}>
              {one.label}
            </button>
          ))}
        </div>
        <button class="ghost" title="Run it again from the start, as its files are now" onClick={again}>
          Reload
        </button>
        <button class="ghost" title={`Its source, to read and write in: ${path}`} onClick={() => openTab({ kind: 'file', project, path })}>
          Source
        </button>
        <button class="ghost" title={`Open it by itself, in a tab of the browser's own: ${location.origin}${servedAt(project, path)}, for whoever is signed in and may read this project`} onClick={() => openApart(project, path)}>
          Open in a browser tab
        </button>
      </div>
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
  return (
    <div class={`live-among${holding ? ' held' : ''}`} data-page={`${project}:${path}`} contentEditable={false}>
      <div class="live-bar">
        <Place project={project} path={path} />
        <span class="grow" />
        <button type="button" class="ghost" title="Run it again from the start, as its files are now" onClick={again}>
          Reload
        </button>
        <button type="button" class="ghost" title="Open it in a tab of its own, with its widths and its source" onClick={() => openTab({ kind: 'page', project, path })}>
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
