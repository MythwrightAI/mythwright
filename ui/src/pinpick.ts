// What Pin to another channel's picker lists, as plain values (`views/pinpicker.tsx` draws it, card 1107).
//
// The owner, 2026-12-07: "I cant really seem to select any channels I want": a page's Pin to another channel was a
// menu of every channel twice, For me and For everyone, in one alphabetical run with nothing to find one by. The
// picker lists each channel once, by name, narrowed by what is typed: those of the workspace the side panel is of
// first, and the rest after a rule. Who it is pinned for is a choice on the channel's line.

/** A channel as the picker reads it: its id, its name, and the workspace it is of, where that is known. */
export interface PickedChannel {
  id: string;
  name: string;
  space: string | null;
}

/** What is listed: the side panel's workspace's channels, then the rest, each run by name. */
export interface Picked<C> {
  here: C[];
  rest: C[];
}

/** Whether `name` is found by `typed`: its words in it, in any case, a leading `#` or none. */
export function finds(name: string, typed: string): boolean {
  const wanted = typed.trim().replace(/^#/, '').toLowerCase();
  return wanted === '' || name.toLowerCase().includes(wanted);
}

/**
 * The channels to list for `typed`: those of the workspace `held` names first (every one, where the side panel is of
 * no one workspace), then the rest, each by name; a channel whose name `typed` does not find is left out.
 */
export function picked<C extends PickedChannel>(channels: C[], typed: string, held: string | null): Picked<C> {
  const found = channels.filter((one) => finds(one.name, typed)).sort((a, b) => a.name.localeCompare(b.name));
  const ours = (one: C) => held === null || one.space === held;
  return { here: found.filter(ours), rest: found.filter((one) => !ours(one)) };
}

/** Where the keyboard is in the list: a line, and which of its two choices. */
export interface At {
  line: number;
  everyone: boolean;
}

/**
 * Where a key moves the keyboard from `at`, in `count` lines of which those `shares` says may be pinned for everyone:
 * Up and Down a line (stopping at the ends, keeping the choice where the line has it), Left to For me and Right to For
 * everyone where the line has it. Nothing for a key that moves nothing: Home and End are the box's, to go through what
 * was typed.
 */
export function moved(key: string, at: At, count: number, shares: (line: number) => boolean): At | null {
  if (count === 0) return null;
  const to = (line: number): At => ({ line, everyone: at.everyone && shares(line) });
  if (key === 'ArrowDown') return to(Math.min(count - 1, at.line + 1));
  if (key === 'ArrowUp') return to(Math.max(0, at.line - 1));
  if (key === 'ArrowLeft') return { line: at.line, everyone: false };
  if (key === 'ArrowRight') return { line: at.line, everyone: shares(at.line) };
  return null;
}
