// A page's address as people read it: the words of its title made into a
// part of a link, and its number after them, which alone says which page it
// is (`/page/card-1225-a-film-studio-package-spec-1248`). A page renamed
// after its link was shared is still found by the number; the words are only
// to be read. The daemon writes the same words (`paged::topics::address`),
// case for case (`pageaddresscases.json`).
//
// Letters of any script are kept as they are, small: a title in Croatian or
// Japanese reads as itself in a browser's bar, and is written with `%` only
// where it is copied as an address.

/** The most letters of a title an address says, cut where a word ends. */
const LONGEST = 60;

/** The words of a title, small, each a run of letters and digits: what is between them is no part of any. */
const wordsOf = (title: string): string[] => title.toLowerCase().split(/[^\p{Alphabetic}\p{N}]+/u).filter(Boolean);

const lengthOf = (text: string) => [...text].length;

/** A title as a part of a link: its words joined by `-`, at most about 60 letters, cut where a word ends; nothing for a title of no letters. */
export function pageSlug(title: string): string {
  let slug = '';
  for (const word of wordsOf(title)) {
    const longer = slug ? `${slug}-${word}` : word;
    // A first word longer than all of it is cut where it has to be.
    if (lengthOf(longer) > LONGEST) return slug || [...word].slice(0, LONGEST).join('');
    slug = longer;
  }
  return slug;
}

/** A page's number, from its id (`@-topics-1248`): nothing for anything that is no page's id. */
export function pageNumberOf(id: string): number | null {
  const at = /^@-topics-([1-9][0-9]*)$/.exec(id);
  return at ? Number(at[1]) : null;
}

/** What an address says a page by, after `/page/`: its title's slug and its number, or its number alone where its title has no letters; nothing where the id is no page's. */
export function pageWords(id: string, title?: string): string | null {
  const number = pageNumberOf(id);
  if (number === null) return null;
  const slug = title ? pageSlug(title) : '';
  return slug ? `${slug}-${number}` : String(number);
}

/**
 * The number words of an address say a page by, where they are written as a
 * page's are (`release-notes-12`, `12`): words that are their own slug, then
 * a `-` and the number. Nothing for any other words, as a title said whole
 * (`Release 2026-12`), which an address said a page by before.
 */
export function pageNumberIn(words: string): number | null {
  const at = /^(?:(.+)-)?([1-9][0-9]{0,15})$/.exec(words);
  if (!at) return null;
  const [, slug, number] = at;
  return slug === undefined || wordsOf(slug).join('-') === slug ? Number(number) : null;
}
