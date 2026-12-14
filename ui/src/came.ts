// A package that is installed and is not the one of its name that came
// with this version: what is said of it, to whom the way to take the one
// that came is offered, and what is asked before it is taken.
//
// A package is installed as a copy, kept with where it came from (card
// 298): the program, a folder, a file or an archive, its version, its
// SHA-256 and its manifest as it came. So the daemon says whether a copy
// that differs is as an earlier program left it, was changed since, or came
// from elsewhere. Nothing here says "newer": it says that they differ, and
// that taking the one that came replaces the copy whatever was changed in it.

/** What the daemon says of a package that differs from the one that came. */
export interface Differs {
  /** Where, in a sentence's worth of clauses that follow "the one that came". */
  words: string;
}

/** Where an installed package came from, as it was kept when it was installed. */
export interface Origin {
  /** `program`, `folder`, `file`, `archive` or `text`. */
  from: string;
  path?: string | null;
  version?: string | null;
  sha256: string;
  /** What was hashed: `archive` or `files`. */
  hashed: string;
  /** The program's version that installed it. */
  program: string;
  /** Whether the copy installed differs from its manifest as it came. */
  changed: boolean;
}

/** As much of a package as is asked about here. */
export interface Installed {
  name: string;
  title: string;
  /** Its version, as its manifest says it; none from a daemon from before. */
  version?: string | null;
  /** Where it came from; none for one not installed, installed before that was kept, or from a daemon from before. */
  origin?: Origin | null;
  /** Whether it is not the one of its name that came. A daemon from before says nothing. */
  behind?: boolean;
  differs?: Differs;
}

/** Said beside one that differs, in the few words a line of the side panel has room for. */
export const DIFFERS = 'Differs from the one that came';

/** Whether a package is installed and is not the one that came. */
export const isBehind = (extension: Installed | undefined): boolean => extension?.behind === true;

/** Whether somebody holding `scopes` is let take the one that came: what installing a package takes, which is the owner's. */
export const mayUpdate = (scopes: readonly string[] | undefined): boolean => (scopes ?? []).some((scope) => scope === 'admin' || scope === '*');

/** Where the one that came differs from the copy, as a sentence, or nothing where the daemon did not say. */
export function against(extension: Installed): string {
  const words = extension.differs?.words ?? '';
  return words ? `Against the installed copy, the one that came ${words}.` : '';
}

/** Where it came from, in a few words: the folder, file or archive and where it was, or the program. */
function whence(origin: Origin, product: string): string {
  if (origin.from === 'program') return `came with ${product} ${origin.program}`;
  if (origin.from === 'text') return "from a manifest's text";
  return `from the ${origin.from} ${origin.path ?? ''}`.trim();
}

/** Its version and where it came from, as its line and its page say them; nothing where neither is known. */
export function cameFrom(extension: Installed, product: string): string {
  const origin = extension.origin;
  const parts = [extension.version ?? '', origin ? whence(origin, product) : '', origin?.changed ? 'changed since' : ''];
  return parts.filter(Boolean).join(' · ');
}

/** What is known of the copy from where it came from: as an earlier program left it, changed since, or from elsewhere. */
function copy(extension: Installed, product: string): string {
  const origin = extension.origin;
  if (!origin) return 'A package is installed as a copy, and nothing says whether this copy is an earlier one or one somebody changed.';
  if (origin.changed) return 'The installed copy was changed since it was installed.';
  if (origin.from === 'program') return `The installed copy is as it came with ${product} ${origin.program}, unchanged since.`;
  return `The installed copy was installed ${whence(origin, product)}, not with ${product}.`;
}

/** What a package's own page says of one that differs: that it does, where, and what is known of the copy. */
export function said(extension: Installed, product: string): string[] {
  return [`The installed copy is not the one that came with this version of ${product}.`, against(extension), copy(extension, product)].filter(Boolean);
}

/** What is asked before the one that came is taken: what is replaced, where the two differ, and what becomes of the copy. */
export function asked(extension: Installed, product: string): string[] {
  return [
    `The installed copy of this package is replaced by the one that came with this version of ${product}.`,
    against(extension),
    'Changes made to the installed copy are lost from what is installed. The copy is kept once beside the new one, as extension.was.yaml in the package’s folder under the factory’s data.',
  ].filter(Boolean);
}
