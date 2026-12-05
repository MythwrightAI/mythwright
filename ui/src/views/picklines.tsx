// A dialog that asks first what is to be added, then what that one asks: "pick, then fill" (card 829; the owner chose it
// for Add or invite channel member, and the Agents tab's Add agent is the same where it has two ways). The first step is
// a short list, a line for each thing that can be added (its mark, its title, a line under it, and a chevron), picked by
// a press or by the figure keys, 1 the first; the second is the line's form in the same dialog under the line's title,
// with a way back to the list that keeps what was typed (`Kept`). Nothing picked is tinted or bordered in the accent:
// the lines are the page's own greys, and only a form's primary button is the accent.

import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef } from 'preact/hooks';
import { typingIn } from '../keyed.ts';
import { classes } from '../util.ts';
import { signs } from './signs.tsx';
import { useAwayRef } from '../away.ts';

/** A line to pick: what it is known by, its mark, its title and a line under it; `apart` draws a rule over it. */
export interface Pickable<K extends string> {
  key: K;
  mark: ComponentChildren;
  title: string;
  says: string;
  apart?: boolean;
}

/** The lines to pick from, the keyboard on `first` (the line picked before, coming back to them), each picked by its figure too. */
export function PickLines<K extends string>({ lines, label, onPick, first }: { lines: Pickable<K>[]; label: string; onPick: (key: K) => void; first?: K | null }) {
  const awayRef = useAwayRef();
  const list = useRef<HTMLDivElement>(null);
  // The keyboard on the line picked before, or the first: the dialog is then gone through by Tab and the arrows as a list is.
  useLayoutEffect(() => {
    const at = list.current?.querySelector<HTMLButtonElement>(first ? `[data-line="${first}"]` : '.pick-line');
    at?.focus({ preventScroll: true });
  }, []);
  // Heard from the frame the lines are drawn in, as the keyboard comes to them: an effect after the paint missed a figure
  // pressed straight after coming back to them.
  useLayoutEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (awayRef.current) return;
      if (event.ctrlKey || event.altKey || event.metaKey || event.defaultPrevented || typingIn(event.target)) return;
      const nth = /^[1-9]$/.test(event.key) ? Number(event.key) - 1 : -1;
      if (nth >= 0 && lines[nth]) {
        event.preventDefault();
        onPick(lines[nth]!.key);
        return;
      }
      if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
      const all = [...(list.current?.querySelectorAll<HTMLButtonElement>('.pick-line') ?? [])];
      const now = all.indexOf(document.activeElement as HTMLButtonElement);
      const next = all[(now + (event.key === 'ArrowDown' ? 1 : all.length - 1)) % all.length];
      if (!next) return;
      event.preventDefault();
      next.focus();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [lines.map((one) => one.key).join()]);
  return (
    <div class="pick-lines" role="group" aria-label={label} ref={list}>
      {lines.map((one, at) => (
        <button key={one.key} type="button" class={classes('pick-line', one.apart && 'apart')} data-line={one.key} aria-keyshortcuts={at < 9 ? String(at + 1) : undefined} onClick={() => onPick(one.key)}>
          <span class="pick-mark" aria-hidden="true">
            {one.mark}
          </span>
          <span class="pick-words">
            <strong>{one.title}</strong>
            <span class="muted">{one.says}</span>
          </span>
          <span class="pick-go" aria-hidden="true">
            ›
          </span>
        </button>
      ))}
    </div>
  );
}

/** The head of the second step: the line's title, with the way back to the lines where there was more than one. */
export function FillHead({ title, onBack }: { title: string; onBack?: () => void }) {
  return (
    <div class="fill-head">
      {onBack && (
        <button type="button" class="ghost icon fill-back" aria-label="Back to what to add" title="Back to what to add" onClick={onBack}>
          {signs.back(16)}
        </button>
      )}
      <h2>{title}</h2>
    </div>
  );
}

/**
 * The forms of the lines picked so far, the one at `at` shown: each is kept on the page once it was first shown, so that
 * going back to the lines and picking it again finds what was typed in it.
 */
export function Kept<K extends string>({ seen, at, form }: { seen: K[]; at: K | null; form: (key: K) => ComponentChildren }) {
  return (
    <>
      {seen.map((key) => (
        <div key={key} class="fill-form" data-line={key} hidden={key !== at}>
          {form(key)}
        </div>
      ))}
    </>
  );
}
