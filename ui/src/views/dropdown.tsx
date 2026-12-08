// A panel that drops down under what opened it, as a view's Filter and Sort
// open theirs: over the page from the frame (the page's head scrolls, and would
// cut it off), under the button or over it where there is no room under, never
// past the window's edge (`placed`), and moved with it as the window changes.
// It is a dialog: it takes the keyboard as it is drawn, keeps Tab inside
// itself, and is put away by Escape or a press outside, giving the keyboard
// back to what opened it. What is in it is somebody else's: an editor that a
// line of a panel can draw as well.

import type { ComponentChildren } from 'preact';
import { createPortal } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { placed } from '../icons.ts';

/** What can take the keyboard inside a box, in the order Tab goes. */
export const TAKES = 'button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

interface Props {
  /** What opened it: it is put under it, and has the keyboard back as it goes. */
  opener: HTMLElement;
  label: string;
  /** How wide it is at most; on a phone, the window less its edges. */
  width: number;
  onClose: () => void;
  /** Something about what it shows: put again where it fits whenever this changes. */
  shows?: string;
  /** Which of the things it shows in turn it shows now (a list, then an editor): each takes the keyboard as it comes. */
  step?: string;
  /** As wide as what it holds, `width` at most, where what it holds says how wide it is (a view's sorts, card 1062). */
  fit?: boolean;
  children: ComponentChildren;
}

export function Dropdown({ opener, label, width, onClose, shows = '', step = '', fit = false, children }: Props) {
  const box = useRef<HTMLDivElement>(null);
  const [place, setPlace] = useState<{ left: number; top: number; most: number } | null>(null);
  const wide = Math.min(width, window.innerWidth - 16);
  const put = () => {
    const at = opener.getBoundingClientRect();
    const whole = box.current?.scrollHeight ?? 0;
    // Under or over, whichever has more room, and no taller than that: past it, it scrolls in itself.
    const most = Math.max(window.innerHeight - at.bottom - 12, at.top - 12, 160);
    // As wide as it is drawn, where it is as wide as what it holds.
    const across = fit ? Math.min(wide, box.current?.offsetWidth ?? wide) : wide;
    setPlace({ ...placed(at, { width: across, height: Math.min(whole, most) }, { width: window.innerWidth, height: window.innerHeight }), most });
  };
  // Put where it will be before it is seen, and again as what it shows changes.
  useLayoutEffect(put, [shows, wide]);
  // It takes the keyboard as soon as it is seen (nothing hidden takes it): what asks for it first (`data-first`), else
  // the first thing that can take it; again when it opens from another place.
  const seen = place !== null;
  useLayoutEffect(() => {
    if (!seen) return;
    const first = box.current?.querySelector<HTMLElement>('[data-first]') ?? box.current?.querySelector<HTMLElement>(TAKES);
    first?.focus();
  }, [opener, seen, step]);
  // Listened for as it is drawn: Escape pressed at once is its own.
  useLayoutEffect(() => {
    const away = (event: Event) => {
      const target = event.target as Node | null;
      if (box.current?.contains(target) || opener.contains(target)) return;
      // A panel this one opened (a select's list is the browser's own and never reaches here) is its own business.
      if (target instanceof Element && target.closest('.dropdown')) return;
      onClose();
    };
    const keys = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && !event.defaultPrevented) {
        event.preventDefault();
        event.stopPropagation();
        onClose();
        opener.focus();
      }
    };
    const moved = (event: Event) => {
      if (event.type === 'scroll' && event.target instanceof Node && box.current?.contains(event.target)) return;
      put();
    };
    window.addEventListener('pointerdown', away, true);
    window.addEventListener('keydown', keys, true);
    window.addEventListener('resize', moved);
    window.addEventListener('scroll', moved, true);
    return () => {
      window.removeEventListener('pointerdown', away, true);
      window.removeEventListener('keydown', keys, true);
      window.removeEventListener('resize', moved);
      window.removeEventListener('scroll', moved, true);
    };
  }, [opener, onClose]);
  // Tab goes round inside it, as in any dialog.
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== 'Tab' || !box.current) return;
    const all = [...box.current.querySelectorAll<HTMLElement>(TAKES)].filter((one) => one.getClientRects().length > 0);
    if (all.length === 0) return;
    const at = all.indexOf(document.activeElement as HTMLElement);
    const next = event.shiftKey ? (at <= 0 ? all.length - 1 : at - 1) : at === all.length - 1 ? 0 : at + 1;
    event.preventDefault();
    all[next]!.focus();
  };
  return createPortal(
    <div
      ref={box}
      class="dropdown"
      role="dialog"
      aria-label={label}
      style={{ width: fit ? 'max-content' : `${wide}px`, maxWidth: `${wide}px`, left: `${place?.left ?? 0}px`, top: `${place?.top ?? 0}px`, maxHeight: place ? `${place.most}px` : undefined, visibility: place ? 'visible' : 'hidden' }}
      onKeyDown={onKeyDown}
    >
      {children}
    </div>,
    document.body,
  );
}
