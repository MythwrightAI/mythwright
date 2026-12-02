// A menu by keys, wherever one is drawn: the one menu of the frame
// (`rowmenu.tsx`) and the few drawn in place beside what opens them (Add a
// view, Kind of line, Appearance). Opened by keys, the keyboard goes to its
// first line (or the one chosen); the arrows, Home and End go through its
// lines; a letter goes to the next line whose name it begins, the same
// letter again to the one after; Escape puts it away with the keyboard
// back on what opened it.

import type { RefObject } from 'preact';
import { useLayoutEffect } from 'preact/hooks';
import { byKeys } from '../modality.ts';

/** What was typed of a line's name in a menu, and until when what is typed next goes on with it. */
let typed: { text: string; until: number } | null = null;

/** A menu opened afresh begins no name typed in the one before. */
export function forgetTyped(): void {
  typed = null;
}

/** Whether a key is a letter, a figure or a sign typed by itself: what goes to a line by its name. */
export const typesName = (event: KeyboardEvent): boolean => event.key.length === 1 && event.key !== ' ' && !event.ctrlKey && !event.altKey && !event.metaKey;

/** The line of `lines` a letter typed goes to: the next whose name begins with what was typed, round again; none where none does. */
export function typedLine<T extends HTMLElement>(lines: T[], event: KeyboardEvent): T | null {
  const going = typed && typed.until > event.timeStamp;
  const text = `${going ? typed!.text : ''}${event.key.toLowerCase()}`;
  typed = { text, until: event.timeStamp + 800 };
  const at = lines.indexOf(document.activeElement as T);
  const same = [...text].every((one) => one === text[0]);
  const wanted = same ? text[0]! : text;
  const from = same || at < 0 ? at + 1 : at;
  for (let n = 0; n < lines.length; n++) {
    const line = lines[(from + n + lines.length) % lines.length]!;
    const name = (line.querySelector('.truncate, strong')?.textContent ?? line.textContent ?? '').trim().toLowerCase();
    if (name.startsWith(wanted)) return line;
  }
  return null;
}

const linesIn = (menu: HTMLElement | null) => [...(menu?.querySelectorAll<HTMLElement>('[role^="menuitem"], button') ?? [])].filter((one) => one.getClientRects().length > 0 && !(one as HTMLButtonElement).disabled);

/**
 * Keeps a menu drawn in place to the keys while it is `open`: the keyboard in it where keys opened it, its lines gone
 * through by the arrows and letters, and Escape putting it away (`close`) with the keyboard back on `from`.
 */
export function useMenuKeys(menu: RefObject<HTMLElement | null>, open: boolean, close: () => void, from: RefObject<HTMLElement | null>): void {
  useLayoutEffect(() => {
    if (!open) return;
    forgetTyped();
    if (byKeys()) {
      const give = () => {
        const lines = linesIn(menu.current);
        (lines.find((one) => one.getAttribute('aria-checked') === 'true') ?? lines[0])?.focus();
        return lines.length > 0;
      };
      if (!give()) requestAnimationFrame(give);
    }
    const onKey = (event: KeyboardEvent) => {
      const box = menu.current;
      if (!box || !box.contains(document.activeElement)) return;
      const lines = linesIn(box);
      const at = lines.indexOf(document.activeElement as HTMLElement);
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        close();
        from.current?.focus();
        return;
      }
      if (typesName(event)) {
        event.preventDefault();
        event.stopPropagation();
        typedLine(lines, event)?.focus();
        return;
      }
      const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: lines.length - 1 }[event.key];
      if (to === undefined || lines.length === 0) return;
      event.preventDefault();
      lines[(to + lines.length) % lines.length]?.focus();
    };
    // Before the keymap's keys of the page under it.
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [open]);
}
