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
// it goes, so it is never lost on the way.

import { useRef } from 'preact/hooks';
import { hold, type Holding, holding, keepPlace } from '../held.ts';
import { fitSide, setSideWidth, sideKeyed, sideRange, sideWidth, USUAL_SIDE } from '../side.ts';

export function SideEdge() {
  const held = useRef<Holding | null>(null);
  const fit = (asked: number) => fitSide(asked, window.innerWidth);
  // Let go however it ends: by the pointer let go, the drag called off, or the pointer taken away by the system.
  const end = (edge: HTMLElement, how: 'letGo' | 'callOff') => {
    const holds = held.current;
    if (!holds) return;
    held.current = null;
    const width = holds[how]();
    edge.classList.remove('held');
    holding(false);
    setSideWidth(width, true);
  };
  const { least, most } = sideRange(window.innerWidth);
  return (
    <div
      class="side-edge"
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
        held.current = hold({ width: sideWidth.value, x: event.clientX, towards: 1, fit: (asked) => fitSide(asked, wide), draw: (width) => {
          shell?.style.setProperty('--side-width', `${width}px`);
          edge.setAttribute('aria-valuenow', String(width));
          keepPlace();
        } });
        edge.setPointerCapture(event.pointerId);
        edge.classList.add('held');
        holding(true);
      }}
      onPointerMove={(event) => held.current?.move(event.clientX)}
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
