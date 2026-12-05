// Where a press on a link to somewhere outside opens it (card 966, `linksopen.ts`): pure, with its cases.

/** Where a press on a link opens it: `drawer` or `browser`, by the reader's setting, turned by `other`. */
export function whereOpened(links: string, other: boolean, drawable: boolean): 'drawer' | 'browser' {
  const drawer = (links !== 'browser') !== other;
  return drawer && drawable ? 'drawer' : 'browser';
}
