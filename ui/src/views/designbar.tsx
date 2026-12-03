// The one bar across the top of a project's Design page (card 811): what
// the page is called at its left, the switch between its Canvas, Library
// and Site at its middle, and the page's own buttons (its address, its
// pin, its menu) at its right; on the Canvas, the canvas's tools beside
// them, as quiet drawings with no box, each saying its name and its keys
// when pointed at. Figma's top bar is the model: the board under it takes
// the rest of the page, and nothing of the page has a band of its own.
//
// The switch is a row of tabs drawn as pills in one rounded holder: the
// arrows move along it and choose, as a row of tabs does; the chosen one
// is filled grey. At a phone's width the bar is two lines (what the page
// is called and its buttons, then the tools and the switch), and the
// tools used less are put in the menu of its "…", so nothing wraps.

import type { ComponentChildren, RefObject } from 'preact';
import { offer, offeredBy, putAway } from './rowmenu.tsx';
import type { Offered } from './rowmenu.tsx';
import { signs } from './signs.tsx';

export type DesignPart = 'canvas' | 'library' | 'site';
const PARTS: [DesignPart, string][] = [
  ['canvas', 'Canvas'],
  ['library', 'Library'],
  ['site', 'Site'],
];

/** The Canvas, Library and Site, as pills in one holder, a row of tabs to the keys. */
export function DesignSwitch({ showing, onPart }: { showing: DesignPart; onPart: (part: DesignPart) => void }) {
  const keyed = (event: KeyboardEvent) => {
    const step = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0;
    const to = event.key === 'Home' ? 0 : event.key === 'End' ? PARTS.length - 1 : step ? (PARTS.findIndex(([one]) => one === showing) + step + PARTS.length) % PARTS.length : -1;
    if (to < 0) return;
    event.preventDefault();
    onPart(PARTS[to]![0]);
    // The tab chosen has the keyboard once it is drawn chosen: in the bar of the part it shows, which is another bar
    // than this one where the Canvas is left or come to (the canvas draws its own).
    const page = (event.currentTarget as HTMLElement).closest('.design-page')?.parentElement;
    requestAnimationFrame(() => page?.querySelector<HTMLElement>(`.design-switch [data-part="${PARTS[to]![0]}"]`)?.focus());
  };
  return (
    <div class="design-switch" role="tablist" aria-label="Design" onKeyDown={keyed}>
      {PARTS.map(([part, label]) => (
        <button key={part} type="button" role="tab" data-part={part} aria-selected={showing === part} tabIndex={showing === part ? 0 : -1} onClick={() => onPart(part)}>
          {label}
        </button>
      ))}
    </div>
  );
}

/** What the page puts in the bar wherever it is drawn: what it is called, the switch, and its own buttons. */
export interface Chrome {
  title: ComponentChildren;
  switcher: ComponentChildren;
  acts: ComponentChildren;
}

/** The bar: `start` and `end` are the tools of what is shown, beside what the page is called and its buttons. */
export function DesignBar({ chrome, start, end }: { chrome: Chrome; start?: ComponentChildren; end?: ComponentChildren }) {
  return (
    <div class="design-bar">
      <div class="design-bar-start">
        <div class="design-bar-title">{chrome.title}</div>
        {start && <div class="design-bar-tools">{start}</div>}
      </div>
      <div class="design-bar-middle">{chrome.switcher}</div>
      <div class="design-bar-end">
        {end && <div class="design-bar-tools design-bar-tools-end">{end}</div>}
        <div class="design-bar-acts">{chrome.acts}</div>
      </div>
    </div>
  );
}

/** A menu opened under the button pressed; pressed again, put away. */
function opens(label: string, items: () => Offered[]) {
  return (event: MouseEvent) => {
    const from = event.currentTarget as HTMLElement;
    if (offeredBy(from)) return putAway();
    const at = from.getBoundingClientRect();
    offer({ x: at.left, y: at.bottom + 4 }, items(), { from, label });
  };
}

export interface CanvasToolsProps {
  /** Does a command by name. */
  act: (id: string) => void;
  /** A command's title, as the palette says it. */
  titleOf: (id: string) => string;
  /** A command's title and its keys bound now, as its tip says it. */
  said: (id: string) => string;
  /** A command's keys bound now, as a menu's line says them. */
  keysOf: (id: string) => string | undefined;
  writes: boolean;
  theme: 'light' | 'dark';
  mode: 'design' | 'prototype';
  minimap: boolean;
  commenting: boolean;
  /** Which panel is open beside the board. */
  panel: 'comments' | 'versions' | null;
  breakpoints: boolean;
  /** Nodes are selected that the designer may be asked to change. */
  selection: boolean;
  versions: boolean;
  /** Where the zoom's words are painted as the board moves, by the canvas and not drawn again. */
  zoomSaid: RefObject<HTMLSpanElement | null>;
  /** Who else has the canvas open. */
  faces: ComponentChildren;
  /** How the designer's latest cards stand. */
  asks: ComponentChildren;
}

/** The canvas's tools, for the start of the bar and its end. */
export function canvasTools(props: CanvasToolsProps): { start: ComponentChildren; end: ComponentChildren } {
  const { act, titleOf, said, keysOf, writes, theme, mode } = props;
  const line = (id: string, label = titleOf(id), more: Partial<Offered> = {}): Offered => ({ label, hint: keysOf(id), act: () => act(id), ...more });
  const tool = (id: string, sign: ComponentChildren, more: { pressed?: boolean; label?: string; class?: string } = {}) => (
    <button type="button" class={`ghost icon design-tool ${more.class ?? ''}`} title={said(id)} aria-label={more.label ?? titleOf(id)} aria-pressed={more.pressed} onClick={() => act(id)}>
      {sign}
    </button>
  );
  const adds = (): Offered[] => [
    line('canvas.add-phone', 'Phone'),
    line('canvas.add-tablet', 'Tablet'),
    line('canvas.add-desktop', 'Desktop'),
    ...(props.breakpoints ? [line('canvas.add-breakpoints', 'At every breakpoint')] : []),
    line('canvas.add-page', 'Page', { apart: true }),
  ];
  const zooms = (): Offered[] => [
    line('canvas.zoom-in'),
    line('canvas.zoom-out'),
    line('canvas.zoom-fit', undefined, { apart: true }),
    line('canvas.zoom-selection'),
    line('canvas.zoom-actual'),
  ];
  // What is put in the "…" at a phone's width: everything the bar has but adding a frame, the switch and Play.
  const more = (): Offered[] => [
    line('canvas.toggle-prototype', mode === 'prototype' ? 'Design' : 'Prototype', { on: () => mode === 'prototype' }),
    line('canvas.toggle-minimap', 'Minimap', { on: () => props.minimap }),
    line('canvas.toggle-theme', theme === 'light' ? 'Draw in dark' : 'Draw in light'),
    ...(writes ? [line('design.comment', 'Comment', { apart: true })] : []),
    line('canvas.toggle-comments', 'Comments', writes ? {} : { apart: true }),
    ...(props.versions ? [line('canvas.toggle-versions', 'Versions')] : []),
    ...(writes ? [line('design.ask', 'Ask designer', { apart: true })] : []),
    ...(writes && props.selection ? [line('design.change-selection', 'Change the selection with the designer')] : []),
    ...zooms().map((one, at) => ({ ...one, apart: at === 0 })),
  ];
  const start = (
    <>
      {writes && (
        <button type="button" class="ghost design-tool design-add" title="Add a frame or a page" aria-label="Add a frame" aria-haspopup="menu" onClick={opens('Add a frame', adds)}>
          {signs.frame()}
          {signs.chevron()}
        </button>
      )}
      <span class="design-roomy">
        {tool('canvas.toggle-prototype', signs.prototype(), { pressed: mode === 'prototype' })}
        {tool('canvas.toggle-minimap', signs.minimap(), { pressed: props.minimap })}
        {tool('canvas.toggle-theme', theme === 'light' ? signs.moon() : signs.sun())}
      </span>
    </>
  );
  const end = (
    <>
      {props.faces}
      <span class="design-roomy">
        {writes && tool('design.comment', signs.comment(), { pressed: props.commenting, label: 'Comment' })}
        {tool('canvas.toggle-comments', signs.chat(), { pressed: props.panel === 'comments' })}
        {props.versions && tool('canvas.toggle-versions', signs.clock(), { pressed: props.panel === 'versions' })}
      </span>
      {props.asks}
      <span class="design-roomy">
        {writes && (
          <button
            type="button"
            class="ghost design-pill"
            title={props.selection ? 'Ask the designer for something new, or to change what is selected' : said('design.ask')}
            aria-label={titleOf('design.ask')}
            aria-haspopup={props.selection ? 'menu' : undefined}
            onClick={props.selection ? opens('Ask the designer', () => [line('design.ask', 'Something new'), line('design.change-selection', 'Change the selection')]) : () => act('design.ask')}
          >
            Ask designer
          </button>
        )}
      </span>
      {tool('canvas.play', signs.play())}
      <span class="design-zoom design-roomy" role="group" aria-label="Zoom">
        {tool('canvas.zoom-out', '−')}
        <button type="button" class="ghost design-tool design-zoom-at" title="Zoom to fit, to the selection or to 100%" aria-label="Zoom" aria-haspopup="menu" onClick={opens('Zoom', zooms)}>
          <span ref={props.zoomSaid} class="canvas-zoom" aria-live="off" />
        </button>
        {tool('canvas.zoom-in', '+')}
      </span>
      <button type="button" class="ghost icon design-tool design-more" title="More" aria-label="More of the canvas" aria-haspopup="menu" onClick={opens('More of the canvas', more)}>
        {signs.dots()}
      </button>
    </>
  );
  return { start, end };
}
