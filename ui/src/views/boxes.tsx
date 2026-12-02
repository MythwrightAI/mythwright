// The boxes of an article, drawn (`boxes.ts` reads them): an info box of
// key facts with its picture, a series of the pages that go together with
// the page it is drawn on marked, and a note at the article's top.
//
// On a topic's article they are drawn apart from its text: the info boxes
// and series at its side (`sideBoxes`, in the article's `boxes`), a series
// placed at the end after the text, and the first note over everything
// (`topicarticle.tsx`); the text then leaves them out (`BoxesApart`).
// Anywhere else (a reply, a thread's post, a message) a box is drawn where
// it was written, through the renderers of a block of code
// (`RENDERERS` in `codeblock.tsx`), and so is a block that cannot be read,
// as its code with a faint line under it saying what is wrong.
//
// What a box says is drawn as any line is (`Prose`): a link to a page
// opens it, and a plain link opens in a window of its own and is never
// fetched. Its picture is the topic's, drawn as any picture of it is.

import { createContext } from 'preact';
import type { ComponentChildren } from 'preact';
import { boxedOf, boxOf } from '../boxes.ts';
import type { Box, BoxLanguage, InfoBox, Note, Series } from '../boxes.ts';
import { read } from '../prose.ts';
import { Headed, Prose } from '../ui.tsx';
import { infoBoxDrawn, noteDrawn, seriesDrawn } from '../prosedrawn.ts';
import type { BoxLines } from '../prosedrawn.ts';
import { MADE } from './prosemade.tsx';
import { Pictured } from './pictured.tsx';

/** Whether the text being drawn is an article's post, whose boxes are drawn apart from it and not again in it. */
export const BoxesApart = createContext(false);

/**
 * A line of a box, drawn as a line of text is; `record` is the topic whose
 * pictures and pages it names. A box is no part of an article's text, so
 * what a line says as a heading is no heading of the article (`Headed`):
 * not in its Contents, and with no address or Edit of its own.
 */
function Line({ text, record }: { text: string; record: string | null }) {
  return (
    <Headed.Provider value={null}>
      <Prose text={text} {...(record ? { attached: record } : {})} />
    </Headed.Provider>
  );
}

/** How a box's lines and picture are drawn here: each line as a line of text is, its picture as any picture of the topic is. */
const linesOf = (record: string | null): BoxLines<ComponentChildren> => ({
  line: (text) => <Line text={text} record={record} />,
  picture: (picture) => <Pictured picture={picture} record={record} figure />,
});

export function InfoBoxDrawn({ box, record }: { box: InfoBox; record: string | null }) {
  return <>{infoBoxDrawn(box, MADE, linesOf(record))}</>;
}

/** A series, with the page it is drawn on (`page`) marked among its pages, as where the reader is. */
export function SeriesDrawn({ box, record }: { box: Series; record: string | null }) {
  return <>{seriesDrawn(box, record, MADE, linesOf(record))}</>;
}

/** A note pointing elsewhere: at an article's top, or where it was written. */
export function NoteDrawn({ box, record, head }: { box: Note; record: string | null; head?: boolean }) {
  return <>{noteDrawn(box, head ?? false, MADE, linesOf(record))}</>;
}

/** A box, drawn as its kind is. */
function Drawn({ box, record }: { box: Box; record: string | null }) {
  if (box.is === 'infobox') return <InfoBoxDrawn box={box} record={record} />;
  if (box.is === 'series') return <SeriesDrawn box={box} record={record} />;
  return <NoteDrawn box={box} record={record} />;
}

/** A block of code in a box's language, drawn where it was written: its box, or its code and what is wrong with it. */
export function BoxBlock({ lang, text, code, record }: { lang: BoxLanguage; text: string; code: ComponentChildren; record: string | null }) {
  const found = boxOf(lang, text);
  if ('wrong' in found) {
    return (
      <div class="code-undrawn box-wrong" data-lang={lang}>
        {code}
        <p class="faint code-undrawn-said">{found.wrong}</p>
      </div>
    );
  }
  return (
    <div class="box-inline" data-lang={lang}>
      <Drawn box={found.box} record={record} />
    </div>
  );
}

/** The boxes an article's post has at its side, for its `boxes`: nothing where it has none. */
export function sideBoxes(body: string, page: string): ComponentChildren | undefined {
  const { side } = boxedOf(read(body));
  if (side.length === 0) return undefined;
  return side.map((box, at) => <Drawn key={at} box={box} record={page} />);
}
