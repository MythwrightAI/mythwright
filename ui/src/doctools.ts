// What the drawer of a document holds, as plain values (`views/docdrawer.tsx`
// draws it).
//
// A document of a project is read and written in place as a page of a wiki
// is (`views/docpage.tsx`), and what else there is of it is in the drawer
// the gear at the right of its top row opens, a tab each, in the order a
// topic's drawer has them: Details, what the document is and what can be
// done with it; Comments, every comment on it with the line one is added
// by, where it is a document of a library; and History, everything that
// happened to it, the same. Which tab shows is kept by the document's tab,
// so that the drawer opens again as it was left.

/** A tab of the drawer, by what it is kept as. */
export type DocTab = 'details' | 'comments' | 'history';

/** The tabs, in the order they are drawn, each with what it is called. */
export const DOC_TABS: { id: DocTab; name: string }[] = [
  { id: 'details', name: 'Details' },
  { id: 'comments', name: 'Comments' },
  { id: 'history', name: 'History' },
];

/** The tabs a document's drawer has: all three for a document of a library, which keeps what was said on it; Details alone for any other. */
export function docTabs(library: boolean): DocTab[] {
  return library ? DOC_TABS.map((one) => one.id) : ['details'];
}

/** The tab that shows for what was kept, among those the drawer has: the one kept, else Details. */
export function tabOf(kept: unknown, library = true): DocTab {
  return docTabs(library).some((one) => one === kept) ? (kept as DocTab) : 'details';
}

/** What the gear at the end of the top row is called for whoever hears it read out. */
export function gearSaid(library: boolean): string {
  return library ? 'Details, comments and history' : 'Details';
}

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
  /** How many comments there are on it, once its history is read. */
  comments: number | null;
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
  if (known.comments !== null) lines.push(['Comments', known.comments === 0 ? 'None yet' : String(known.comments)]);
  return lines;
}
