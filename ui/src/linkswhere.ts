// Where a press on a link to somewhere outside opens it (cards 966 and 1019, `linksopen.ts`): pure, with its cases.

/** Where a press on a link opens it: `ask` (both offered at the pointer), `beside` (the drawer) or `browser`, by the
 *  reader's setting, Ctrl or Cmd (`other`) going to the browser as browsers do, or the other way where the reader
 *  said the browser; and the browser alone where the link cannot be shown beside (`drawable` false). */
export function whereOpened(links: string, other: boolean, drawable: boolean): 'ask' | 'beside' | 'browser' {
  if (!drawable) return 'browser';
  if (links === 'browser') return other ? 'beside' : 'browser';
  if (other) return 'browser';
  return links === 'beside' ? 'beside' : 'ask';
}
