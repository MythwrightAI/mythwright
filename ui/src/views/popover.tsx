// A small panel over the page, under what opened it (card 811): the Design
// page's token editors and its canvas's page picker. It is no part of the
// layout, so nothing moves as it opens; it is put wholly in the window
// (`placed`), on a phone as wide as the window. Escape, or a press outside
// it, closes it (`onClose`) and gives the keyboard back to what opened it;
// Tab goes round what is in it, which has the keyboard as it opens.
//
// Escape is the panel's alone while it is open: what it lies over (the
// canvas, a drawer) would hear the same key.

import type { ComponentChildren } from 'preact';
import { createPortal } from 'preact/compat';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { placed } from '../icons.ts';
import { phone } from '../phone.ts';
import { tabRound } from '../ui.tsx';

export interface PopoverProps {
  /** What opened it, which it is put under and which has the keyboard back as it closes. */
  opener: { current: HTMLElement | null };
  /** What it is, for whatever reads the page out. */
  label: string;
  class?: string;
  /** How wide it is where the window has the room. */
  width?: number;
  /** Left by Escape or a press outside. */
  onClose: () => void;
  /** What has the keyboard as it opens, found in it: its first field or button where none is said. */
  first?: string;
  children: ComponentChildren;
}

export function Popover({ opener, label, class: more, width = 280, onClose, first, children }: PopoverProps) {
  const panel = useRef<HTMLDivElement>(null);
  const [place, setPlace] = useState<{ left: number; top: number; width: number } | null>(null);
  const where = () => {
    const box = panel.current?.getBoundingClientRect();
    const wide = phone.value || window.innerWidth < width + 32 ? window.innerWidth - 16 : width;
    const at = opener.current?.getBoundingClientRect() ?? { left: 8, top: 8, bottom: 8 };
    return { width: wide, ...placed(at, { width: wide, height: Math.min(box?.height ?? 0, window.innerHeight - 16) }, { width: window.innerWidth, height: window.innerHeight }) };
  };
  useLayoutEffect(() => setPlace(where()), []);
  const shown = place !== null;
  useLayoutEffect(() => {
    if (!shown || !panel.current) return;
    const to = panel.current.querySelector<HTMLElement>(first ?? 'input, select, textarea, button');
    to?.focus({ preventScroll: true });
    if (to instanceof HTMLInputElement && to.type === 'text') to.select();
  }, [shown]);
  const closing = useRef(onClose);
  closing.current = onClose;
  useEffect(() => {
    const inside = (target: EventTarget | null) => target instanceof Node && (panel.current?.contains(target) || opener.current?.contains(target));
    const away = (event: Event) => {
      if (!inside(event.target)) closing.current();
    };
    const key = (event: KeyboardEvent) => {
      // A field that puts back what is typed in it on Escape (a name being written) hears it first.
      if (event.key !== 'Escape' || (event.target instanceof HTMLElement && event.target.closest('[data-own-escape]'))) return;
      event.preventDefault();
      event.stopPropagation();
      closing.current();
      opener.current?.focus({ preventScroll: true });
    };
    const put = (event: Event) => {
      if (event.type === 'scroll' && event.target instanceof Node && panel.current?.contains(event.target)) return;
      setPlace(where());
    };
    window.addEventListener('pointerdown', away, true);
    window.addEventListener('keydown', key, true);
    window.addEventListener('resize', put);
    window.addEventListener('scroll', put, true);
    return () => {
      window.removeEventListener('pointerdown', away, true);
      window.removeEventListener('keydown', key, true);
      window.removeEventListener('resize', put);
      window.removeEventListener('scroll', put, true);
    };
  }, []);
  return createPortal(
    <div
      ref={panel}
      class={`popover ${more ?? ''}`}
      role="dialog"
      aria-label={label}
      style={place ? `left:${place.left}px;top:${place.top}px;width:${place.width}px` : `visibility:hidden;width:${width}px`}
      onKeyDown={(event) => panel.current && tabRound(event, panel.current)}
    >
      {children}
    </div>,
    document.body,
  );
}
