// Saying what a column and each option of a choice are (card 999,
// `described.ts`): the column's description under its name at the head of
// its menu, as Notion has a property's under its name in Edit property,
// and of an option, beside its colours, a longer name and what it means.
// Each is said for everybody by whoever may change the table's columns,
// of a declared table too (it is how the table is read, and gives
// nothing), and stands over what the table declares; written as the
// declaration says it, it is as declared again. Whoever may not reads the
// column's description there and changes nothing.
//
// It keeps nothing: each change asks the daemon, and is drawn from what
// the table then says.

import { useRef, useState } from 'preact/hooks';
import { chosenWords, fieldDescription, optionDescription, optionLabel } from '../described.ts';
import type { Field } from '../table.ts';
import { heading } from '../table.ts';

/** The most letters a description and an option's longer name have (`typed::described`). */
const LONGEST = 500;
const LONGEST_LABEL = 80;

/** Keys that are the box's own while the caret is in it: the menu's arrows and Home and End are not taken from somebody who is writing. */
const own = (event: KeyboardEvent) => {
  if (['Home', 'End', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key)) event.stopPropagation();
};

/** A box of words said once: Enter (without Shift, in a description) or the caret leaving says it, Escape leaves it as it was. */
function Words({ label, now, most, many, placeholder, onSay }: { label: string; now: string; most: number; many?: boolean; placeholder: string; onSay: (typed: string) => void }) {
  const [typed, setTyped] = useState(now);
  // Given up with Escape, or said already: what is written is not asked again as the caret leaves.
  const left = useRef(false);
  const say = () => {
    if (left.current || typed.trim() === now.trim()) return;
    left.current = true;
    onSay(typed);
  };
  const keys = (event: KeyboardEvent) => {
    own(event);
    if (event.key === 'Escape') {
      left.current = true;
      setTyped(now);
      (event.currentTarget as HTMLElement).blur();
    }
    if (event.key === 'Enter' && !(many && event.shiftKey)) {
      event.preventDefault();
      event.stopPropagation();
      say();
    }
  };
  const common = {
    class: 'describe-box',
    'aria-label': label,
    placeholder,
    value: typed,
    maxLength: most,
    onFocusIn: () => (left.current = false),
    onInput: (event: Event) => setTyped((event.currentTarget as HTMLInputElement).value),
    onKeyDown: keys,
    onFocusOut: say,
  };
  return many ? <textarea {...common} rows={2} /> : <input type="text" {...common} />;
}

/**
 * The column's description at the head of its menu: for whoever may say
 * it (`onSay`), a box under its name; for anybody else what it says,
 * where it says anything.
 */
export function ColumnDescription({ field, onSay }: { field: Field; onSay?: (description: string | null) => void }) {
  const said = fieldDescription(field) ?? '';
  if (!onSay) return said ? <div class="headmenu-describe faint">{said}</div> : null;
  return (
    <div class="headmenu-describe">
      <Words key={said} label={`Description of ${heading(field)}`} now={said} most={LONGEST} many placeholder="Add a description…" onSay={(typed) => onSay(chosenWords(typed, field.description))} />
    </div>
  );
}

/**
 * An option's longer name and what it means, drawn over its colours where
 * an option of a column is opened: each said for everybody as it is
 * written (`onSay`, with `null` for as declared).
 */
export function OptionAbout({ field, option, onSay }: { field: Field; option: string; onSay: (said: { labels?: Record<string, string | null>; descriptions?: Record<string, string | null> }) => void }) {
  const label = optionLabel(field, option) ?? '';
  const means = optionDescription(field, option) ?? '';
  return (
    <div class="option-about">
      <div class="hue-pick-head" aria-hidden="true">
        About {option}
      </div>
      <Words key={`label:${label}`} label={`Longer name of ${option}`} now={label} most={LONGEST_LABEL} placeholder="A longer name" onSay={(typed) => onSay({ labels: { [option]: chosenWords(typed, field.labels?.[option]) } })} />
      <Words key={`means:${means}`} label={`Description of ${option}`} now={means} most={LONGEST} many placeholder="What it means" onSay={(typed) => onSay({ descriptions: { [option]: chosenWords(typed, field.descriptions?.[option]) } })} />
    </div>
  );
}
