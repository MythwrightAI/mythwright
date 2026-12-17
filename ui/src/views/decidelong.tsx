// A question's long list of choices (card 1479), drawn where its block puts
// its choices under headings (`group:`) or offers more than the factory's
// `decide.find_after` (12 where nobody says): each group a section under its
// heading, folded past a few with `N more` to show the rest; past the setting, a
// box above them to find a choice by its words (or its group's), narrowing as
// it is typed. The keys are those of a grid of choices: 1 to 9 and 0 press the
// first ten shown, the arrows move among them as they are laid out (across
// a section's rows, and on to the section before or after), Home and End go
// to the first and the last; in the box, Down goes to the first found and
// Enter presses it. The look follows moonglass's list of choices; it is drawn
// here, by the client's own pieces.

import { useState } from 'preact/hooks';
import type { Ref } from 'preact';
import { FOLDED_PAST, found, gridOf, keyOf, movedTo, sectionsOf } from '../decide.ts';
import type { Decide } from '../decide.ts';

interface Props {
  block: Decide;
  called: string;
  chosen: string[];
  many: boolean;
  can: boolean;
  /** Whether the box to find a choice is drawn: past `decide.find_after`. */
  finds: boolean;
  press: (choice: string, by: 'key' | 'press') => void;
  holder: Ref<HTMLDivElement>;
}

export function LongChoices({ block, called, chosen, many, can, finds, press, holder }: Props) {
  const [words, setWords] = useState('');
  const [open, setOpen] = useState<Set<number>>(new Set());
  const sections = sectionsOf(block).map((section, nth) => {
    const shown = section.choices.filter((choice) => !words.trim() || found(choice, section.name, words));
    // A group is folded past a few, but where something is being found, where it is opened, or for a choice made
    // beyond the fold; what is under no heading is drawn whole, the box above it there to find one.
    const folds = section.name !== null && !words.trim() && !open.has(nth) && shown.length > FOLDED_PAST + 1;
    const drawn = folds ? shown.filter((choice, at) => at < FOLDED_PAST || chosen.includes(choice)) : shown;
    return { ...section, nth, shown, drawn, hidden: shown.length - drawn.length };
  });
  const all = sections.flatMap((section) => section.drawn);
  const none = all.length === 0;
  return (
    <div class="decide-long" ref={holder}>
      {finds ? (
        <input
          type="search"
          class="decide-find"
          placeholder="Find a choice"
          aria-label={`Find a choice of ${called}`}
          value={words}
          onInput={(event) => setWords((event.target as HTMLInputElement).value)}
          onKeyDown={(event) => {
            const first = (event.currentTarget.parentElement as HTMLElement).querySelector<HTMLButtonElement>('button.decide-choice:not(:disabled)');
            if (event.key === 'ArrowDown' && first) {
              event.preventDefault();
              first.focus();
            }
            if (event.key === 'Enter' && first) {
              event.preventDefault();
              press(first.dataset.choice ?? '', 'press');
            }
            if (event.key === 'Escape' && words) {
              event.preventDefault();
              event.stopPropagation();
              setWords('');
            }
          }}
        />
      ) : null}
      <div class="decide-sections" role={many ? 'group' : 'radiogroup'} aria-label={called} onKeyDown={(event) => keyed(event, press)}>
        {none ? <p class="faint decide-none">No choice has those words.</p> : null}
        {sections.map((section) =>
          section.drawn.length === 0 ? null : (
            <div class="decide-section" key={section.nth} role="group" aria-label={section.name ?? called} data-group={section.name ?? undefined}>
              {section.name ? (
                <div class="decide-group">
                  <span>{section.name}</span> <span class="faint">{section.shown.length}</span>
                </div>
              ) : null}
              <div class="pills decide-choices decide-grid" style={{ '--decide-columns': String(gridOf(section.drawn.length) ?? Math.min(2, section.drawn.length)) }}>
                {section.drawn.map((choice) => {
                  const on = chosen.includes(choice);
                  const last = many && on && chosen.length === 1;
                  const key = keyOf(all.indexOf(choice));
                  return (
                    <button
                      type="button"
                      key={choice}
                      class="decide-choice"
                      data-choice={choice}
                      role={many ? 'checkbox' : 'radio'}
                      aria-checked={on}
                      aria-keyshortcuts={key ?? undefined}
                      disabled={!can || last}
                      title={last ? 'Choose another before taking this one off.' : undefined}
                      onClick={() => press(choice, 'press')}
                    >
                      <kbd class="decide-key" aria-hidden="true">
                        {key ?? ''}
                      </kbd>
                      <span>{choice}</span>
                    </button>
                  );
                })}
              </div>
              {section.hidden > 0 ? (
                <button type="button" class="link faint decide-more" onClick={() => setOpen(new Set([...open, section.nth]))}>
                  {section.hidden} more
                </button>
              ) : null}
            </div>
          ),
        )}
      </div>
    </div>
  );
}

/** A key pressed among the sections: a number presses the choice shown with it, an arrow moves among them as laid out. */
function keyed(event: KeyboardEvent, press: (choice: string, by: 'key' | 'press') => void) {
  if (event.altKey || event.ctrlKey || event.metaKey) return;
  const holder = event.currentTarget as HTMLElement;
  const buttons = [...holder.querySelectorAll<HTMLButtonElement>('button.decide-choice')];
  const numbered = /^[0-9]$/.test(event.key) ? (event.key === '0' ? 9 : Number(event.key) - 1) : -1;
  if (numbered >= 0) {
    const button = buttons[numbered];
    if (!button || button.disabled) return;
    event.preventDefault();
    event.stopPropagation();
    button.focus();
    press(button.dataset.choice ?? '', 'key');
    return;
  }
  const at = buttons.indexOf(document.activeElement as HTMLButtonElement);
  if (at < 0) return;
  const next = movedAmong(event.key, buttons, at);
  if (next === null) return;
  event.preventDefault();
  event.stopPropagation();
  buttons[next]?.focus();
}

/** Where the focus goes among the buttons of every section: within its section's grid as drawn, and on to the next or the one before at its edge. */
function movedAmong(key: string, buttons: HTMLButtonElement[], at: number): number | null {
  if (key === 'Home') return 0;
  if (key === 'End') return buttons.length - 1;
  if (!['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(key)) return null;
  const grid = buttons[at]!.parentElement as HTMLElement;
  const own = buttons.filter((one) => one.parentElement === grid);
  const first = buttons.indexOf(own[0]!);
  const columns = Math.max(1, getComputedStyle(grid).gridTemplateColumns.split(' ').filter((one) => one.length > 0).length);
  const within = movedTo(key, at - first, own.length, columns);
  const stayed = within === null || within === at - first;
  if (!stayed) return first + within;
  // At the edge of its section: on to the section after, or the one before.
  if (key === 'ArrowDown' || key === 'ArrowRight') return Math.min(buttons.length - 1, first + own.length);
  return Math.max(0, first - 1);
}
