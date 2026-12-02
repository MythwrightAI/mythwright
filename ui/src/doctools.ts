// What the drawer of a document holds, as plain values (`views/doctools.tsx`
// draws it).
//
// What a document's file is, in the Details of its drawer: a library's
// document's page's (`views/topicpage.tsx`, card 735), after the page's own,
// and a Markdown file of no library's (`views/docpage.tsx`), which has
// Details alone.

/** What the panel says a document is, a line each: what is known of it and nothing made up for what is not. */
export interface Known {
  path: string;
  /** What its library is called for people. */
  library: string;
  /** How big its file is, as the project's list of files says, where it does. */
  size: string | null;
  lines: number;
  /** When it was last changed and by whom, in words, where that is known. */
  edited: string | null;
  /** Whether it is marked public, where its library has the mark: nothing where it has none, or it is not read yet. */
  public: boolean | null;
  /** Whether its library has the mark at all. */
  marks: boolean;
}

/** The lines of Details: what each is, and what it says. */
export function detailsOf(known: Known): [string, string][] {
  const lines: [string, string][] = [
    ['Path', known.path],
    ['Library', known.library],
    ['Size', [known.size, known.lines === 1 ? '1 line' : `${known.lines} lines`].filter(Boolean).join(' · ')],
  ];
  if (known.edited) lines.push(['Changed', known.edited]);
  if (known.marks) lines.push(['Public', known.public === null ? 'Reading' : known.public ? 'Yes: written out when its library is' : 'No']);
  return lines;
}
