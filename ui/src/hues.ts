// The colour each option of a choice is drawn in, as Notion's option
// colours: one of a few named colours of the theme's, light and dark
// (`.hue-<name>` in `hues.css`), as the daemon keeps them
// (`typed::hues::HUES`). A field's declaration may say one of an option
// (`colours`) and whoever may change the table's columns may choose
// another (`colours_chosen`), which stands over it. An option neither says
// a colour of is drawn in the one its word comes to (`pills.ts`), as every
// option was before, so a table kept before colours looks as it did.
//
// Wherever an option is drawn as a chip it is drawn so (`views/tag.tsx`),
// and a chart coloured by the choice draws each option's points and its
// line in the legend in the option's colour (`hueVar`), those with none
// in the palette's own, in order.
//
// Nothing here imports from the page.

import { colour } from './pills.ts';
import type { Field } from './table.ts';

/** The colours an option may be drawn in, in the order they are offered; `default` is the plain one, which says nothing. */
export const HUES = ['default', 'grey', 'brown', 'orange', 'yellow', 'green', 'blue', 'purple', 'pink', 'red'] as const;
export type Hue = (typeof HUES)[number];

/** Each colour as a person reads it. */
export const HUE_NAMES: Record<Hue, string> = { default: 'Default', grey: 'Grey', brown: 'Brown', orange: 'Orange', yellow: 'Yellow', green: 'Green', blue: 'Blue', purple: 'Purple', pink: 'Pink', red: 'Red' };

/** Whether a word is one of the colours. */
export function isHue(said: unknown): said is Hue {
  return (HUES as readonly unknown[]).includes(said);
}

/** What of a field says the colours of its options. */
export type Hued = Pick<Field, 'colours' | 'colours_chosen'>;

/** The colour an option of a field is drawn in, where one is said: what somebody chose, else what is declared; nothing where neither says one. */
export function hueOf(field: Hued | null | undefined, option: unknown): Hue | null {
  if (!field) return null;
  const word = String(option);
  const said = field.colours_chosen?.[word] ?? field.colours?.[word];
  return isHue(said) ? said : null;
}

/**
 * The colour a field's declaration says of an option, where somebody chose
 * another over it: what going back to as declared would draw it in. Nothing
 * where the declaration says none, or nobody chose another.
 */
export function declaredUnder(field: Hued | null | undefined, option: unknown): Hue | null {
  if (!field) return null;
  const word = String(option);
  const declared = field.colours?.[word];
  const chosen = field.colours_chosen?.[word];
  return isHue(declared) && isHue(chosen) && chosen !== declared ? declared : null;
}

/** The class an option's colour is drawn with (its `--tag`): its colour's, or that of the colour its word comes to. */
export function hueClass(field: Hued | null | undefined, option: unknown): string {
  const hue = hueOf(field, option);
  return hue ? `hue-${hue}` : `tag-${colour(String(option))}`;
}

/** The classes a chip of an option is drawn with. */
export function chipClass(field: Hued | null | undefined, option: unknown): string {
  return `tag ${hueClass(field, option)}`;
}

/** An option's colour as a property a chart's marks are drawn with (`--c`), where it says one. */
export function hueVar(hue: Hue): string {
  return `var(--hue-${hue})`;
}
