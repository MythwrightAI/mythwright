// Small pieces every view uses.

import { createContext } from 'preact';
import type { ComponentChildren } from 'preact';
import { useContext, useEffect, useLayoutEffect, useMemo, useRef } from 'preact/hooks';
import type { Notes } from './cited.ts';
import type { Heading } from './contents.ts';
import type { Handler } from './events.ts';
import { stream } from './events.ts';
import { usePeople } from './peopleknown.ts';
import { phone } from './phone.ts';
import { cardsIn, saidOf } from './prose.ts';
import { proseDrawn } from './prosedrawn.ts';
import type { Own } from './prosedrawn.ts';
import { MADE } from './views/prosemade.tsx';
import { Away, HELD_MOST } from './away.ts';
import { foldSide, hasBoard, meta, projects, showCard, side } from './store.ts';
import { classes } from './util.ts';
import { Cite, NotesList } from './views/cited.tsx';
import { BoxesApart } from './views/boxes.tsx';
import { CodeBlock } from './views/codeblock.tsx';
import { withMentions } from './views/mentioned.tsx';
import { withOwnEmoji } from './views/ownemoji.tsx';
import { LibraryLink, PageLink } from './views/pagelink.tsx';
import { ProseTable } from './views/prosetable.tsx';
import { HeldApart } from './views/heldapart.tsx';
import { tableWritten } from './tables.ts';
import { Pictured } from './views/pictured.tsx';
import { useAskedPaths, withPaths, WordsOf } from './views/pathlink.tsx';
import { PageAmong } from './views/livepage.tsx';
import { BookmarkFeed } from './views/bookmark.tsx';
import { openLink } from './linksopen.ts';
import { siteOf } from './siteof.ts';
import type { Bookmark } from './bookmarks.ts';
import { pageOfLink } from './livepage.ts';
import { DesignEmbed, LayoutUndrawn, tokenVariable } from './views/layoutblocks.tsx';
import { PageBlock, subPagesOf } from './views/pageblock.tsx';
import { TabsBlock } from './views/tabsblock.tsx';
import { placer, readPlacedWith } from './placedsoon.ts';

/** A word in a coloured pill; `says` is what it means, read where it is pointed at or reached by the keyboard. */
export function Badge({ status, children, says }: { status: string; children?: ComponentChildren; says?: string }) {
  return (
    <span class={classes('badge', status)} title={says} tabIndex={says ? 0 : undefined} aria-label={says ? `${typeof children === 'string' ? children : status}: ${says}` : undefined}>
      {children ?? status}
    </span>
  );
}

/**
 * Said of a project wherever it is shown, while it is not trusted: it was
 * made of a folder that was already there, and what somebody else put in
 * that folder does not get to be `std/board` here until the owner says so.
 */
export function NotTrusted({ project, brief }: { project: string; brief?: boolean }) {
  const found = projects.value.find((one) => one.id === project);
  if (!found || found.trusted !== false) return null;
  const why = `${found.name} was made of a folder that was already there. Nobody who manages this factory has said it is trusted: Trust this project, in the gear of its page, or ${meta.value?.cli ?? ''} project trust ${found.id}`;
  return (
    <span class={classes('badge plain warning not-trusted', brief && 'brief')} title={why} aria-label={`${found.name} is not trusted`}>
      not trusted
    </span>
  );
}

export function Pills<T extends string>(props: { value: T; options: readonly (T | [T, string])[]; onChange: (value: T) => void }) {
  return (
    <div class="pills" role="tablist">
      {props.options.map((option) => {
        const [value, label] = Array.isArray(option) ? option : [option, option];
        return (
          <button key={value} role="tab" aria-pressed={props.value === value} onClick={() => props.onChange(value)}>
            {label}
          </button>
        );
      })}
    </div>
  );
}

/**
 * A dialog. `plain` is for one with nothing behind it (signing in): it sits
 * on the bare page instead of dimming an empty one.
 */
export function Modal(props: { onClose?: () => void; wide?: boolean; plain?: boolean; class?: string; label?: string; children: ComponentChildren }) {
  // Listened for as it is drawn, not after it is painted: its box has the caret by then (`useFocus`), and Escape
  // pressed at once was otherwise heard by nothing.
  useLayoutEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') props.onClose?.();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [props.onClose]);
  // What had the keyboard as it opened, which has it back as it goes; meanwhile the keyboard is in it, and Tab goes round it.
  const came = useRef(typeof document === 'undefined' ? null : document.activeElement);
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const dialog = box.current;
    // The dialog itself, where nothing in it took the keyboard: what is in it (a list of options that opens as it is gone
    // to) is gone to by Tab.
    if (dialog && !dialog.contains(document.activeElement)) dialog.focus({ preventScroll: true });
    const back = came.current;
    return () =>
      requestAnimationFrame(() => {
        const now = document.activeElement;
        if (back instanceof HTMLElement && back.isConnected && (!now || now === document.body)) back.focus({ preventScroll: true });
      });
  }, []);
  const round = (event: KeyboardEvent) => box.current && tabRound(event, box.current);
  return (
    <div
      class={classes('scrim', props.plain && 'plain')}
      onMouseDown={(event) => event.target === event.currentTarget && props.onClose?.()}
    >
      <div class={classes('modal', props.wide && 'wide', props.class)} role="dialog" aria-modal="true" aria-label={props.label} ref={box} tabIndex={-1} onKeyDown={round}>
        {props.children}
        {/* A wide one has no button of its own to close it: it is left by pressing beside it, and on a phone there is no beside. */}
        {phone.value && props.wide && props.onClose && (
          <button class="ghost icon modal-away" aria-label="Close" onClick={props.onClose}>
            ✕
          </button>
        )}
      </div>
    </div>
  );
}

/** Tab, and Shift and Tab, kept inside `box` (a dialog, a picker over the page): past its last stop to its first, and back. */
export function tabRound(event: KeyboardEvent, box: HTMLElement): void {
  if (event.key !== 'Tab' || event.ctrlKey || event.altKey || event.metaKey) return;
  const all = focusables(box);
  // With nothing in it to stop at (the shortcuts), the keyboard stays on the dialog itself.
  if (all.length === 0) return event.preventDefault();
  const [first, last] = [all[0]!, all[all.length - 1]!];
  if (event.shiftKey && (document.activeElement === first || !box.contains(document.activeElement))) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && (document.activeElement === last || !box.contains(document.activeElement))) {
    event.preventDefault();
    first.focus();
  }
}

/** What Tab stops at in `within`, in order: what is pressed or written in, and shows. */
export function focusables(within: Element): HTMLElement[] {
  const all = within.querySelectorAll<HTMLElement>('a[href], button:not([disabled]), input:not([disabled]):not([type="hidden"]), select:not([disabled]), textarea:not([disabled]), [contenteditable="true"], [tabindex]:not([tabindex="-1"])');
  return [...all].filter((one) => one.tabIndex >= 0 && one.getClientRects().length > 0);
}

export function Empty({ title, children }: { title: string; children?: ComponentChildren }) {
  return (
    <div class="empty">
      <strong>{title}</strong>
      {children}
    </div>
  );
}

/**
 * The button that folds the side panel away for room, or brings it back
 * showing what it last showed. It is at the panel's head while there is a
 * panel, and at the start of the tabs while there is not.
 */
export function SideFold({ class: name }: { class: string }) {
  const shown = side.value !== null;
  const says = shown ? 'Collapse the side panel' : 'Expand the side panel';
  return (
    // Where it is put moves the window in the desktop app; pressing this does not.
    <button class={name} aria-label={says} aria-expanded={shown} title={`${says} (Ctrl \\)`} onMouseDown={(event) => event.stopPropagation()} onClick={foldSide}>
      <svg width="18" height="18" viewBox="0 0 18 18" aria-hidden="true">
        {/* On a phone the panel is not beside the page to be pushed back from: what brings it over the page is three lines, as everywhere. */}
        <path d={shown ? 'M9 4.5 4.5 9 9 13.5M13.5 4.5 9 9l4.5 4.5' : phone.value ? 'M3 5h12M3 9h12M3 13h12' : 'M9 4.5 13.5 9 9 13.5M4.5 4.5 9 9l-4.5 4.5'} fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" stroke-linecap="round" />
      </svg>
    </button>
  );
}

export function Field({ label, children }: { label: string; children: ComponentChildren }) {
  return (
    <div class="field">
      <span>{label}</span>
      {children}
    </div>
  );
}

/** Subscribes to events for as long as the component is shown. */
/**
 * Follows `patterns` for as long as the component is there. `again` reads
 * again what it shows of them, and is asked where the stream says it may
 * have missed some (`behind`): what the runner says of its runs and steps
 * is passed on and not kept, so a stream that goes on after a reconnect,
 * or that fell behind, cannot hand it over. Whatever follows `run.*` or
 * `step.*` says `again` (a test holds it: `events.test.ts`).
 */
export function useEvents(patterns: string | string[], handler: Handler, deps: unknown[] = [], again?: () => void): void {
  const latest = useRef(handler);
  latest.current = handler;
  const reread = useRef(again);
  reread.current = again;
  // Away in the desktop window (`away.ts`), what is said is held and handed over in order as the tab shows again:
  // nothing is drawn for a tab nobody sees. Past what is held, the tab is let go of, to be drawn anew as it shows.
  const away = useContext(Away);
  const awayNow = useRef(away);
  awayNow.current = away;
  const held = useRef<Parameters<Handler>[0][]>([]);
  useEffect(
    () =>
      stream.on(
        patterns,
        (event) => {
          if (!awayNow.current?.away) return latest.current(event);
          if (held.current.length < HELD_MOST) held.current.push(event);
          else awayNow.current.overflowed();
        },
        again ? () => reread.current?.() : undefined,
      ),
    deps,
  );
  useLayoutEffect(() => {
    if (away?.away || held.current.length === 0) return;
    const now = held.current;
    held.current = [];
    for (const event of now) latest.current(event);
  }, [away?.away]);
}

/**
 * Puts the cursor in a field when it appears: in the commit that draws it,
 * and not a moment after it is painted, so that whoever sees the field sees
 * it with the keyboard (asked where the keyboard was as a dialog was drawn,
 * the checks of the invitation and of removing a workspace found it
 * nowhere, now and then).
 */
export function useFocus<T extends HTMLElement>() {
  const ref = useRef<T>(null);
  useLayoutEffect(() => ref.current?.focus(), []);
  return ref;
}

/**
 * Where the text drawn is an article whose headings are known (`contents.ts`):
 * what stands beside each heading (its link, its section's Edit), which
 * puts each heading in a line with it, known by its slug (`data-section`).
 */
export const Headed = createContext<((heading: Heading) => ComponentChildren) | null>(null);

/**
 * Text as people write it in a channel, drawn as it is meant to look: what
 * `prose.ts` reads in it, drawn by the one renderer of it (`prosedrawn.ts`),
 * and the rest as it was written. `attached` is the record the text is of
 * (a topic), whose attachments its pictures name. Its sources are listed
 * at its end, unless they are drawn `apart` (a topic's post, whose sources
 * are its article's References); and its boxes are left out where the
 * article draws them apart from it (`BoxesApart`, `views/boxes.tsx`).
 * Inside `Headed` (an article read) each heading is known by its slug and
 * has what the page hands beside it. A piece of a page drawn apart from it
 * (a table in the editor) is given the page's sources, `noted`, numbered
 * there, and lists none of its own. Where the text is read somewhere with
 * ways of its own to follow a link or draw a picture (a Markdown file among
 * those attached with it, `views/peek.tsx`), `shape` makes those its own.
 */
export function Prose({
  text,
  attached,
  notes = 'here',
  pages,
  noted,
  shape,
}: {
  text: string;
  attached?: string;
  notes?: 'here' | 'apart';
  pages?: string;
  noted?: Notes;
  shape?: (own: Own<ComponentChildren>) => Own<ComponentChildren>;
}) {
  const own = useContext(WordsOf);
  const beside = useContext(Headed);
  const apart = useContext(BoxesApart);
  useAskedPaths(text);
  // Who a name is, read once for the page: a name of somebody known is drawn as a mention.
  usePeople();
  const record = attached ?? null;
  // A line that is nothing but a link to a page of a project has the page run there, where the words are an article's (`pages`, what it is kept by).
  const pageOf = pages && typeof location !== 'undefined' ? (href: string) => pageOfLink(href, { project: own, document: null }, location.origin) : null;
  const drawing = ownOf(own, record, pages ?? '');
  // A page's own words read (`pages`): each question's block read in its page, with its answers (card 1290).
  // Read by the page's parser, fetched where the page has a question in it (`placedsoon.ts`, card 1321).
  const read = placer.value;
  const words = useMemo(() => (pages && record ? readPlacedWith(read, text) : text), [text, pages, record, read]);
  return <>{proseDrawn(words, { m: MADE, own: shape ? shape(drawing) : drawing, apart, beside, pageOf, notes, noted })}</>;
}

/** A card's id, pressed to see the card. */
function CardLink({ card, project, children }: { card: string; project: string; children: ComponentChildren }) {
  return (
    <button type="button" class="card-link" title={`Show ${card}`} onClick={() => showCard(card, project)}>
      {children}
    </button>
  );
}

/** The page the words drawn are of, where they are a page's (`where`, `topic:<id>`). */
const pageOf = (where: string): string | null => (where.startsWith('topic:') ? where.slice('topic:'.length) : null);

/** What the client draws its own way where somebody's words are drawn: a link to a page as `views/pagelink.tsx` draws it, a footnote's marker as `views/cited.tsx` does, a picture as `views/pictured.tsx` draws it, somebody named a mention, a card's id a card, a file of a project (of `own`, or one named before it) a link to it, a block of code as `views/codeblock.tsx` draws it, and a page of a project run among the words. */
function ownOf(own: string | null, record: string | null, where: string): Own<ComponentChildren> {
  // The projects that have a board: a card is one of theirs.
  const boards = projects.value.filter((project) => hasBoard(project.id)).map((project) => project.id);
  const cards = (text: string) => cardsIn(text, boards).map((part) => (typeof part === 'string' ? part : <CardLink {...part}>{part.card}</CardLink>));
  // Somebody named with `@` is drawn as who it names, and the words around them as the rest are; one of the factory's
  // own emoji written by its name (`:shipit:`) is its picture, where the reader sees it (`ownemoji.ts`).
  const named = (text: string) => withOwnEmoji(text, (words) => withMentions(words, cards));
  return {
    words: (text) => withPaths(text, own, named),
    code: (text) => {
      // An id written as code, as agents write them, is still the card.
      const [only, ...rest] = cardsIn(text, boards);
      if (rest.length === 0 && only && typeof only !== 'string') {
        return [
          <CardLink {...only}>
            <code>{text}</code>
          </CardLink>,
        ];
      }
      // And a path written as code, as it usually is, is still the file.
      return [<code>{withPaths(text, own)}</code>];
    },
    // An address of this factory's own is opened beside what is open, as any link to one on the page is (`address.ts`); somewhere else, in a window of its own, which is told nothing of this one.
    // On a page, a press opens it where the reader said: both offered at the pointer, beside or a browser tab, which Ctrl or Cmd opens (cards 966, 1019).
    href: (to) =>
      to.startsWith('/')
        ? { href: to }
        : {
            href: to,
            target: '_blank',
            rel: 'noopener noreferrer',
            onClick: (event: MouseEvent) => {
              if (event.button !== 0 || event.shiftKey || !siteOf(to)) return;
              event.preventDefault();
              openLink(to, pageOf(where), event);
            },
          },
    page: (span, inside) => [
      <PageLink topic={span.topic} reply={span.reply}>
        {inside}
      </PageLink>,
    ],
    libraryLink: (span, inside) => [
      <LibraryLink project={span.project} name={span.name}>
        {inside}
      </LibraryLink>,
    ],
    cite: (note, source) => [<Cite note={note} source={source} />],
    picture: (picture, figure) => <Pictured picture={picture} record={record} figure={figure} />,
    // Each block drawn as something other than its text is held apart: one that throws is its text and a line saying why, and the article goes on.
    codeBlock: (text, lang) => (
      <HeldApart text={text} lang={lang ?? ''}>
        <CodeBlock text={text} lang={lang} record={record} />
      </HeldApart>
    ),
    table: (block, drawn) => (
      <HeldApart text={tableWritten(block.head.map(saidOf), block.rows.map((row) => row.map(saidOf)))} lang="table">
        <ProseTable block={block} drawn={drawn} />
      </HeldApart>
    ),
    among: (page, nth) => <PageAmong key={nth} project={page.project} path={page.path} height={page.height} where={where} />,
    notes: (noted, drawn) => <NotesList notes={noted} drawn={drawn} />,
    variable: tokenVariable,
    // A route of a site leads nowhere here: the button says where it leads there.
    route: (to) => (to.startsWith('/') ? null : { href: to, target: '_blank', rel: 'noopener noreferrer' }),
    embed: (embed) => <DesignEmbed embed={embed} record={record} />,
    undrawn: (lang, text, wrong) => <LayoutUndrawn lang={lang} text={text} wrong={wrong} />,
    // A paragraph that is nothing but a link to one of the page's sub-pages is that page's block (card 905, B1).
    held: (topic) => (record && subPagesOf(record).some((one) => one.id === topic) ? <PageBlock id={topic} /> : null),
    // Where the words are a page's (`where`), a paragraph that is only a link outside is a bookmark, drawn as a card.
    ...(where ? { feed: (marks: Bookmark[]) => <BookmarkFeed marks={marks} page={pageOf(where)} /> } : {}),
    // A tabs block is a row of tabs, the one chosen last on the page by this reader open (card 1275).
    tabs: (tabs, same) => <TabsBlock tabs={tabs} page={record ?? (where || null)} same={same} />,
  };
}

/**
 * What folds and unfolds a branch of a tree: a small box with a plus in
 * it while what is under it is folded away, and a minus while it is
 * shown; or, for whoever chose chevrons in Settings (`folds` of their
 * appearance, worn as `data-folds` on the page), a chevron that points at
 * the name while folded (▸) and down while shown (▾), as Notion's does.
 * Both are drawn and the page's mark says which shows (`style.css`), so
 * nothing is drawn again as the choice changes. Either stands in the
 * square the tree's lines run to (`.tree` in the styles).
 */
export function Twist({ open }: { open: boolean }) {
  return (
    <span class={classes('twist', open && 'open')} aria-hidden="true">
      <svg class="twist-box" viewBox="0 0 11 11">
        <rect x="0.5" y="0.5" width="10" height="10" rx="1.5" />
        <path d={open ? 'M3 5.5h5' : 'M3 5.5h5M5.5 3v5'} />
      </svg>
      <svg class="twist-chevron" viewBox="0 0 16 16">
        <path d="M6.2 3.6L10.6 8l-4.4 4.4" />
      </svg>
    </span>
  );
}
