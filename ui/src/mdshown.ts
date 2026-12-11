// A Markdown file attached, read formatted or as its source (card 1207; the owner, 2026-12-09: "if we're reading an
// MD file like this can we have the option to view in a formatted view?"), in the viewer of what is attached
// (`views/carousel.tsx`) and a file looked at before it goes (`views/peek.tsx`): which files are Markdown, which way
// the reader last chose (kept in this browser, Formatted until they choose), and where a link or a picture in it
// leads. A file is read beside the others it was attached with; one it names that is among them is shown there, and
// anything else it names by a path is said, never looked for elsewhere. Functions of plain values, with their cases
// (`mdshown.test.ts`).

import { signal } from '@preact/signals';
import { viewedAs } from './carousel.ts';
import type { Viewed } from './carousel.ts';
import { slugOf } from './contents.ts';

/** How a Markdown file is shown: drawn as a page draws what is written, or its text with its lines numbered. */
export type MdShown = 'formatted' | 'source';

/** Where this browser keeps the reader's last choice. */
export const MD_SHOWN_KEY = 'client.markdown.shown';

/** Whether a file is Markdown: by what its name ends in, else by what its type says. */
export function isMarkdown(one: { name: string; media: string }): boolean {
  if (/\.(md|markdown)$/i.test(one.name.trim())) return true;
  const type = one.media.toLowerCase().split(';')[0]!.trim();
  return type === 'text/markdown' || type === 'text/x-markdown';
}

/** The choice kept: Source only where Source was chosen; Formatted otherwise, and the first time. */
export const shownFrom = (kept: string | null | undefined): MdShown => (kept === 'source' ? 'source' : 'formatted');

function keptChoice(): MdShown {
  try {
    return shownFrom(typeof localStorage === 'undefined' ? null : localStorage.getItem(MD_SHOWN_KEY));
  } catch {
    return 'formatted';
  }
}

/** The reader's choice, the same for every viewer open, and read from this browser as the page opens. */
export const mdShown = signal<MdShown>(keptChoice());

/** Chooses how Markdown is shown, here and from now on in this browser. */
export function chooseMdShown(next: MdShown): void {
  mdShown.value = next;
  try {
    localStorage.setItem(MD_SHOWN_KEY, next);
  } catch {
    /* not remembered */
  }
}

/** Where a link or a picture of a Markdown file leads, as the file is read among those it was attached with. */
export type Led =
  // A heading of the file itself, by its slug.
  | { as: 'within'; slug: string }
  // Another of the files it was attached with (or itself).
  | { as: 'beside'; one: Viewed }
  // An address of any kind (the web, this factory's own, an attachment's): as any text drawn anywhere leads it.
  | { as: 'away' }
  // A path to a file that is not among them: said, and nothing looked for.
  | { as: 'nowhere'; path: string };

/** A path as it names a file beside: without `./`, a query or a part, its escapes read. */
function pathOf(to: string): string {
  const bare = to.trim().replace(/[?#].*$/, '').replace(/^(\.\/)+/, '');
  try {
    return decodeURIComponent(bare);
  } catch {
    return bare;
  }
}

/**
 * What a link to a path is marked with to be read as one (`besideMarked`): the reader of what is written (`prose.ts`)
 * reads a link only to an address, and a path or a heading as the words it was written as, which is right for what is
 * said in a channel. A Markdown file names the files beside it so.
 */
export const BESIDE = '/@beside/';

/** An address, as `prose.ts` reads one as a link: a scheme, or a path from the factory's top. */
const ADDRESS = /^(?:[a-z][a-z0-9+.-]*:|\/)/i;
/** A link with words, that is no picture: its words, its address, and its title where it has one. */
const LINKED = /(?<!!)\[([^\]\n]+)\]\(([^)\s]+)((?:[ \t]+"[^"\n]*")?)\)/g;
/** A line that opens or closes a block of code. */
const FENCE = /^ {0,3}(`{3,}|~{3,})/;

/**
 * A Markdown file's text with each link to a path or a heading (`[the steps](steps.md)`, `[up](#prices)`) marked as
 * one (`BESIDE`), so that the renderer reads it as a link and the viewer leads it (`ledTo`); what is in code, a block of
 * it or a run of it in a line, is left as it was written.
 */
export function besideMarked(text: string): string {
  let fence: string | null = null;
  return text
    .split('\n')
    .map((line) => {
      const opens = FENCE.exec(line)?.[1];
      if (fence !== null) {
        if (opens && opens[0] === fence[0] && opens.length >= fence.length) fence = null;
        return line;
      }
      if (opens) {
        fence = opens;
        return line;
      }
      // Outside each run of code: a run is the backticks that open it, to as many that close it.
      return line
        .split(/(`+[^`]*`+)/)
        .map((piece, nth) =>
          nth % 2 === 1 ? piece : piece.replace(LINKED, (whole, words: string, to: string, title: string) => (ADDRESS.test(to) ? whole : `[${words}](${BESIDE}${to}${title})`)),
        )
        .join('');
    })
    .join('\n');
}

/** Where `to`, written in a Markdown file, leads among `beside`, the files it was attached with. */
export function ledTo(to: string, beside: readonly Viewed[]): Led {
  const marked = to.trim().startsWith(BESIDE);
  const said = marked ? to.trim().slice(BESIDE.length) : to.trim();
  if (said.startsWith('#')) {
    let part = said.slice(1);
    try {
      part = decodeURIComponent(part);
    } catch {
      /* as written */
    }
    return { as: 'within', slug: slugOf(part) };
  }
  // A scheme (`https:`, `mailto:`, `attachment:`) or a path from the top of this factory's address.
  if (!marked && ADDRESS.test(said)) return { as: 'away' };
  const path = pathOf(said);
  if (!path) return { as: 'nowhere', path: said };
  const one = beside.find((each) => each.name === path) ?? beside.find((each) => each.name.toLowerCase() === path.toLowerCase());
  return one ? { as: 'beside', one } : { as: 'nowhere', path };
}

/** Whether a file beside is drawn as a picture where a Markdown file shows it as one. */
export const drawnBeside = (one: Viewed): boolean => viewedAs(one) === 'picture';

/** What is said of a link to a file that is not beside the one read. */
export const linkNowhereSaid = (path: string): string => `${path} is not beside this file, so it cannot be opened here.`;

/** What is said in place of a picture whose file is not beside the one read. */
export function pictureNowhereSaid(caption: string, path: string): string {
  const lead = caption.trim() ? `“${caption.trim()}”: ` : '';
  return `${lead}${path} is not beside this file, so it is not shown.`;
}
