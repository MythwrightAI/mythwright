// The side panel's right edge, which is dragged to make the panel wider
// or narrower. It follows the pointer wherever it goes until it is let go,
// and what it was left at is kept; pressed twice it is as wide as it
// usually is. It can be reached with the keyboard: the arrows move it a
// step, with Shift a bigger one, and Home and End put it at either end.
//
// While it is held the width goes straight onto the layout, once a frame
// (`held.ts`), as the one property the shell lays out by (`--side-width`,
// which is not handed down to everything in the page: `edges.css`), and is
// kept when the edge is let go: the page beside the panel is not drawn
// again on the way. The pointer is the edge's until it is let go, wherever
// it goes, so it is never lost on the way. Where the page beside cannot be
// laid out as fast as that (`held.ts`), only the edge's line moves, with
// the width said beside the pointer (`showWidth` in `held.ts`), and the panel is laid
// out once, at the width it is let go at.

import { useRef } from 'preact/hooks';
import { hold, type Holding, holding, keepPlace, showWidth, unshowWidth } from '../held.ts';
import { fitSide, setSideWidth, sideKeyed, sideRange, sideWidth, USUAL_SIDE } from '../side.ts';

export function SideEdge() {
  const held = useRef<Holding | null>(null);
  // How far down the edge the pointer is, for the width said beside it while only the line moves.
  const down = useRef(0);
  const top = useRef(0);
  const fit = (asked: number) => fitSide(asked, window.innerWidth);
  // Let go however it ends: by the pointer let go, the drag called off, or the pointer taken away by the system.
  const end = (edge: HTMLElement, how: 'letGo' | 'callOff') => {
    const holds = held.current;
    if (!holds) return;
    held.current = null;
    const width = holds[how]();
    edge.classList.remove('held');
    holding(false);
    // What the drag put on the panel goes: from here it takes the width the shell is given, as before the drag.
    for (const laid of edge.parentElement?.querySelectorAll<HTMLElement>(':scope > .sidebar, :scope > .side-leaving') ?? []) laid.style.removeProperty('--side-width');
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
        // The window is as wide as it is for as long as the edge is held.
        const wide = window.innerWidth;
        top.current = edge.getBoundingClientRect().top;
        down.current = event.clientY - top.current;
        held.current = hold({ width: sideWidth.value, x: event.clientX, towards: 1, fit: (asked) => fitSide(asked, wide), draw: (width) => {
          shell?.style.setProperty('--side-width', `${width}px`);
          // And on the few laid out by it, each its own: a browser that does not carry a change of the shell's down to
          // what takes it with `inherit` (WebKit, the desktop window's) would leave the edge where it was, where the
          // next press misses it, and the panel's tree a width behind.
          edge.style.setProperty('--side-width', `${width}px`);
          for (const laid of shell?.querySelectorAll<HTMLElement>(':scope > .sidebar, :scope > .side-leaving') ?? []) laid.style.setProperty('--side-width', `${width}px`);
          edge.setAttribute('aria-valuenow', String(width));
          keepPlace();
        }, show: (width, laid) => {
          showWidth(edge, width - laid, width, down.current);
          edge.setAttribute('aria-valuenow', String(width));
        }, unshow: () => unshowWidth(edge) });
        edge.setPointerCapture(event.pointerId);
        edge.classList.add('held');
        holding(true);
      }}
      onPointerMove={(event) => {
        if (!held.current) return;
        down.current = event.clientY - top.current;
        held.current.move(event.clientX);
      }}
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
    >
      <span class="edge-says" aria-hidden="true" />
    </div>
  );
}
