// The side panel's right edge, which is dragged to make the panel wider
// or narrower. It follows the pointer wherever it goes until it is let go,
// and what it was left at is kept; pressed twice it is as wide as it
// usually is. It can be reached with the keyboard: the arrows move it a
// step, with Shift a bigger one, and Home and End put it at either end.
//
// While it is held only the panel is laid out at each frame (`held.ts`):
// it is given the width the pointer asks for, and the page beside it keeps
// the width it had and is moved across by a transform, against the
// panel's edge, which the edge's line is at. Laying the page out at every
// frame was what a drag cost beside a board of a few hundred cards or a
// long topic, and in the desktop window's WebKit, drawn without a GPU, the
// panel fell far behind the pointer. Let go, the shell is given the width
// (`--side-width`, which is not handed down to everything in the page:
// `edges.css`) and the page is laid out once, at the room left it. The
// pointer is the edge's until it is let go, wherever it goes, so it is
// never lost on the way. What is at the top right of the window is not moved
// with the page: the row of tabs there is laid out the narrower by as much
// as the page was moved, so that Help and the bell at its end stay against
// the window's buttons, and the room kept for those is moved back
// (`--side-slid`, `edges.css`; `scripts/corner.mjs`).

import { useRef } from 'preact/hooks';
import { hold, type Holding, holding } from '../held.ts';
import { fitSide, setSideWidth, sideKeyed, sideRange, sideWidth, USUAL_SIDE } from '../side.ts';

/** What the page beside the panel is while it is moved across (`edges.css`). */
const SLIDING = 'side-sliding';

/**
 * What a drag of the edge moves: the shell, the panel laid out at each frame, and the page beside it, moved by a transform;
 * and what stays where it is at the top right of the window as the page is moved, told how far it was (`--side-slid`, `edges.css`):
 * the row of tabs with Help and the bell at its end, and the room kept for the window's buttons beside it.
 */
interface Dragged {
  holding: Holding;
  shell: HTMLElement | null;
  panel: HTMLElement | null;
  page: HTMLElement | null;
  kept: HTMLElement[];
}

export function SideEdge() {
  const held = useRef<Dragged | null>(null);
  const fit = (asked: number) => fitSide(asked, window.innerWidth);
  // Let go however it ends: by the pointer let go, the drag called off, or the pointer taken away by the system.
  const end = (edge: HTMLElement, how: 'letGo' | 'callOff') => {
    const dragged = held.current;
    if (!dragged) return;
    held.current = null;
    const width = dragged.holding[how]();
    // Laid out once, at the width it came to: the shell's at once, so that the lists beside are kept in place by what is laid out now.
    dragged.shell?.style.setProperty('--side-width', `${width}px`);
    edge.style.setProperty('--side-width', `${width}px`);
    dragged.panel?.style.removeProperty('width');
    dragged.panel?.style.removeProperty('--side-width');
    dragged.page?.style.removeProperty('transform');
    dragged.page?.classList.remove(SLIDING);
    for (const one of dragged.kept) one.style.removeProperty('--side-slid');
    edge.classList.remove('held');
    holding(false);
    setSideWidth(width, true);
  };
  const { least, most } = sideRange(window.innerWidth);
  return (
    <div
      class="side-edge"
      // Its own width to stand at, whatever the shell hands down, so that it is where the panel ends in every browser.
      style={{ '--side-width': `${sideWidth.value}px` }}
      role="separator"
      aria-orientation="vertical"
      aria-label="Make the side panel wider or narrower"
      aria-valuenow={sideWidth.value}
      aria-valuemin={least}
      aria-valuemax={most}
      title="Drag to resize, double-click to reset"
      tabIndex={0}
      onPointerDown={(event) => {
        if (event.button !== 0) return;
        event.preventDefault();
        const edge = event.currentTarget;
        const shell = edge.parentElement;
        const panel = shell?.querySelector<HTMLElement>(':scope > .sidebar') ?? null;
        const page = shell?.querySelector<HTMLElement>(':scope > .main') ?? null;
        const kept = [...(page?.querySelectorAll<HTMLElement>('.panes > :is(.tabs, .placebar):has(> .tabs-tail), .panes > .tabs-corner') ?? [])];
        // The window is as wide as it is for as long as the edge is held.
        const wide = window.innerWidth;
        const from = sideWidth.value;
        const holds = hold({ width: from, x: event.clientX, towards: 1, fit: (asked) => fitSide(asked, wide), draw: (width) => {
          // The edge stands by its own width, whatever the shell hands down, so that it is where the panel ends in every browser.
          edge.style.setProperty('--side-width', `${width}px`);
          panel?.style.setProperty('width', `${width}px`);
          // And what the panel's tree is drawn by (how far in each level is: `folding.css`).
          panel?.style.setProperty('--side-width', `${width}px`);
          page?.classList.add(SLIDING);
          page?.style.setProperty('transform', `translateX(${width - from}px)`);
          for (const one of kept) one.style.setProperty('--side-slid', `${width - from}px`);
          edge.setAttribute('aria-valuenow', String(width));
        } });
        held.current = { holding: holds, shell: shell ?? null, panel, page, kept };
        edge.setPointerCapture(event.pointerId);
        edge.classList.add('held');
        holding(true);
      }}
      onPointerMove={(event) => held.current?.holding.move(event.clientX)}
      onPointerUp={(event) => end(event.currentTarget, 'letGo')}
      onPointerCancel={(event) => end(event.currentTarget, 'callOff')}
      // Where the pointer is taken from it without being let go, it is let go where it was last.
      onLostPointerCapture={(event) => end(event.currentTarget, 'letGo')}
      onDblClick={() => setSideWidth(fit(USUAL_SIDE), true)}
      onKeyDown={(event) => {
        const width = sideKeyed(event.key, event.shiftKey, sideWidth.value, window.innerWidth);
        if (width === null) return;
        event.preventDefault();
        setSideWidth(width, true);
      }}
    />
  );
}
