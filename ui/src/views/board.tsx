// A project's board: the work, as cards in columns.
//
// Underneath, a board is a table: records with fields, which a blueprint
// declared. This page is that table, laid out as whoever is looking chose:
// as the board, or as a table, a list or a gallery of the same cards
// (`table.tsx` draws those from the fields, knowing nothing of boards).
//
// Moving a card is an event like any other, and blueprints can act on it:
// the standard fleet has a card worked when it reaches `ready` and its
// turn has come.

import { WorkIsStopped } from './stopwork.tsx';
import { signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, ApiError } from '../api.ts';
import type { Board, Collection, Firsts, Item } from '../api.ts';
import { coalesce } from '../events.ts';
import { listed, steps } from '../columns.ts';
import { boardLines } from '../gear.ts';
import type { Tool } from '../gear.ts';
import { banded as bandedBy } from '../groups.ts';
import { InTurn } from '../inturn.ts';
import type { Item as Option } from '../pills.ts';
import { Select } from '../select.tsx';
import { agents, attempt, drawer, hints, me, openTab, projectName, takeHint } from '../store.ts';
import { covers } from '../holds.ts';
import { GiveBoard } from './giveboard.tsx';
import { groupable, holds } from '../ordered.ts';
import { columns as columnsOf, goesBy, keptIn, knownBy, layouts as layoutsOf, offered, leavingOut, leftOut, leftOutAtFirst, nameFor, sorted } from '../table.ts';
import type { Change, Field, Layout, Named, Row, View } from '../table.ts';
import { Empty, Modal, useEvents, useFocus } from '../ui.tsx';
import { CardMarks } from './cardmarks.tsx';
import { BEGUN, blockersOf, dependsOf, namedIn } from '../blocked.ts';
import { acrossKnown, readAcross } from '../crossboard.ts';
import { moveBlocked } from './blockedask.tsx';
import { CardKind } from './cardkind.tsx';
import { CardTypes, useKinds } from './cardtypes.tsx';
import { useHolding } from './holding.tsx';
import { useTalked } from './present.tsx';
import { holdsOf } from '../holding.ts';
import { Bands, OrderLayout } from './ordered.tsx';
import { useStages } from './sendback.tsx';
import { among } from '../cardactions.ts';
import { PRESSES, taken } from './cardactions.tsx';
import { startDetails } from './starts.tsx';
import { TableActs } from './tablehead.tsx';
import { useBeside } from './sits.tsx';
import { ColumnCount, ColumnMenu, useRules } from './columnmenu.tsx';
import { cleared, filtering, laneCards, laneOf, sortedBy, withLane } from '../lanes.ts';
import { wordsOf } from '../matching.ts';
import { soughtIn } from '../viewfind.ts';
import { FindBox, thingCalled, useViewsKept } from './viewfind.tsx';
import { filtered, filterOf, readerNow } from '../filtering.ts';
import { tinter } from '../tinting.ts';
import type { Tinted } from '../tinting.ts';
import { orderOf, sortsOf } from '../viewfilter.ts';
import { TuneRow } from './viewtune.tsx';
import type { Lane } from '../table.ts';
import { saidOf } from '../rules.ts';
import { ViewTabs } from './layouts.tsx';
import { asDrafted, draftOf } from '../drafts.ts';
import { drafted, shareView } from '../draftsapi.ts';
import { DraftBar, sendChange } from './drafted.tsx';
import { tabMenu, useRenaming } from './tabmenu.tsx';
import { copyName } from '../viewmenu.ts';
import type { LayoutMenuProps } from './layouts.tsx';
import { ChartOfRows } from './rowschart.tsx';
import { TableTools, TableWith, useTableTools } from './tabletools.tsx';
import { note, Titled } from './pagehead.tsx';
import type { Detail } from './tabledetails.tsx';
import { signs } from './signs.tsx';
import { CalendarLayout, GalleryLayout, ListLayout } from './table.tsx';
import { TableLayout } from './windowed.tsx';
import { RowGraph } from './rowgraph.tsx';
import { AT_FIRST, stampsOf, stampsShown, turned } from '../stamps.ts';
import { isStamped } from './stamped.tsx';
import { useKept } from './returned.tsx';
import { aboutOf, CardForm, rowOf, useOthers } from './cardform.tsx';
import type { About } from './cardform.tsx';
import { goneBy } from '../drawerkept.ts';
import { openNewCard } from './newcard.tsx';
import { showView, viewShown } from '../viewshown.ts';
import { arrangementOf } from '../slid.ts';
import { Moves, movedTo } from '../cardsmoved.ts';
import { useCardSlide } from './cardslide.ts';
import { headWord, ThingWas } from './thingwas.tsx';
import { BoardColumn } from './boardcolumn.tsx';
import { useColumnPages } from './boardpages.tsx';
import { appearance } from '../appearancekept.ts';
import { pageSize } from '../paging.ts';
import { MovingSaid, useBoardKeys } from './boardkeys.tsx';
import type { Faces } from './boardcolumn.tsx';
import { arrived, counting, dropBefore, heldOf, keptSince, leftOf, LONG, more, partsIndex, read, shownAs, totalOf } from '../longcolumns.ts';
import { parentOf } from '../kinds.ts';
import { kindsOffered, kindView, kindViews } from '../kindviews.ts';
import { RELEASE, releaseUnmade, releasesOf } from '../releasing.ts';
import { SHOWN_VIEW } from '../away.ts';

/** A choice of the reader's that is kept in this browser. */
/** How a board is looked at where nothing was saved of it: as a board, by where its cards are. */
const FIRST: View = { name: 'board', kind: 'board', by: 'status' };
/** No rows, the same from one drawing to the next. */
const NONE: Row[] = [];
/** How a board is read until its view is known: laid out in columns as placed, each column's first window (`longcolumns.ts`). */
const FIRSTS: Firsts = { first: LONG, sort: 'placed', lanes: {} };
/** The words of one card, which have that card read again in place of the board. */
const CARD_WORDS = ['board.item.created', 'board.item.updated', 'board.item.moved', 'board.item.removed'];

/** What `make` comes to, worked out again only where one of `deps` is not what it was: a drawing that changed none of them works out nothing. */
function workedOut<T>(kept: { current: { deps: unknown[]; value: T } | null }, deps: unknown[], make: () => T): T {
  if (!kept.current || kept.current.deps.length !== deps.length || kept.current.deps.some((one, at) => one !== deps[at])) kept.current = { deps, value: make() };
  return kept.current.value;
}

/** `next`, or what `kept` held where it is the same by `key`: so that a card drawn from it is not drawn again for a copy. */
function steady<T>(kept: { current: { key: string; value: T } | null }, next: T, key: string): T {
  if (kept.current?.key !== key) kept.current = { key, value: next };
  return kept.current.value;
}

function kept(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}
function keep(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    /* not remembered */
  }
}

export function BoardView({ project }: { project: string }) {
  // What was read is shown at once when its tab shows again, and read again behind.
  const [board, setBoard] = useKept<Board | null>('board', null);
  const [missing, setMissing] = useState('');
  // A project has no board until a blueprint makes one.
  const [none, setNone] = useState(false);
  // Where its cards are kept, which the blueprint that made it chose.
  const [store, setStore] = useKept<string>('board.store', '');
  // The card being carried: what the columns draw by, and nothing else, so that taking one up and letting it go draws
  // the columns again and not the page.
  const carrying = useMemo(() => signal<string | null>(null), [project]);
  // A card's title being written in place, where the view is laid out as a table, a list, a gallery or an order.
  // A card is otherwise added in the drawer (`newcard.tsx`), from the board's Add card or, laid out as a board, the gear.
  const [adding, setAdding] = useState(false);
  // Changing the columns: they are the blueprint's, so it is applied again.
  // `add` is for one more of them; `arrange` for the ones there are.
  const [shaping, setShaping] = useState<'add' | 'arrange' | null>(null);
  // How the view is laid out, filtered and sorted, in a panel beside the board that its tab keeps (`tabletools.tsx`).
  // Its Tools panel has a Chart, which counts its cards by a column: its insights, by label, kind or status (card 946).
  const tools = useTableTools(true);
  // The table the board is, as its blueprint declared it.
  const [table, setTable] = useKept<Collection | null>('board.table', null);
  // The same, as it was last read or a change to its views last left it,
  // which may be a moment ahead of what is drawn: a change to a view is
  // worked out from this, in its turn (`inturn.ts`).
  const views = useRef(new InTurn<Collection | null>(table)).current;
  // The views of it are kept with it, for everyone. Which of them this
  // reader is looking at is theirs, and is kept here; until they choose, it
  // is the first, which for a board is the board.
  // An address opened at a view of the board shows it here too (`viewshown.ts`).
  const viewing = viewShown(project, 'board');
  const looking = useRef(viewing);
  const seen = useRef(viewing);
  if (seen.current !== viewing) looking.current = seen.current = viewing;
  const [lines, setLines] = useState(() => kept('client.table.lines') !== 'no');
  const [wrap, setWrap] = useState(() => kept('client.table.wrap') === 'yes');
  // What the reader typed in each view's search and chose of its filter and order (`viewtools.ts`).
  const viewsKept = useViewsKept();
  const renamed = useRenaming();

  // The words that cards moved, each drawn as it comes, which a reading asked before one of them does not undo (`cardsmoved.ts`).
  const moves = useMemo(() => new Moves(), [project]);
  // How the board is wanted read: whole, or laid out in columns with nothing searched or held to, each column's first
  // window in its order (`longcolumns.ts`); and how it was last asked to be, which is asked again where they differ.
  const wanted = useRef<Firsts | null>(FIRSTS);
  const readAs = useRef<string | undefined>(undefined);
  const asking = useRef(0);
  // The last reading asked of each card, or the word that it was taken away: an answer to an earlier reading is not
  // kept, so a card taken away while it was being read is not put back; nor is a card read again since a reading of
  // the whole board was asked put back as that reading has it (`keptSince`).
  const lastOf = useMemo(() => ({ count: 0, of: new Map<string, number>() }), [project]);
  const reload: () => void = useMemo(
    () =>
      coalesce(() => {
        const asked = views.asked();
        const at = moves.asked();
        const cardsAt = lastOf.count;
        const firsts = wanted.current;
        readAs.current = JSON.stringify(firsts);
        const mine = ++asking.current;
        void api
          .boardIfAny(project, firsts ?? undefined)
          .then((found) => {
            // A reading asked before another is not kept: the later is what is wanted.
            if (mine !== asking.current) return;
            setNone(found === null);
            setMissing('');
            if (found) {
              const items = moves.over(found.board.items, at);
              setBoard((was) => heldOf({ ...found.board, items: keptSince(items, was?.items ?? null, lastOf.of, cardsAt) }));
              setStore(found.store);
              // A reading that a change to the views overtook says how
              // they were before it: it is not kept, and is taken again.
              if (views.read(found.table, asked)) setTable(found.table);
              else reload();
            }
          })
          .catch((err) => setMissing(err instanceof Error ? err.message : String(err)));
      }, 50),
    [project],
  );
  useEffect(reload, [reload]);
  // The board read again where it is wanted read another way than it was: searched, held to some, laid out otherwise.
  useEffect(() => {
    if (readAs.current !== undefined && JSON.stringify(wanted.current) !== readAs.current) reload();
  });
  // The cards heard of since they were read, each read again by itself in a moment and put where it is in hand: one
  // that was added or moved is put in where its column was not read whole (`came`), one changed there is not.
  const owed = useMemo(() => new Map<string, boolean>(), [project]);
  const readCards: () => void = useMemo(
    () =>
      coalesce(() => {
        const asked = [...owed];
        owed.clear();
        for (const [id, came] of asked) {
          const at = moves.asked();
          const mine = ++lastOf.count;
          lastOf.of.set(id, mine);
          void api.boardItem(id).then(
            (card) => lastOf.of.get(id) === mine && setBoard((was) => was && read(was, id, moves.one(card, at, was.items), came)),
            (err) => lastOf.of.get(id) === mine && err instanceof ApiError && err.status === 404 && setBoard((was) => was && read(was, id, null, false)),
          );
        }
      }, 30),
    [project],
  );
  const heard = (id: string, came = false) => {
    owed.set(id, came || (owed.get(id) ?? false));
    readCards();
  };
  // A card changed: that card is counted where it went and read again by itself. The board itself made or changed by
  // a blueprint, or what the stream may have missed, has it read again whole.
  useEvents(
    ['board.**', 'collection.ensured', 'collection.views', 'collection.icon', 'collection.fields', 'drafted.kept'],
    (event) => {
      if (event.data?.project !== project || PRESSES.includes(event.topic)) return;
      const { id, from, to, status } = event.data ?? {};
      if (!CARD_WORDS.includes(event.topic) || typeof id !== 'string') return reload();
      setBoard((was) => was && counting(was, id, { topic: event.topic, from, to, status }));
      if (event.topic === 'board.item.removed') lastOf.of.set(id, ++lastOf.count);
      else heard(id, event.topic !== 'board.item.updated');
    },
    [project],
    reload,
  );
  // A card that went to another column is drawn there as the word comes, at its foot, before the board is read again:
  // a card the fleet takes on from Ready a moment after it came there is seen in Ready first.
  useEvents(
    ['board.item.moved'],
    (event) => {
      const { project: of, id, to } = event.data ?? {};
      if (of !== project || typeof id !== 'string' || typeof to !== 'string') return;
      moves.took(id, to);
      setBoard((was) => {
        if (!was) return was;
        const items = movedTo(was.items, id, to);
        return items === was.items ? was : { ...was, items };
      });
    },
    [project],
  );
  // What is pressed on a card is taken in from what is said of it, with nothing read again.
  useEvents(PRESSES, (event) => event.data?.project === project && setBoard((was) => was && { ...was, items: was.items.map((item) => (item.id === event.data.id ? taken(item, event.topic, event.data, event.ts) : item)) }), [project]);

  // Who has each card just now, as the fleet's agents work them (`holding.ts`), and who said something on each card,
  // whose faces it shows (`present.ts`): asked once the board is read, never of a project that has none.
  const boarded = board !== null && !none;
  const holding = useHolding(project, boarded);
  const talked = useTalked(project, boarded);
  // What the cards name, where the board's blueprint gave them a field that names a record of another collection (`cardform.tsx`).
  const others = useOthers(project, table?.fields ?? [], 'board.others');
  // The kinds its cards may be (card types, as its Settings says), where it keeps them, and what of those that ship it is offered.
  const keepsKinds = table?.fields.some((field) => field.name === 'kind' && field.of[0] === 'kinds') ?? false;
  const [kinded, tookKinds] = useKinds(project, keepsKinds);
  const kindRows = others.kinds?.rows ?? [];
  const releaseRows = others[releasesOf(table?.fields ?? []) ?? '']?.rows ?? NONE;
  // What the project's fleet does with the cards of each column, where it has one: a card is sent back where its stage says.
  const stages = useStages(project);
  // What sits beside the board: a column's head says the rows that are about the column.
  const sat = useBeside(project, 'board');
  // What the factory's bot does with the cards of each column, as the daemon says it (`rules.ts`).
  const rules = useRules(project, boarded);

  // Arriving from search, or from a line of the inbox: open the card that was named, on a board that is showing already too.
  // A line of somebody's inbox opens it at the comment that named them (`at`, its place in the card's history).
  const named = hints.value[`board:${project}`];
  useEffect(() => {
    const hint = board && stages !== undefined ? takeHint(`board:${project}`) : undefined;
    const item = hint?.item && board?.items.find((entry) => entry.id === hint.item);
    const about = () => aboutOf(board!, table?.fields ?? [], others, stages ?? null, among(sat));
    if (item && board) openCard(item, about(), () => heard(item.id), hint?.at);
    // A card of a long column that was not read is read to be opened.
    else if (hint?.item && board) void api.boardItem(hint.item).then((card) => openCard(card, about(), () => heard(card.id), hint.at), () => undefined);
    // Asked at a column (the Tools panel's list said how many more it has): that column in view.
    if (hint?.column) document.querySelector(`${SHOWN_VIEW} .board > .column[data-column="${CSS.escape(hint.column)}"]`)?.scrollIntoView({ block: 'nearest', inline: 'start' });
  }, [board === null || stages === undefined, named]);

  // A card moved to another column, by whoever moved it, slides there (`cardslide.ts`); not while one is carried, nor the one let go by hand,
  // which is where it was let go: a move of it after that, by anyone, slides.
  const slid = useRef<HTMLDivElement>(null);
  const byHand = useRef<string | null>(null);
  // What its keys move and give (`boardkeys.tsx`), from what it shows once it is read.
  const keysNow = useBoardKeys(project);
  // Its columns a page at a time, where the view says how many a page shows (`boardpages.tsx`).
  const columnPages = useColumnPages(project, board, setBoard);
  // What every card is drawn with, kept the same from one drawing to the next where it is the same (`steady`).
  const keptWords = useRef<{ key: string; value: string[] } | null>(null);
  const keptPeople = useRef<{ key: string; value: { value: string; name: string }[] } | null>(null);
  const keptActions = useRef<{ key: string; value: ReturnType<typeof among> } | null>(null);
  const opening = useRef<(item: Item) => void>(() => undefined);
  // What a card is part of, opened from its breadcrumb (card 1046): by its id, among the cards of the board as they are now.
  const openingId = useRef<(id: string) => void>(() => undefined);
  const keptRows = useRef<{ deps: unknown[]; value: Row[] } | null>(null);
  // Each card's row, kept by the card it was made of: a card changed is a new card, and the rest keep the rows they
  // had, so that a row of a table drawn from them is drawn again only where its card changed (`hovering.mjs`).
  const rowsOf = useMemo(() => new WeakMap<Item, Row>(), [project]);
  // What a table of the cards is drawn with beside the rows, the same from one drawing to the next where it is the same:
  // a table draws every row again where any of it is new (`windowed.tsx`), and a card changed is to draw its row alone.
  const keptStamped = useRef<{ deps: unknown[]; value: Field[] } | null>(null);
  const keptNamed = useRef<{ deps: unknown[]; value: Named } | null>(null);
  const keptOf = useRef<{ deps: unknown[]; value: { project: string; name: string; then: () => void } } | null>(null);
  const now = useRef<{ open: (row: Row) => void; change: (row: Row, field: Field, value: unknown) => Promise<void> } | null>(null);
  const steadily = useMemo(() => ({ open: (row: Row) => now.current?.open(row), change: async (row: Row, field: Field, value: unknown) => now.current?.change(row, field, value) }), []);
  const keptAbout = useRef<{ deps: unknown[]; value: About } | null>(null);
  const keptLaid = useRef<{ deps: unknown[]; value: NonNullable<LayoutMenuProps['groups']> } | null>(null);
  const keptTint = useRef<{ deps: unknown[]; value: ((row: Row) => Tinted) | null } | null>(null);
  const stable = useMemo(() => ({ open: (item: Item) => opening.current(item), openId: (id: string) => openingId.current(id), carry: (id: string | null) => (carrying.value = id) }), []);
  const arrangement = board ? arrangementOf(board.columns.map((column) => [column, board.items.filter((item) => item.status === column).sort((a, b) => a.position - b.position).map((item) => item.id)])) : '';
  useCardSlide(slid, arrangement, carrying.peek() !== null, byHand);

  if (none) {
    return (
      <Empty title={`${projectName(project)} has no board yet`}>
        <span>Its columns, and the cards in them, kept where they usually are. What else it may say is its settings, once it runs.</span>
        <GiveBoard project={project} />
      </Empty>
    );
  }
  if (missing) return <Empty title="This board cannot be shown">{missing}</Empty>;
  if (!board || !table || stages === undefined) return <div class="empty">Reading the board</div>;

  // The views that are offered, each as the reader changed it where they did: an order is not, for now (`offered`).
  const tabbed = offered(asDrafted(table.views, table.drafts));
  // A board's cards are worked, not studied, nor laid out as a chart: a table of them is, and its Tools panel's Chart counts them.
  const ways = layoutsOf(table.fields, table.views).filter((way) => way.kind !== 'study' && way.kind !== 'chart' && way.kind !== 'form');
  const view = tabbed.find((one) => one.name === viewing) ?? tabbed[0] ?? FIRST;
  // What the view being looked at leaves out is not a column of it; a card is still opened to the whole of it.
  const hides = leftOut(view, table.fields);
  // A board laid out as a table has no Release column until somebody makes a release (`releasing.ts`), and keeps it
  // while a card still names one, as a card's form does: a release taken away is then said to be gone on its card.
  const naming = board.items.map((item) => item.more?.[RELEASE]).find((id) => typeof id === 'string' && id !== '');
  const fields = columnsOf(table.fields, table.order_chosen).filter((field) => !hides.includes(field.name) && !releaseUnmade(field, releaseRows, naming));
  // What every row has that the view shows: columns of its table, lines on its cards (`stamps.ts`).
  const stamped = workedOut(keptStamped, [table.fields], () => [...columnsOf(table.fields, table.order_chosen), ...stampsOf(table.fields)]);
  const stamps = stampsShown(view, table.fields);
  // A list and a gallery say a card's fields side by side in the order the view's columns stand in; a table works its own out.
  const inOrder = bandedBy(fields, table.groups, view.columns).flatMap((band) => band.fields);
  const layout: Layout['kind'] = (ways.find((way) => way.kind === view.kind) ?? ways[0]!).kind;
  // How many cards a page of each column shows, where the view says (`paging.ts`): a column's first page comes with the board.
  const size = pageSize(view.pages, 'board', appearance.value.rows);
  // A calendar goes by a day the cards are given where the board keeps one, and can then move them.
  const day = goesBy('calendar', table.fields, view.by) ?? 'created';
  const look = (name: string) => {
    looking.current = seen.current = name;
    setAdding(false);
    showView(project, 'board', name);
  };
  // A view is saved with the table: a new one, or the one being looked at, laid out or called something else.
  // What it leaves out goes with it when it is laid out another way or called something else. Each change
  // is made in its turn, from the views as the change before it left them and not as they are drawn here:
  // two columns switched in the time one save takes were each sent without the other.
  const viewsOf = (now: Collection): View[] => (now.views.length > 0 ? now.views : [FIRST]);
  // A change to a view everybody sees is the reader's own until saved for everybody (`drafted.tsx`).
  const save = (change: Change, asSeen = false) =>
    views.change(async (now) => {
      if (!now) return null;
      const { next, done: saved } = await sendChange(project, now, viewsOf(now), looking.current, change, asSeen);
      if (saved) {
        setTable(saved);
        look(next.name);
      }
      return saved;
    });
  const remove = () =>
    void views.change(async (now) => {
      if (!now) return null;
      const gone = viewsOf(now).find((one) => one.name === looking.current) ?? viewsOf(now)[0]!;
      const left = await attempt(() => api.removeView(project, 'board', gone.name));
      if (left) {
        setTable(left);
        look(left.views[0]?.name ?? 'board');
      }
      return left;
    });
  const where = keptIn({ ...table, store }, 'card');
  // Every card, and those this view shows: all of them, unless it is held to some, as it is saved or as the reader chose
  // for now; of those, the ones that have the words typed in its search; in the order it is shown in (`viewfind.ts`).
  const every = workedOut(keptRows, [board.items], () =>
    board.items.map((item) => {
      const kept = rowsOf.get(item);
      if (kept) return kept;
      const made = rowOf(item);
      rowsOf.set(item, made);
      return made;
    }),
  );
  const at = `${project}.board.${view.name}`;
  // The words typed in the view's search: the reader's and the view's alone, kept by the tab in this browser
  // (`viewtools.ts`). What they choose of its filter and order is a change to the view, theirs until saved for
  // everybody where everybody sees it (`drafts.ts`), and it is shown as they have it.
  const [mine, keepMine] = viewsKept(at);
  const typed = mine.find ?? '';
  const setTyped = (find: string) => keepMine((was) => ({ ...was, find }));
  // What the view is filtered and sorted by (`filtering.ts`, `viewfilter.ts`); the order of a board from before, where
  // its sorts come to one, is what a column read a window at a time is read in.
  const filter = filterOf(view, table.fields);
  const sorts = sortsOf(view).filter((one) => stamped.some((field) => field.name === one.field));
  const whole = orderOf(sorts);
  const people = steady(keptPeople, agents.value.map((slot) => ({ value: `agent:${slot.name}`, name: slot.name })), agents.value.map((slot) => slot.name).join('\n'));
  const heldIds = new Set(filtered(every, filter, table.fields, readerNow()).map((row) => row.id));
  const inView = heldIds.size === every.length ? board.items : board.items.filter((item) => heldIds.has(item.id));
  const words = steady(keptWords, wordsOf(typed), typed);
  const priorities = table.fields.find((field) => field.name === 'priority')?.of ?? [];
  const found = soughtIn(inView, typed, (actor) => people.find((one) => one.value === actor)?.name ?? actor);
  const ranks = new Map(sorted(every, stamped, sorts).map((row, nth) => [row.id, nth]));
  const items = sorts.length === 0 ? sortedBy(found, 'placed', priorities) : [...found].sort((a, b) => ranks.get(a.id)! - ranks.get(b.id)!);
  const byId = new Map(every.map((row) => [row.id, row]));
  const rows = items.map((item) => byId.get(item.id)!);
  const say = thingCalled(stamped, { ...others, board: { fields: table.fields, rows: every } }, people);
  const about = workedOut(keptAbout, [board.items, board.rest, board.columns, table.fields, others, stages, sat, agents.value], () => aboutOf(board, table.fields, others, stages, among(sat)));
  now.current = {
    open: (row: Row) => {
      const item = board.items.find((one) => one.id === row.id);
      if (item) openCard(item, about, () => heard(item.id));
    },
    change: async (row: Row, field: Field, value: unknown) => {
      await attempt(() => api.changeItem(row.id, { [field.name]: value }));
      heard(row.id);
    },
  };
  const open = steadily.open;
  // The cards as the board's own record fields name them: new only where what a card is known by changed.
  const namedBy = workedOut(keptNamed, [others, table.fields, every.map((row) => `${row.id}\t${knownBy(row, table.fields)}`).join('\n')], () => ({ ...others, board: { fields: table.fields, rows: every } }));
  const of = workedOut(keptOf, [project, reload], () => ({ project, name: 'board', then: reload }));
  opening.current = (item) => openCard(item, about, () => heard(item.id));
  openingId.current = (id) => {
    const item = board.items.find((one) => one.id === id);
    if (item) openCard(item, about, () => heard(item.id));
  };
  // What colours each card by the view's rules (`tinting.ts`), worked out once a card as the board is read, and less
  // the rules of a column that is gone.
  const colours = (view.colours ?? []).filter((rule) => stamped.some((field) => field.name === rule.field) && (!rule.cell || stamped.some((field) => field.name === rule.cell)));
  const tint = workedOut(keptTint, [JSON.stringify(colours), table.fields], () => tinter(colours, table.fields, readerNow(), (field, thing) => (thing === 'me' ? 'Me' : say(field, thing)))) ?? undefined;
  const laid = { fields, groups: table.groups, rows, people, named: namedBy, what: 'card', onOpen: open, tint };
  // Where a board or an order gathers its cards in bands: by which field, and where what is folded is kept.
  const banded = layout === 'board' || layout === 'order' ? table.fields.find((field) => field.name === view.group) : undefined;
  // Laid out in columns with nothing searched or held to, the board is read a column's window at a time; anything else
  // needs every card, and has it read whole. What is in hand says which it is now (`windows`).
  const held = filter.length > 0 || board.columns.some((column) => filtering(laneOf(view, column)));
  const lanes = Object.fromEntries(board.columns.flatMap((column) => (laneOf(view, column).sort ? [[column, laneOf(view, column).sort!]] : [])));
  // Sorted by columns that come to no order of before, the board is read whole and sorted here.
  const narrowed = words.length > 0 || held || banded !== undefined || whole === null;
  // Its chart counts every card: while it is open beside the board, the board is read whole.
  const charting = tools.beside && tools.at.split('/')[0] === 'chart';
  wanted.current = layout !== 'board' || narrowed || charting ? null : { first: size ?? LONG, sort: whole ?? 'placed', lanes };
  // What is in hand says how it was read; narrowed, what is counted is what the view holds, read whole a moment later.
  const windowed = board.windows !== undefined && !narrowed;
  // Laid out other than as columns, the board is read whole; what is in hand from its columns' windows is drawn only
  // where that is every card. A view draws once, in its own order and of every card it holds: the cards in hand from
  // the windows, drawn while the rest were read, were sorted again a moment later as they came (card 944).
  const unread = wanted.current === null && board.windows !== undefined && board.columns.some((column) => leftOf(board, column) > 0);
  const partial = ((layout === 'order' || layout === 'graph') && board.windows !== undefined) || unread;
  const paging = { said: view.pages ?? null, as: 'board' as const, onPages: (pages: number | null) => void save((view) => ({ name: view.name, kind: view.kind, pages })) };
  const paged = columnPages({ sizes: paging, size: layout === 'board' ? size : null, windowed, shows: JSON.stringify([view.name, size, sorts, filter, lanes, words, banded?.name ?? null]) });
  const cardsAll = windowed ? board.columns.reduce((sum, column) => sum + totalOf(board, column), 0) : board.items.length;
  // What the layout's menu offers to gather and hold the cards by, worked out of every card.
  const groupsOf = workedOut(keptLaid, [every, table.fields, banded?.name, layout], () => groupable(table.fields, 'board', 'status', banded?.name, every));
  // What a column shows of its cards is kept with the view (`lanes.ts`): saved as any change to it is.
  const laneSaved = (column: string) => (lane: Lane) => save((view) => ({ name: view.name, kind: view.kind, lanes: withLane(view, column, lane, whole ?? 'placed') }));
  // What the reader changed of the view and keeps to themselves: saved for everybody, or back to how it is saved.
  const unsaved = draftOf(table.drafts, view.name) !== undefined;
  const settle = (act: (name: string) => Promise<Collection>) =>
    void views.change(async (now) => {
      const done = now && (await attempt(() => act(view.name)));
      if (done) setTable(done);
      return done;
    });
  const forget = () => settle((name) => drafted(project, 'board', name, null));
  const keepChosen = () => settle((name) => drafted(project, 'board', name, 'save'));
  const tune = {
    at,
    fields: stamped,
    rows: every,
    filter,
    sorts,
    onFilter: (next: typeof filter) => void save((view) => ({ name: view.name, kind: view.kind, only: null, filter: next.length > 0 ? next : null })),
    onSorts: (next: typeof sorts) => void save((view) => ({ name: view.name, kind: view.kind, sort: null, sorts: next.length > 0 ? next : null })),
    say: (field: string, thing: string) => (thing === 'me' ? 'Me' : say(field, thing)),
    what: 'card',
    colours,
    onColours: (next: typeof colours) => void save((view) => ({ name: view.name, kind: view.kind, colours: next.length > 0 ? next : null })),
  };

  // The board's Settings: the Settings tab of the Tools panel beside the board. Its card types, where it keeps them,
  // over how the view is laid out.
  const layoutOf: LayoutMenuProps = {
    settings: keepsKinds ? <CardTypes project={project} read={kinded} took={tookKinds} /> : undefined,
    layouts: ways,
    layout,
    name: view.name,
    onLayout: (kind) => save((view) => ({ name: view.name, kind })),
    onRename: (name) => save((view) => ({ name, kind: view.kind, was: view.name })),
    onRemove: tabbed.length > 1 ? remove : undefined,
    options: [
      ['Show vertical lines', lines, (on) => (setLines(on), keep('client.table.lines', on ? 'yes' : 'no'))],
      ['Wrap all content', wrap, (on) => (setWrap(on), keep('client.table.wrap', on ? 'yes' : 'no'))],
    ],
    columns: listed({ fields: stamped, groups: table.groups, order: view.columns }, leftOut(view, stamped)),
    onMove: (name, by) => save(steps(table.groups, name, by, true, table.order_chosen)),
    onColumn: (name, shown) => save((view, fields) => (isStamped(name, fields) ? { name: view.name, kind: view.kind, stamps: turned(view, name, shown) } : { name: view.name, kind: view.kind, hides: leavingOut(view, fields, name, shown) })),
    properties: stampsOf(table.fields).map((field) => ({ field, shown: stamps.includes(field) })),
    onProperty: (name, shown) => save((view) => ({ name: view.name, kind: view.kind, stamps: turned(view, name, shown) })),
    groups: groupsOf,
    named: laid.named,
    group: banded?.name ?? null,
    onGroup: (name) => save((view) => ({ name: view.name, kind: view.kind, group: name })),
    pages: view.pages ?? null,
    onPages: paging.onPages,
  };
  // A card added where there is no column to add it in goes to the board's first.
  const addFirst = async (title: string | null) => {
    setAdding(false);
    return title ? (await attempt(() => api.addItem(project, { title, status: board.columns[0] })))?.id : undefined;
  };
  // What a card waits on that is not done, of what is in hand and what was said of what is not (`blocked.ts`).
  const depends = dependsOf(table.fields);
  const known = (id: string) => {
    const one = board.items.find((item) => item.id === id);
    if (one) return { title: one.title, column: one.status };
    const column = board.ends?.[id];
    return column === undefined ? undefined : { title: board.called?.[id] ?? id, column };
  };
  const blockersNow = (item: Item) => blockersOf(item.more, depends, known, board.columns.at(-1));
  // A card moved by hand, shown moved at once: asked first or told after where it is blocked (`blockedask.tsx`), and
  // put back where it was where the move was not made. One that waits on cards of other boards has them read first,
  // as the person may read them, where it is begun (`crossboard.ts`).
  const moveOne = async (id: string, column: string, before: string | null) => {
    const card = board.items.find((one) => one.id === id);
    if (!card) return;
    const away = depends && column === BEGUN && namedIn(card.more?.[depends.by]).some((one) => !known(one)) ? await readAcross(id).catch(() => null) : null;
    const knownAway = (one: string) => known(one) ?? acrossKnown(away, one);
    await moveBlocked(card, column, depends, blockersOf(card.more, depends, knownAway, board.columns.at(-1)), async () => {
      byHand.current = id;
      // Show the move at once; what the change answers, and the word that follows, confirm it.
      setBoard((was) => was && { ...was, items: moved(was.items, id, column, before) });
      const done = await attempt(() => api.changeItem(id, { status: column, before: before ?? undefined }));
      setBoard((was) => was && (done ? read(was, id, done, true) : { ...was, items: was.items.map((one) => (one.id === id ? card : one)) }));
      return done;
    });
  };
  // A card let go in a column goes before the card it was let go above, as the column shows them (`dropBefore`).
  const drop = async (column: string, over: string | null, shown: Item[], fromFoot: boolean) => {
    const id = carrying.peek();
    carrying.value = null;
    if (!id || over === id) return;
    await moveOne(id, column, dropBefore(shown.filter((card) => card.id !== id), over, fromFoot));
  };
  // Cards moved by keys (`m`, then a column's letter), each to the foot of the column, as one dropped there.
  const moveTo = async (ids: string[], column: string) => {
    for (const id of ids) await moveOne(id, column, null);
  };
  const giveTo = async (ids: string[], to: string | null) => {
    for (const id of ids) {
      const card = await attempt(() => api.changeItem(id, { assignee: to }));
      if (card) setBoard((was) => was && read(was, id, card, true));
    }
  };
  keysNow.current = { columns: board.columns, items: board.items, move: (ids, column) => void moveTo(ids, column), give: (ids, to) => void giveTo(ids, to) };
  // The next window of a long column, from where the last left off.
  const showMore = async (column: string) => {
    const window = board.windows?.[column];
    if (!window) return;
    const got = await attempt(() => api.columnCards(project, column, window.sort, window.after));
    if (got) setBoard((was) => was && more(was, column, got.cards, got.after, got.total, got.sort));
  };
  // What every card's face is drawn with (`boardcolumn.tsx`).
  const byIdNow = new Map(board.items.map((item) => [item.id, item]));
  const faces: Faces = {
    words,
    kinds: kindRows,
    releases: releaseRows,
    finished: board.columns.at(-1),
    parts: partsIndex(board.items, board.rest, board.columns.at(-1)),
    parentOf: (card) => {
      const parent = parentOf(card.more);
      const one = parent ? (byIdNow.get(parent)?.title ?? board.called?.[parent]) : undefined;
      return parent && one !== undefined ? { id: parent, title: one } : null;
    },
    actions: steady(keptActions, about.actions, JSON.stringify(about.actions)),
    stamps,
    people,
    holds: (card) => holdsOf(holding, card),
    blockers: blockersNow,
    said: (card) => talked[card],
    onOpen: stable.open,
    onOpenId: stable.openId,
    onCarry: stable.carry,
    tint: tint && ((card) => { const row = byId.get(card.id); return row && tint(row); }),
  };

  // A card is added in the drawer, in a form that stands in the board's first column, which is the one shown first, until
  // another is chosen there (`newcard.tsx`). It is the board's own action, offered at the right of the row its views
  // are on, to whoever may change a card; no column has a `+` of its own. Once added it is drawn at once from what adding
  // answered, at the foot of the column it was added to, before the board is read again. Where a word that it moved
  // came before that answer (a fleet takes a card on from Ready within a few milliseconds), it is put where the word
  // says once it has been seen where it was added, so that it slides on from there as any card moved does
  // (`cardsmoved.ts`), and is never seen to appear where it was taken.
  const writes = covers(me.value?.principal.scopes ?? [], 'board:write');
  // The whole view's filter and order, in the panel as in the row of views: the reader's until saved.
  const added = (card: Item) => {
    setBoard((was) => (was && !was.items.some((one) => one.id === card.id) ? { ...was, items: [...was.items, card] } : was));
    requestAnimationFrame(() =>
      requestAnimationFrame(() =>
        setBoard((was) => {
          if (!was) return was;
          const items = moves.placed(was.items);
          return items === was.items ? was : { ...was, items };
        }),
      ),
    );
  };
  const addCard = () => openNewCard(project, board.columns[0] ?? '', about, added);
  // What can be done to a board is lines of its Details (`gear.ts`), each with a drawing of what it does.
  const does: Record<Tool, () => void> = {
    // The same drawer where the view is laid out as a board; laid out another way, a card's title is written in place.
    card: () => (layout === 'board' ? addCard() : setAdding(true)),
    column: () => setShaping('add'),
    arrange: () => setShaping('arrange'),
  };
  const drawn: Record<Tool, () => ComponentChildren> = { card: signs.plus, column: signs.plus, arrange: signs.pencil };
  const toolDetails = (): Detail[] => [
    { heading: 'Board', lines: boardLines(board.columns).flatMap((line) => [{ label: line.label, hint: line.hint, mark: drawn[line.does](), act: does[line.does] }, ...(line.note ? [note(line.note)] : [])]) },
  ];
  // Every card as it is now where the board was read a window at a time, to be written out or read a file against.
  const everyCard = board.windows ? { read: () => api.board(project).then((whole) => whole.items.map(rowOf)), count: cardsAll } : undefined;

  // The Tools panel takes room beside the whole page, its head too, from the top of the page's area (`tabletools.tsx`).
  return (
    <>
    <TableWith
      tools={tools}
      panel={() => (
        <TableTools
          tools={tools}
          layout={layoutOf}
          tune={tune}
          view={view}
          of={{ project, name: 'board' }}
          then={reload}
          chart={() => <ChartOfRows of={{ fields, every: table.fields, filter: [], sorts: [], keyed: `client.chart.table:${project}/board/${view.name}`, say, people, by: goesBy('board', table.fields, view.by) ?? undefined }} rows={unread ? null : rows} what="card" tableFirst />}
          details={{ tab: { kind: 'board', project }, table, rows: every, what: 'card', every: everyCard, lead: () => startDetails(project, 'board'), doings: toolDetails }}
        />
      )}
    >
    <div class="split" ref={slid}>
      <div class="view-head">
        <Titled>
          <h1>
            {projectName(project)} {headWord(project, 'board', 'board')}
          </h1>
          <ThingWas project={project} thing="board" />
          <WorkIsStopped project={project} />
          <span class="muted">{items.length < board.items.length ? `${items.length} of ` : ''}{cardsAll === 1 ? '1 card' : `${cardsAll} cards`}</span>
          {where && (
            <span class="faint" title={where.more}>
              {where.words}
            </span>
          )}
        </Titled>
        <span class="grow" />
        <TableActs tab={{ kind: 'board', project }} table={table} rows={every} tool={tools.tool} last />
        {/* One row for the board's views, on its left, and what can be done to the board, on its right. With more views
            than fit beside the actions the views take a row of their own under them, where they scroll sideways, and the
            actions stay where they were (`.view-bar` in `table.css`). */}
        <div class="view-bar">
          {/* A new view leaves out what the board says is left out to begin with, whatever the one being looked at shows. */}
          <ViewTabs
            views={tabbed}
            current={view.name}
            ways={ways}
            {...tabMenu(
              {
                all: tabbed,
                of: { project, name: 'board' },
                current: view.name,
                look,
                rename: layoutOf.onRename,
                duplicate: () => void save((view, _, all) => ({ name: copyName(view.name, all.map((one) => one.name)), kind: view.kind }), true),
                // A view of the reader's own is shared by whoever may change a card.
                share: writes ? () => settle((name) => shareView(project, 'board', name)) : undefined,
                settings: () => tools.show('', true),
                remove: layoutOf.onRemove,
              },
              renamed,
            )}
            onSelect={look}
            onAdd={(kind) => save((_, fields, all) => ({ name: nameFor(kind, all.map((one) => one.name)), kind, hides: leftOutAtFirst(fields), stamps: AT_FIRST }))}
            more={kindsOffered(kindViews(kindRows, tabbed, table.fields.some((field) => field.name === 'part_of')), look, (one) => save((_, fields, all) => ({ ...kindView(one, all.map((other) => other.name)), hides: leftOutAtFirst(fields), stamps: AT_FIRST })))}
          />
          {/* The board's own action, adding a card, for whoever may. */}
          {writes && (
            <div class="board-acts" role="group" aria-label="Board actions">
              <button type="button" class="board-act" onClick={addCard}>
                <span aria-hidden="true">+</span>
                Add card
              </button>
            </div>
          )}
        </div>
        {/* The view's own search, filter and order, under its tabs on the left; each view has its own. */}
        <TuneRow {...tune} end={unsaved && <DraftBar onSave={writes ? keepChosen : undefined} onReset={forget} />}>
          <FindBox key={view.name} typed={typed} onTyped={setTyped} />
        </TuneRow>
      </div>
      <MovingSaid project={project} />
      <div class="table-body">
      {/* What was read a window at a time is not shown, for the moment until the board has been read whole: laid out by
          what comes first, what each card waits on is worked out of every card, and a table, a list, a gallery and a
          calendar are drawn once, in their view's order (card 944). */}
      {partial && <div class="empty">Reading the board</div>}
      {layout === 'calendar' && !partial && (
        <CalendarLayout
          {...laid}
          by={day}
          onMove={
            day === 'due'
              ? async (row, to) => {
                  await attempt(() => api.changeItem(row.id, { due: to }));
                  heard(row.id);
                }
              : undefined
          }
        />
      )}
      {layout === 'table' && !partial && (
        <TableLayout
          {...laid}
          of={of}
          fields={[...laid.fields, ...stamps]}
          heads={{ view, fields: stamped, groups: table.groups, order_chosen: table.order_chosen, name: 'board', owner: table.owner, at, rows: every, named: laid.named, change: save }}
          lines={lines}
          wrap={wrap}
          ordered={sorts.length > 0}
          sought={typed}
          adding={adding}
          onChange={steadily.change}
          onAdd={addFirst}
        />
      )}
      {(layout === 'list' || layout === 'gallery') && !partial && (
        <div class="rows-page">
          {adding && <NewCard onDone={addFirst} />}
          {/* Sorted for the whole view, a list and a gallery are in its order; as placed, by number as they always were. */}
          {layout === 'list' ? <ListLayout {...laid} fields={inOrder} inOrder={sorts.length > 0} /> : <GalleryLayout {...laid} fields={inOrder} inOrder={sorts.length > 0} />}
        </div>
      )}
      {/* Cards as things and what each waits on or names as lines (`rowgraph.tsx`), of every card the view holds. */}
      {layout === 'graph' && !partial && (
        <RowGraph of={{ project, name: 'board' }} at={at} rows={rows} fields={table.fields} named={laid.named} group={table.fields.find((field) => field.name === view.group)} what="card" onOpen={open} />
      )}
      {layout === 'order' && !partial && (
        <OrderLayout fields={table.fields} rows={rows} every={every} named={laid.named} by={view.by} doneBy={view.done ?? null} group={banded?.name ?? null} at={at} what="card" onOpen={open} opened={words.length > 0} above={adding && <NewCard onDone={addFirst} />} marks={(row) => (
            <>
              <CardKind card={board.items.find((item) => item.id === row.id)!} kinds={kindRows} releases={releaseRows} cards={board.items} finished={board.columns.at(-1)} />
              <CardMarks item={board.items.find((item) => item.id === row.id)!} holds={holdsOf(holding, row.id)} said={talked[row.id]} blockers={blockersNow(board.items.find((item) => item.id === row.id)!)} />
            </>
          )} />
      )}
      {layout === 'board' && <Bands rows={rows} by={banded} named={laid.named} at={at} opened={words.length > 0} each={(only, _, key) => <div class="board" data-board={project}>
        {board.columns.map((column, nth) => {
          // Of the cards the view holds in the column (and the band), those with the words typed, as its lane shows them.
          const inBand = (item: Item) => !banded || key === undefined || (key === '' ? holds(byId.get(item.id)!, banded).length === 0 : holds(byId.get(item.id)!, banded).includes(key));
          const here = only && new Set(only.map((row) => row.id));
          const all = inView.filter((item) => item.status === column && inBand(item));
          const shownHere = items.filter((item) => item.status === column && (!here || here.has(item.id)));
          const lane = laneOf(view, column);
          // Read a window at a time, a column counts every card it has, and is shown in the order it was read in.
          const total = windowed ? totalOf(board, column) : all.length;
          const word = lane.sort ?? whole;
          const order = board.windows?.[column]?.sort ?? (word ? shownAs(word, total) : 'sorted');
          const laned = laneCards(shownHere, shownHere.map(rowOf), lane, table.fields, priorities, whole);
          const every = order === 'arrived' ? arrived(laned) : laned;
          // Read a page at a time, the column shows its page, with its pager at its foot in place of Show more.
          const page = paged(column, every, windowed ? total : every.length);
          const cards = page?.cards ?? every;
          const said = saidOf(rules, column);
          return (
            <BoardColumn
              key={column}
              column={column}
              keyed={{ project, nth, count: board.columns.length }}
              cards={cards}
              left={page ? 0 : leftOf(board, column)}
              pager={page?.pager}
              page={page?.at}
              onMore={() => showMore(column)}
              carrying={carrying}
              onDrop={(before) => void drop(column, before, cards, order === 'arrived')}
              faces={faces}
              head={
                <div class="column-head">
                  <span class="grow column-name">
                    <span>{column}</span>
                    <ColumnMenu project={project} column={column} sat={sat} said={said} bot={rules.bot} lane={lane} sort={whole ?? undefined} shown={every.length} total={total} fields={table.fields} rows={all.map(rowOf)} named={laid.named} onLane={laneSaved(column)} />
                  </span>
                  {/* What the bot's rules say of the column, one plain sentence under its name, only where it tells something. */}
                  {said?.head && (
                    <span class="faint column-rule" title={said.head}>
                      {said.head}
                    </span>
                  )}
                  <ColumnCount lane={lane} sought={words.length > 0} shown={every.length} total={total} onClear={filtering(lane) ? () => laneSaved(column)(cleared(lane)) : undefined} />
                </div>
              }
            />
          );
        })}
      </div>} />}
      </div>
    </div>
    </TableWith>
    {shaping && <Columns project={project} board={board} adding={shaping === 'add'} onClose={() => setShaping(null)} />}
    </>
  );
}

/**
 * Changing a board's columns. They are arranged by the board itself
 * (`POST /board/<project>/columns`), which keeps them as the order
 * somebody chose, with any column added here: the board's blueprint
 * applied again, or a new version of it, keeps them where they are and
 * puts only a column of its own that is new after the one it follows.
 * Applied again with other `columns` the board follows the blueprint
 * as before; arranging says the whole of the board's columns.
 */
function Columns({ project, board, adding, onClose }: { project: string; board: Board; adding: boolean; onClose: () => void }) {
  const [columns, setColumns] = useState<Option[]>(board.columns);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  // The instance that holds the board, once it is known; `null` for a board from before boards were made by what runs.
  const [holder, setHolder] = useState<string | null | undefined>(undefined);
  useEffect(() => {
    void api.collections(project).then(
      (all) => setHolder(all.find((one) => one.name === 'board')?.owner ?? null),
      () => setHolder(null),
    );
  }, [project]);
  const same = columns.length === board.columns.length && columns.every((column, index) => String(column) === board.columns[index]);

  const apply = async () => {
    setBusy(true);
    setError('');
    try {
      await api.boardColumns(project, columns.map(String));
      onClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal onClose={onClose}>
      <h2>The board's columns</h2>
      <div class="field-of-pills">
        <span>Left to right. Type to add one; drag one by its grip to move it.</span>
        <Select label="columns" chosen={board.columns} many makes ordered focused={adding} onChange={setColumns} />
        <span class="faint">They are the board's: applying it again keeps them where they are. A column with cards still in it cannot be removed.</span>
      </div>
      {error && <p class="error-text">{error}</p>}
      <div class="row">
        {holder && (
          <button
            type="button"
            class="ghost link"
            onClick={() => {
              onClose();
              openTab({ kind: 'instance', id: holder });
            }}
          >
            What runs it, and its runs
          </button>
        )}
        <span class="grow" />
        <button type="button" onClick={onClose}>
          Cancel
        </button>
        <button class="primary" disabled={busy || same || columns.length === 0} onClick={() => void apply()}>
          {busy ? 'Applying' : 'Apply'}
        </button>
      </div>
    </Modal>
  );
}

/** The items as they will be once `id` is in `column`, before `before`. */
export function moved(items: Item[], id: string, column: string, before: string | null): Item[] {
  const others = items.filter((item) => item.status === column && item.id !== id).sort((a, b) => a.position - b.position);
  const index = before ? others.findIndex((item) => item.id === before) : -1;
  const at = index < 0 ? others.length : index;
  const above = others[at - 1]?.position;
  const below = others[at]?.position;
  const position = above === undefined ? (below ?? 1) - 1 : below === undefined ? above + 1 : (above + below) / 2;
  return items.map((item) => (item.id === id ? { ...item, status: column, position } : item));
}

/**
 * A card's title written in place, over a list, a gallery or an order of the cards: added to the board's
 * first column on Enter or as the field is left. A board's columns have none, and no `+` either: a card is
 * added in the drawer (`newcard.tsx`).
 */
function NewCard({ onDone }: { onDone: (title: string) => void }) {
  const [title, setTitle] = useState('');
  const input = useFocus<HTMLInputElement>();
  // Pressing Enter also takes the cursor out of the field as it goes away;
  // whichever comes first is the answer, and there is only one.
  const answered = useRef(false);
  const done = (text: string) => {
    if (answered.current) return;
    answered.current = true;
    onDone(text);
  };
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        done(title.trim());
      }}
    >
      <input
        ref={input}
        value={title}
        placeholder="What needs doing? Enter to add"
        onInput={(event) => setTitle(event.currentTarget.value)}
        onFocusOut={() => done(title.trim())}
        onKeyDown={(event) => event.key === 'Escape' && done('')}
      />
    </form>
  );
}

function openCard(item: Item, about: About, changed: () => void, at?: number): void {
  // Each card's form is its own: one opened while another is showing does not take over what was typed for that one.
  drawer.value = {
    title: item.id,
    body: () => <CardForm key={item.id} item={item} about={about} at={at} onChanged={changed} onDone={() => (drawer.value = null)} />,
    gone: goneBy(() => api.record(item.id)),
    page: { tab: { kind: 'board', project: item.project }, card: item.id },
  };
}
