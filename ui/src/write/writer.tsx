// A document, shown as blocks to write in. The editor is a separate part of
// the client, fetched the first time a document is opened this way.

import type { Offered as LayoutOffered } from '../layoutoffered.ts';
import type { ComponentChildren } from 'preact';
import { createPortal, render } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { marginOf, roomy } from '../anchored.ts';
import type { OnWords } from '../anchored.ts';
import type { Anchor } from '../anchors.ts';
import { partMissing } from '../store.ts';
import { offer, offeredBy, putAway } from '../views/grouped.tsx';
import type { Offered, Said } from '../views/grouped.tsx';
import type { Line } from './handled.ts';
import type { Handing } from './handle.ts';
import type { Linking } from './linked.ts';
import type { WrittenIn } from '../livepage.ts';
import { PageAmong } from '../views/livepage.tsx';
import { CodeBox, RENDERERS } from '../views/codeblock.tsx';
import { DECIDE } from '../decide.ts';
import { sameBefore, TABS, tabsPlaced } from '../tabsblock.ts';
import { Diagram } from '../views/diagram.tsx';
import { HeldApart } from '../views/heldapart.tsx';
import { drawRun } from '../views/ranblock.tsx';
import type { Running } from './ran.ts';
import { drawerOf } from '../codeblocks.ts';
import type { Drawing } from './drawn.ts';
import { bookmarkOfNode, isBookmark } from './bookmarknodes.ts';
import type { Bookmark } from '../bookmarks.ts';
import { drawBookmark } from '../views/bookmark.tsx';
import { drawMention } from '../views/mention.tsx';
import { askFor } from '../bookmarkskept.ts';
import type { Node as Doc } from 'prosemirror-model';
import { read } from '../prose.ts';
import { boxedOf, isBoxLanguage } from '../boxes.ts';
import { Prose } from '../ui.tsx';
import { tableAt } from '../tables.ts';
import type { PagesIn } from './livened.ts';
import type { Picturing } from './pictured.ts';
import type { Writer as Handle } from './prosemirror.ts';
import type { Box, Commenting } from './selected.ts';
import type { VisualMark } from './visualmarks.ts';

/** Where a mark's comments open: at the height of its words in the page, and beside the text where there is room for that. */
export interface Placed {
  top: number;
  margin: { left: number; width: number } | null;
  /** Where the words are on the screen, for what opens anywhere else. */
  box: Box;
}

/** Where words at `box` are in the page that scrolls, and whether there is room beside its text for their comments. */
function placedIn(host: HTMLElement, box: Box): Placed {
  const page = host.getBoundingClientRect();
  const text = host.querySelector('.ProseMirror')?.getBoundingClientRect() ?? page;
  const room = host.clientWidth - (parseFloat(getComputedStyle(host).paddingRight) || 0);
  return { top: box.top - page.top + host.scrollTop, margin: marginOf(text.right - page.left + host.scrollLeft, room), box };
}



/** The menu a block's grip opens, as the client's own menu draws it, under the grip and with the keyboard in it. */
function menu(grip: HTMLElement, lines: Line[], chose: (line: Line) => void): void {
  const items: (Offered | Said)[] = lines.map((line) =>
    'said' in line
      ? { said: line.said }
      : 'turn' in line || 'link' in line
        ? { label: line.label, chosen: line.chosen, act: () => chose(line) }
        : { label: line.label, apart: line.apart, look: line.act === 'delete' ? 'grave' : undefined, act: () => chose(line) },
  );
  const at = grip.getBoundingClientRect();
  offer({ x: at.left, y: at.bottom + 2 }, items, { from: grip, label: 'Block', fit: true });
}

/**
 * `elsewhere` says the cursor was put somewhere else on the page as the document was opened (where a comment is added), and is left there.
 * `onComment` is there where the document takes comments, and begins one on a block.
 */
export function Writer(props: {
  markdown: string;
  onChange: (markdown: string) => void;
  onSave: () => void;
  elsewhere?: boolean;
  onComment?: (begun: (draft: string) => string) => void;
  /** The comments on a few of its words, which are marked where they are found. */
  marked?: OnWords[];
  /** A comment begun on words chosen, and the comments of a mark pressed. */
  onBegin?: (anchor: Anchor, placed: Placed) => void;
  onOpen?: (seqs: number[], anchor: Anchor, placed: Placed) => void;
  /** What lies beside the text in the page that scrolls: a mark's comments in its margin. */
  beside?: ComponentChildren;
  /** The comments whose card is open, whose mark is drawn as the open one. */
  opened?: number[];
  /** The visuals of passages of it, each with a play mark beside its words (`visualmarks.ts`). */
  visuals?: VisualMark[];
  /** Told whether the page makes room to the right of its column, so that what stands over the text keeps to it. */
  onMargined?: (margined: boolean) => void;
  /** Whether the page round it lays out its comments' cards itself (a topic's article, `topicmargin.tsx`): it then makes no room of its own. */
  pageMargin?: boolean;
  /** The part of the page it is, where it is not the page's text (a topic's summary): comments begun on its words say so. */
  part?: string;
  /** Whether the page round it draws its boxes apart (a topic's article, `BoxesApart`): there, a box is a line saying where it is drawn. */
  boxesApart?: boolean;
  /** Where an agent may be asked for a visual of words chosen (a topic's article): Visualise on the bar over them. */
  onVisualise?: (anchor: Anchor, words: string) => void;
  /** What a heading's or a diagram's menu does with visuals there (`handle.ts`). */
  visual?: Handing['visual'];
  /** Where the document takes pictures pasted, dropped or chosen (a topic's): what they are attached to, and how. */
  picturing?: Picturing;
  /** Where the document links to other pages as `[[` is typed (a topic's): the page it is. */
  linking?: Linking;
  /** What its `/` menu offers beside every document's blocks: its project's design library's (`layoutoffered.ts`), asked each time. */
  offered?: () => readonly LayoutOffered[];
  /** Where its links are written (its project, and the document it is), for a line that is nothing but a link to a page of a project to have the page run under it: `where` is what the page is kept by there. */
  pages?: WrittenIn & { where: string };
  /** Handed the editor once it is made, a moment after it is drawn: what puts the cursor at a section, and says where it is. */
  onReady?: (editor: Handle) => void;
  /** Written with others, at this version of the room's document (`collab.ts`). */
  live?: number;
  /** Written with others, the document the room's text is, where the room was handed one (`markdown.ts`, `baseOf`). */
  liveDoc?: unknown;
  /** Where its blocks of code may be run, the page it is (`topic:<id>`, `file:<project>:<path>`): each has Run under it while running blocks is on. */
  running?: string;
  /** Shown and not written in (a document's room being joined: `topicdoc.tsx`). */
  readOnly?: boolean;
  /** Told where the cursor and the other end of the selection are as they move. */
  onSelect?: (anchor: number, head: number) => void;
}) {
  const host = useRef<HTMLDivElement>(null);
  const latest = useRef(props);
  latest.current = props;
  const handle = useRef<Handle | null>(null);
  // Where what lies beside the text is put: in the page that scrolls, apart from the editor's own.
  const [aside, setAside] = useState<HTMLElement | null>(null);
  // Whether the page is wide enough to make room beside its column, and whether a card was asked for on it: once it
  // has made room it keeps it, so that a press in the text that puts a card away moves nothing under the pointer.
  const [wide, setWide] = useState(false);
  const [asked, setAsked] = useState(false);
  const margined = !props.pageMargin && wide && (asked || (props.marked?.length ?? 0) > 0);
  const now = useRef({ wide, margined });
  now.current = { wide, margined };
  useEffect(() => {
    const page = host.current;
    if (!page) return;
    const measure = () => {
      const style = getComputedStyle(page);
      setWide(roomy(page.clientWidth - (parseFloat(style.paddingLeft) || 0) - (parseFloat(style.paddingRight) || 0)));
    };
    const watching = new ResizeObserver(measure);
    watching.observe(page);
    measure();
    return () => watching.disconnect();
  }, []);
  useEffect(() => props.onMargined?.(margined), [margined]);

  // Made as it is put on the page where the editor's code is here already, so that a tab shown again is drawn with
  // its text from its first frame and is scrolled where it was before it is painted (`returned.tsx`); fetched first
  // only the first time.
  useLayoutEffect(() => {
    let gone = false;
    let writer: Handle | null = null;
    // What had the keyboard as the document began to be opened: the editor, made a moment later once its code is read,
    // takes the keyboard from it, and from nothing else. Moved elsewhere meanwhile (a line of the side panel gone to by
    // keys), the keyboard stays where it was moved.
    const had = document.activeElement;
    const free = () => document.activeElement === had || document.activeElement === null || document.activeElement === document.body;
    const made = ({ createWriter }: typeof import('./prosemirror.ts')) => {
      if (gone || !host.current) return;
      const handing: Handing = {
        menu,
        open: offeredBy,
        close: putAway,
        // Asked each time, so that a document that comes to take comments, or stops, is offered the line as it is then.
        get comment() {
          const commenting = latest.current.onComment;
          return commenting ? (begun: (draft: string) => string) => commenting(begun) : undefined;
        },
        get visual() {
          return latest.current.visual;
        },
      };
      // Room is made first where the page has none yet, and where the words are is asked once it is laid out so.
      const placed = (at: () => Box, then: (placed: Placed) => void) => {
        const room = !latest.current.pageMargin && now.current.wide && !now.current.margined;
        if (room) setAsked(true);
        const place = () => host.current && then(placedIn(host.current, at()));
        if (!room) return place();
        requestAnimationFrame(() => requestAnimationFrame(place));
      };
      const commenting: Commenting = {
        takes: () => latest.current.onBegin !== undefined,
        // Words of a part of the page that is not its text (a topic's summary) say so.
        begin: (anchor, at) => placed(at, (where) => latest.current.onBegin?.(latest.current.part ? { ...anchor, part: latest.current.part } : anchor, where)),
        open: (seqs, anchor, at) => placed(at, (where) => latest.current.onOpen?.(seqs, anchor, where)),
        visualises: () => latest.current.onVisualise !== undefined,
        visualise: (anchor, words) => latest.current.onVisualise?.(anchor, words),
      };
      writer = createWriter({
        parent: host.current,
        // What it is given once. After that the editor is the one that knows
        // what the document says, and tells the page of each change.
        markdown: latest.current.markdown,
        onChange: (markdown) => latest.current.onChange(markdown),
        onSave: () => latest.current.onSave(),
        handing,
        commenting,
        picturing: latest.current.picturing,
        linking: latest.current.linking,
        offered: () => latest.current.offered?.() ?? [],
        pages: latest.current.pages && pagesIn(latest.current.pages),
        // A page's or a document's paragraph that is only a link outside is a bookmark (`bookmarked.ts`).
        drawing: drawingOf(latest.current.picturing?.record ?? null, latest.current.boxesApart === true, Boolean(latest.current.linking || latest.current.pages), latest.current.linking?.page ?? null),
        live: latest.current.live,
        liveDoc: latest.current.liveDoc,
        running: latest.current.running ? runningOn(latest.current.running) : undefined,
        onSelect: (anchor, head) => latest.current.onSelect?.(anchor, head),
        readOnly: latest.current.readOnly,
        // An address pasted on a line of its own is offered as a mention, a bookmark or an embed where the page is
        // known to ask the factory for it by, as whoever writes it (card 1217).
        asking: latest.current.linking?.page ? (url) => askFor(url, latest.current.linking!.page!) : undefined,
        mentioning: (host, url, words) => drawMention(host, url, words, latest.current.linking?.page ?? null),
      });
      handle.current = writer;
      writer.mark(latest.current.marked ?? []);
      writer.opened(latest.current.opened ?? []);
      writer.visuals(latest.current.visuals ?? []);
      const beside = document.createElement('div');
      beside.className = 'writer-beside';
      host.current.append(beside);
      setAside(beside);
      if (!latest.current.elsewhere && free()) writer.focus();
      latest.current.onReady?.(writer);
    };
    if (editorCode) made(editorCode);
    else
      void import('./prosemirror.ts').then((code) => {
        editorCode = code;
        code.tabMenusBy(offer);
        made(code);
      }, partMissing);
    return () => {
      gone = true;
      writer?.destroy();
      handle.current = null;
    };
  }, []);
  useEffect(() => handle.current?.mark(props.marked ?? []), [props.marked]);
  useEffect(() => handle.current?.opened(props.opened ?? []), [props.opened]);
  useEffect(() => handle.current?.visuals(props.visuals ?? []), [props.visuals]);

  return (
    <div class={margined ? 'writer page margined' : 'writer page'} ref={host}>
      {aside && props.beside ? createPortal(<>{props.beside}</>, aside) : null}
    </div>
  );
}

/** The editor's code, once it was fetched: what makes every editor after the first at once. */
let editorCode: typeof import('./prosemirror.ts') | null = null;

/** Whether an editor put on the page now is made at once, its code fetched already. */
export const editorHere = (): boolean => editorCode !== null;

/**
 * The editor's code where a drawing of it asks: what reads a page's blocks in place and its sources comes with it, never
 * in the client's first script (card 1321), and a drawing is asked for only by an editor, made once it was fetched.
 */
const editor = (): typeof import('./prosemirror.ts') => editorCode!;

/** What draws each block's Run under it, of `page`. */
function runningOn(page: string): Running {
  return { page, draw: (host, at) => drawRun(host, { page, ...at }) };
}

/** What draws a page among a document's words, from where its links are written: the page as a topic draws it, taken away with the line. */
function pagesIn({ where, ...written }: WrittenIn & { where: string }): PagesIn {
  return {
    ...written,
    draw: (host, page) => {
      render(<PageAmong project={page.project} path={page.path} height={page.height} where={where} />, host);
      return () => render(null, host);
    },
  };
}

/** Whether the block at `pos` stands in a tab of a tabs block typed in place (card 1486). */
function inTabs(doc: Doc, pos: number): boolean {
  const at = doc.resolve(pos);
  for (let depth = at.depth; depth > 0; depth -= 1) {
    const node = at.node(depth);
    if (node.type.name === 'layout_block' && /^\s*tabs\b/i.test(String(node.attrs.params ?? ''))) return true;
  }
  return false;
}

/** Where a box the page round an article draws apart is drawn, said where it is written (`boxedOf`). */
function apartSaid(lang: string, text: string): string {
  const boxed = boxedOf(read('```' + lang + '\n' + text + '\n```'));
  if (boxed.head) return 'The note at the top of the page, drawn there: change it with Edit as text.';
  if (boxed.end.length) return 'A series of pages, drawn at the end of the page: change it with Edit as text.';
  if (boxed.side.length) return `${lang === 'infobox' ? 'An info box' : 'A series of pages'}, drawn beside the page: change it with Edit as text.`;
  return '';
}

/**
 * What the page read draws in place of a block's text, drawn so in the editor wherever the caret is not in it
 * (`drawn.ts`): a table as `Prose` draws one (its cells' links and marks, full width, its Chart button and chart, its
 * footnotes the page's); a diagram as its renderer does, and under its text while it is written; a box as it is drawn
 * where it is written, or, where the page round it draws boxes apart (a topic's article), a line saying where it is
 * drawn. Each is held apart (`HeldApart`): one that cannot be drawn, or throws, is its text with a line saying why, and
 * the rest are drawn.
 */
function drawingOf(record: string | null, apart: boolean, bookmarks: boolean, onPage: string | null): Drawing {
  return {
    kindOf: (node, top) => {
      if (bookmarks && isBookmark(node, top)) return 'bookmark';
      if (node.type.name === 'pipe_table') return tableAt(node.textContent.split('\n'), 0) ? 'table' : null;
      if (node.type.name !== 'code_block') return null;
      const lang = typeof node.attrs.params === 'string' ? (node.attrs.params.trim().split(/\s+/)[0] ?? '') : '';
      // A table block (card 905, B2) is no table written out in Markdown, which `table` is the kind of here.
      if (lang.toLowerCase() === 'table') return TABLE_BLOCK;
      return lang && drawerOf(lang, RENDERERS) ? lang : null;
    },
    // A bookmark is drawn from its link, which its words alone do not say.
    // A question's block is drawn from its words read in the page round it: its question and its id (`decide.ts`); so is
    // each in a tabs block, which is drawn knowing how many of the same tabs stand before it, as a page read is.
    textOf: (node, kind, doc, pos) => {
      if (kind === 'bookmark') return JSON.stringify(bookmarkOfNode(node));
      if (kind === DECIDE) return editor().drawnText(doc, pos, node.textContent);
      // One in a tab of a tabs block typed in place (card 1486) is tabs inside a tab, which the page shows as its code.
      if (kind === TABS) return tabsPlaced(editor().tabsDrawnText(doc, pos, node.textContent), sameBefore(doc, pos, node.textContent), inTabs(doc, pos));
      return node.textContent;
    },
    draw: (host, kind, text, written, page) => {
      const mark = kind === 'bookmark' ? (JSON.parse(text) as Bookmark | null) : null;
      if (mark) return drawBookmark(host, mark, onPage);
      // Its text, shown where it cannot be drawn; under the text being written, that text is in sight already.
      const code = written ? null : <CodeBox text={text} />;
      render(
        <HeldApart text={written ? null : text} lang={kind}>
          {drawnAs(kind, text, code, record, apart, page)}
        </HeldApart>,
        host,
      );
      return () => render(null, host);
    },
    around: (page, kind, text) => (kind === 'table' ? editor().tableNotesSign(editor().pageNotesOf(page), text) : ''),
    under: (kind) => kind === 'mermaid',
  };
}

/**
 * What a block is drawn as in the editor, of its kind, its text and its text as code (`code`, where it is not in sight).
 * A table's footnotes are the page's (`page`): numbered as the page read numbers them, their sources the page's, listed
 * where the page's are and not under it.
 */
/** The kind a table block is drawn as in the editor, apart from a table written out in Markdown. */
const TABLE_BLOCK = 'table-block';

function drawnAs(kind: string, text: string, code: ComponentChildren, record: string | null, apart: boolean, page: Doc): ComponentChildren {
  if (kind === TABLE_BLOCK) return RENDERERS.table?.(text, code, record) ?? null;
  if (kind === 'table') return <Prose text={text} attached={record ?? undefined} notes="apart" noted={editor().pageNotesOf(page)} />;
  if (apart && isBoxLanguage(kind) && apartSaid(kind, text)) return <p class="writer-drawn-apart faint">{apartSaid(kind, text)}</p>;
  // Until a diagram is drawn it is nothing here, not its code: code shown meanwhile would read as a diagram that was
  // not drawn. Its text is shown where it cannot be, and by Code.
  if (kind === 'mermaid') return <Diagram text={text} code={code} waiting={null} />;
  return drawerOf(kind, RENDERERS)?.(text, code, record) ?? null;
}
