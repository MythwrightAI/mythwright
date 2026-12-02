// The factory's own stylesheet (`shaped::styled` in the daemon), as plain
// values: how it stands as the daemon says it, whether an address leaves it
// out of its window (`?nocss`), and which version a page wears. What reads
// and follows it and puts it on the page is `ownstylekept.ts`.

/** How the sheet stands, as the daemon says it. */
export interface Styled {
  /** Where it is in the application project. */
  path: string;
  /** The application project, where there is one. */
  project: string | null;
  /** Whether there is such a file. */
  there: boolean;
  /** Whether it is switched on for everybody. */
  on: boolean;
  /** A hash of its text, where there is one. */
  version: string | null;
}

/** Whether an address's query (`location.search`) leaves the sheet out of its window. */
export const leftOut = (search: string): boolean => new URLSearchParams(search).has('nocss');

/** How the sheet stands as `part.style` says it, or nothing where what is said is not that. */
export function styledOf(said: unknown): Styled | null {
  if (!said || typeof said !== 'object') return null;
  const { path, project, there, on, version } = said as Record<string, unknown>;
  if (typeof path !== 'string' || typeof there !== 'boolean' || typeof on !== 'boolean') return null;
  return {
    path,
    project: typeof project === 'string' ? project : null,
    there,
    on,
    version: typeof version === 'string' ? version : null,
  };
}

/** The version of the sheet a page wears as it stands, or nothing where it wears none. */
export function wornVersion(stands: Styled | null, left: boolean): string | null {
  if (left || !stands || !stands.on || !stands.there) return null;
  return stands.version ?? '';
}
