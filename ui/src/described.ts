// What a column and each option of a choice say of themselves beside
// their word (card 999, `typed::described`): a column's description, as
// Notion shows a property's on hovering its name, and of a choice each
// option's description and a longer label, so that a lane's `c` says it
// is processors 16–23 wherever the word is read (a cell's tooltip, the
// filter's and the group's menus, a chart's legend, a form). Each is said
// where the table is declared and chosen by whoever may change its
// columns, which stands over that; a chosen one that is empty says none.
// The row keeps the word, so nothing that reads rows changes.
//
// Nothing here imports from the page.

import type { Field } from './table.ts';

/** What of a field says what it and its options are. */
export type Described = Partial<Pick<Field, 'description' | 'description_chosen' | 'descriptions' | 'descriptions_chosen' | 'labels' | 'labels_chosen'>>;

/** Words that say something, or nothing. */
const said = (words: string | null | undefined): string | null => (words && words.trim() !== '' ? words.trim() : null);

/** What the column is for: as somebody chose, else as declared; nothing where neither says. */
export function fieldDescription(field: Described | null | undefined): string | null {
  if (!field) return null;
  return said(field.description_chosen ?? field.description);
}

/** What an option of a choice means, where anything says. */
export function optionDescription(field: Described | null | undefined, option: unknown): string | null {
  if (!field) return null;
  const word = String(option);
  return said(field.descriptions_chosen?.[word] ?? field.descriptions?.[word]);
}

/** The longer name of an option of a choice, where anything says one. */
export function optionLabel(field: Described | null | undefined, option: unknown): string | null {
  if (!field) return null;
  const word = String(option);
  return said(field.labels_chosen?.[word] ?? field.labels?.[word]);
}

/** What an option says on hovering it: its longer name and what it means, each where said; nothing where neither is. */
export function optionTitle(field: Described | null | undefined, option: unknown): string | undefined {
  const label = optionLabel(field, option);
  const means = optionDescription(field, option);
  if (label && means) return `${label}: ${means}`;
  return label ?? means ?? undefined;
}

/** What the column's own description is chosen as, from what was typed: `null` where it is what is declared (let the chosen one go). */
export function chosenWords(typed: string, declared: string | null | undefined): string | null {
  const now = typed.trim();
  return now === (declared ?? '').trim() ? null : now;
}

/** What a form's question says of its column, as the daemon reads a form (`forms::read`): the column's description where the form says no help, and of a choice each option's longer name and meaning, where said. */
export function askedOf(field: Field, help: string | undefined): { help?: string; labels?: Record<string, string>; descriptions?: Record<string, string> } {
  const said: { help?: string; labels?: Record<string, string>; descriptions?: Record<string, string> } = {};
  const own = help?.trim() ? help : fieldDescription(field);
  if (own) said.help = own;
  if (field.kind !== 'choice') return said;
  const each = (of: (field: Field, option: string) => string | null) => Object.fromEntries(field.of.flatMap((option) => (of(field, option) ? [[option, of(field, option)!]] : [])));
  const labels = each(optionLabel);
  const descriptions = each(optionDescription);
  if (Object.keys(labels).length > 0) said.labels = labels;
  if (Object.keys(descriptions).length > 0) said.descriptions = descriptions;
  return said;
}
