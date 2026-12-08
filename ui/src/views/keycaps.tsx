// Keys as they are drawn wherever a command's keys are shown (the palette,
// the shortcuts, System › Hotkeys): each press as key caps, presses one
// after another apart, written as the keyboard in front of the reader has
// them (`keysShown`).

import { Fragment } from 'preact';
import { keysShown, VIM_CONTEXTS } from '../commands.ts';
import type { Binding } from '../commands.ts';
import { desktop } from '../desktop.ts';
import { keymap, mac, vimOn } from '../keymapkept.ts';

/** The bindings heard of command `id`, in the order bound, as many keys once; those only the desktop app hears left out of a browser, and Vim mode's while it is off. */
export function boundTo(id: string, bindings: Binding[] = keymap.value.bindings): Binding[] {
  const seen = new Set<string>();
  const vim = vimOn.value;
  return bindings.filter((one) => {
    // Keys bound in more than one of Vim's modes are shown once: `:` lists the commands in all of them.
    const place = `${VIM_CONTEXTS.has(one.context) ? 'vim' : one.context} ${one.keys}`;
    if (one.command !== id || (one.desktop && desktop === null) || (!vim && VIM_CONTEXTS.has(one.context)) || seen.has(place)) return false;
    seen.add(place);
    return true;
  });
}

/** Keys as a person reads them, in a line: `Ctrl Shift P`, a sequence `G, then H`. */
export const keysSaid = (keys: string): string => keysShown(keys, mac).map((press) => press.join(' ')).join(', then ');

/** Keys drawn as caps: the keys of one press joined by `+` (card 1054), the presses of a sequence apart. */
export function KeyCaps({ keys }: { keys: string }) {
  return (
    <span class="keys" aria-label={keysSaid(keys)}>
      {keysShown(keys, mac).map((press, nth) => (
        <span key={nth} class="keys-press">
          {press.map((cap, at) => (
            <Fragment key={cap}>
              {at > 0 && (
                <span class="keys-plus" aria-hidden="true">
                  +
                </span>
              )}
              <kbd class="key">{cap}</kbd>
            </Fragment>
          ))}
        </span>
      ))}
    </span>
  );
}

/**
 * A command's several bindings, each its caps, with a muted "or" between them (the owner, 2026-12-07, card 1054: drawn
 * side by side, `Ctrl Shift P` and `F1` read as one press of four keys).
 */
export function KeyChoices({ all }: { all: string[] }) {
  return (
    <span class="keys-choices" aria-label={all.map(keysSaid).join(', or ')}>
      {all.map((keys, nth) => (
        <Fragment key={keys}>
          {nth > 0 && (
            <span class="keys-or faint" aria-hidden="true">
              or
            </span>
          )}
          <span aria-hidden="true">
            <KeyCaps keys={keys} />
          </span>
        </Fragment>
      ))}
    </span>
  );
}
