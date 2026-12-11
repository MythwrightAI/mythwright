// What New…'s Page… makes in a project, as plain values (`views/newpage.tsx` asks and makes it, card 1110).
//
// The owner, 2026-12-07, of a folder's New… in a project's tree: "here we should be able to create a new page". A page
// made there is the project's: a document of its library where it has one, since its documents are its pages and are
// kept as its files; a page of its wiki where it has pages of its own and no library; and where it has neither, the
// first page of its wiki, which is said before it is made. It is shown in the folder the menu is of.

/** What Page… makes: a document of a library, a page of the project's wiki, or the page that begins its wiki. */
export type Made = { kind: 'document'; library: string } | { kind: 'wiki' } | { kind: 'begun' };

/** What is made for a project with these libraries (by name, in the order it lists them) and so many pages of its wiki. */
export function pageMade(libraries: string[], wikiPages: number): Made {
  // `docs` is the library every project is made with: it is the one meant, where another was added beside it.
  const library = libraries.includes('docs') ? 'docs' : libraries[0];
  if (library) return { kind: 'document', library };
  return wikiPages > 0 ? { kind: 'wiki' } : { kind: 'begun' };
}

/** The sentence under the title asked for: what is made, why it is that, and where it is shown. */
export function madeSaid(made: Made, project: string, library: string, where: string): string {
  const shown = where === project ? `shown at the top of ${project}` : `shown in ${where}`;
  if (made.kind === 'document') return `A document of ${project}'s ${library} library, where its pages are kept as files, named by its title; ${shown}.`;
  if (made.kind === 'wiki') return `A page of ${project}'s wiki, since it has no library; ${shown}.`;
  return `${project} has no library and no wiki yet: this page begins its wiki, ${shown}.`;
}

/** What a page made is in the project's outline: a document by its file (`entry:`), any other page as a link to it. */
export function nodeOf(page: { id: string; kind?: string; file?: string | null }): string {
  return page.kind === 'document' && page.file ? `entry:${page.file}` : `link:page:${page.id}`;
}
