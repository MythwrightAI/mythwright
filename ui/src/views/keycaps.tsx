// Keys as they are drawn wherever a command's keys are shown (the palette,
// the shortcuts, Settings › Keys): each press as key caps, presses one
// after another apart, written as the keyboard in front of the reader has
// them (`keysShown`).

import { keysShown } from '../commands.ts';
import type { Binding } from '../commands.ts';
import { desktop } from '../desktop.ts';
import { keymap, mac } from '../keymapkept.ts';

/** The bindings heard of command `id`, in the order bound, as many keys once; those only the desktop app hears left out of a browser. */
export function boundTo(id: string, bindings: Binding[] = keymap.value.bindings): Binding[] {
  const seen = new Set<string>();
  return bindings.filter((one) => {
    if (one.command !== id || (one.desktop && desktop === null) || seen.has(`${one.context} ${one.keys}`)) return false;
    seen.add(`${one.context} ${one.keys}`);
    return true;
  });
}

/** Keys as a person reads them, in a line: `Ctrl Shift P`. */
export const keysSaid = (keys: string): string => keysShown(keys, mac).map((press) => press.join(' ')).join(', then ');

/** Keys drawn as caps. */
export function KeyCaps({ keys }: { keys: string }) {
  return (
    <span class="keys" aria-label={keysSaid(keys)}>
      {keysShown(keys, mac).map((press, nth) => (
        <span key={nth} class="keys-press">
          {press.map((cap) => (
            <kbd key={cap} class="key">
              {cap}
            </kbd>
          ))}
        </span>
      ))}
    </span>
  );
}
