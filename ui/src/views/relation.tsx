// A field that names records of another table (`record`, `records`), as a
// relation is in Notion: what it names is shown by what each is called,
// each opens what it names, and what it names is chosen from that table's
// records by typing some of what one is called, never by writing an id.
//
// The picker (`RelationPick`) is not a choice among tags, which a table of
// hundreds of cards would make a wall of: what is linked is listed plainly
// by what each is called, each with its Go to and its remove, and under
// them an Add box searches the named table a few rows at a time
// (`linkpick.ts`), offering the last edited before anything is typed. It
// never reads that table whole. It is used in a table's cell, in a
// record's form and among a document's properties (`docprops.tsx`), so a
// relation is chosen the same way wherever it is. A relation of pages
// (`of: ['@pages']`) offers the pages whoever looks may read, found by
// title among those the client has whole already (`pagerelation.ts`), each
// with its icon; one named that they may not read is a hidden page.

import { useEffect, useId, useMemo, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { coalesce } from '../events.ts';
import { fileOf } from '../library.ts';
import { adding, askedFor, idsTyped, moved, offered, offering, offerSaid, READ_ON, removing, TYPING } from '../linkpick.ts';
import type { Offer } from '../linkpick.ts';
import { rowsApi } from '../rowsapi.ts';
import type { Asked } from '../rowsapi.ts';
import { rowWords } from '../sits.ts';
import { PAGES, iconOfRow, namesPages, pageOffers } from '../pagerelation.ts';
import { SOURCES, TABLES } from '../pipelinerows.ts';
import { PROCESSES_LIST } from '../processrows.ts';
import type { Tab } from '../tab.ts';
import { tabKey } from '../tab.ts';
import { drawerScope, remember } from '../returned.ts';
import { tabOfPage } from '../shelf.ts';
import { active, collections, openTab, showCard } from '../store.ts';
import { topics, wantTopics } from '../topicsread.ts';
import { HIDDEN_PAGE, idsOf, knownBy, namedAll } from '../table.ts';
import type { Field, Named, Row } from '../table.ts';
import { classes } from '../util.ts';
import { showRow } from './records.tsx';
import { NamedWords, hiddenSaid } from './pagenamed.tsx';
import { HIDDEN_CARD, WITHHELD_WHY, acrossSaid, cardsElsewhere, readAcross } from '../crossboard.ts';
import type { Across } from '../crossboard.ts';
import { offer } from './rowmenu.tsx';
import { DETAILS } from './recordtabs.tsx';
import { placeFrom } from './sametab.tsx';
import { signs } from './signs.tsx';

/**
 * Opens the record `id` of the table `name`: a document as its file, a
 * card on its board, any other record in its table's form. Its row is taken from what was read
 * of the table where it was (`rows`), and asked for where it was not.
 */
export function openNamed(project: string, name: string, id: string, rows?: Named[string]['rows']): void {
  // A table a list names (a pipeline's, `pipelinerows.ts`) opens as its line in the side panel does; a source is no page.
  if (name === TABLES) return openTab(tableTab(project, id));
  if (name === SOURCES) return;
  // A process Activity's Processes names (what one is under) opens as itself.
  if (name === PROCESSES_LIST) return openTab({ kind: 'instance', id });
  // A page opens as a page does from the Pages panel: a wiki's as a page, a library's document as its file.
  if (name === PAGES) {
    const line = topics.peek().find((one) => one.id === id);
    if (line) openTab(tabOfPage(line));
    return;
  }
  // A card opens on its board at its Details, and a row over its table at its Details, in the place of what was
  // showing where that is a table (`sametab.tsx`, card 1096); a card from a channel in the panel beside it, as ever.
  if (name === 'board') {
    if (active.value.startsWith('channel:')) return showCard(id, project);
    atDetails({ kind: 'board', project }, `card-tab:${id}`);
    placeFrom({ kind: 'board', project }, active.value, { item: id });
    return;
  }
  const table = (collections.value[project] ?? []).find((one) => one.name === name);
  if (table?.store !== 'documents') {
    atDetails({ kind: 'table', project, name }, `row-tab:${id}`);
    showRow(project, name, id, (tab) => placeFrom(tab, active.value));
    return;
  }
  const row = rows?.find((one) => one.id === id);
  if (row) openTab({ kind: 'file', project, path: fileOf(table, row) });
  else void api.record(id).then((read) => openTab({ kind: 'file', project, path: fileOf(table, read) }), () => showRow(project, name, id));
}

/** What the drawer of `tab` shows of the record it opens next (`kept`, its tabs' key): its Details, whatever was shown before. */
function atDetails(tab: Tab, kept: string): void {
  remember(drawerScope(tabKey(tab)), kept, { is: DETAILS });
}

/** A table of `project` by its name, as its tab: the board, a library, mockups, else a table. */
export function tableTab(project: string, name: string): Tab {
  const table = (collections.value[project] ?? []).find((one) => one.name === name);
  if (name === 'board') return { kind: 'board', project };
  if (table?.store === 'documents') return { kind: 'library', project, name };
  if (table?.store === 'mockups') return { kind: 'mockups', project, name };
  return { kind: 'table', project, name };
}

/** What one record of the table `name` is gone to as: a card on a board, and else what the table calls one of its rows. */
export function goneToAs(project: string, name: string): string {
  if (name === 'board') return 'card';
  if (name === PAGES) return 'page';
  return rowWords((collections.value[project] ?? []).find((one) => one.name === name) ?? name).one;
}

/**
 * What a relation names, each by what it is called and pressed to open
 * it; one that is gone is said as it was named, struck, and opens nothing.
 */
export function RelationLinks({ project, field, value, others }: { project: string; field: Field; value: unknown; others: Named }) {
  const of = field.of[0] ?? '';
  const pages = namesPages(field);
  const all = namedAll(field, value, others);
  if (all.length === 0) return null;
  return (
    <span class="relation-links">
      {all.map((one) =>
        one.gone ? (
          <span key={one.id} class="cell-names gone" title={`There is no ${one.id} in ${of} any more`}>
            <s>{one.words}</s>
          </span>
        ) : one.hidden ? (
          <span key={one.id} class="cell-names" title={hiddenSaid}>
            <NamedWords one={one} pages />
          </span>
        ) : (
          <button key={one.id} type="button" class="relation-link" data-id={one.id} title={`Open ${one.words}${pages ? '' : `, of ${of}`}`} aria-label={`Open ${one.words}`} onClick={() => openNamed(project, of, one.id, others[of]?.rows)}>
            <NamedWords one={one} pages={pages} />
            {/* The arrow every link that opens a page has, as a relation's cell has it (card 1096). */}
            <span class="relation-link-arrow" aria-hidden="true">
              {signs.openOut(12)}
            </span>
          </button>
        ),
      )}
    </span>
  );
}

/**
 * A window of the named table as `asked`, read on from where an answer got to while it fell short (a search looks at
 * so many rows an answer) and holds fewer than were asked for, up to `READ_ON` answers.
 */
async function reading(project: string, of: string, asked: Asked): Promise<{ rows: Row[] }> {
  const rows: Row[] = [];
  let from: Asked['from'] = undefined;
  for (let answers = 0; answers < READ_ON; answers += 1) {
    const answer = await rowsApi.window(project, of, { ...asked, from, limit: (asked.limit ?? 0) - rows.length });
    rows.push(...answer.rows);
    if (!answer.short || !answer.after || rows.length >= (asked.limit ?? 0)) break;
    from = { after: answer.after };
  }
  return { rows };
}

/** One of something, said with its article: `a card`, `an attempt`. */
const an = (one: string): string => `${/^[aeiou]/i.test(one) ? 'an' : 'a'} ${one}`;

/**
 * The rows `ids` of the table `of` name, by id: those the page has read
 * (`others`) and those this has read, and the rest asked for once. An id
 * the daemon says is not there is `null`.
 */
function useLinked(project: string, of: string, ids: string[], others: Named, seen: Map<string, Row>): Map<string, Row | null> {
  const [read, setRead] = useState<Map<string, Row | null>>(new Map());
  const asked = useRef(new Set<string>());
  const there = others[of];
  const found = new Map<string, Row | null>();
  const missing: string[] = [];
  for (const id of ids) {
    const row = there?.rows.find((one) => one.id === id) ?? seen.get(id) ?? read.get(id);
    if (row !== undefined) found.set(id, row);
    else if (there?.gone?.has(id)) found.set(id, null);
    // Every row whoever looks may read is there already: one that is not is not theirs to ask for.
    else if (!there?.hidden) missing.push(id);
  }
  const asking = missing.filter((id) => !asked.current.has(id));
  useEffect(() => {
    if (asking.length === 0 || !project || !of) return;
    asking.forEach((id) => asked.current.add(id));
    void rowsApi.seen(project, of, {}, asking).then(
      (answer) => setRead((was) => new Map([...was, ...answer.rows.map((one) => [one.id, one.row] as const)])),
      () => asking.forEach((id) => asked.current.delete(id)),
    );
  }, [asking.join(' ')]);
  return found;
}

/**
 * What a relation names, picked from the table it names (`field.of`): one
 * (`record`) or as many as are wanted (`records`). What is linked is listed
 * by what each is called, its name pressed for a menu that goes to it (Go
 * to card) and its × removing it. The Add box offers the rows of that table
 * last edited, and what is typed is searched for there, a few rows at a
 * time (`linkpick.ts`); the arrows go through what is offered, Enter adds,
 * Escape closes, and Backspace in the empty box removes the last. It says
 * each change as ids, or nothing for none.
 */
export function RelationPick({ project, field, value, others, self, withheld = 0, label, focused, placeholder, onChange }: { project: string; field: Field; value: unknown; others: Named; self?: string; withheld?: number; label: string; focused?: boolean; placeholder?: string; onChange: (next: string | string[] | null) => void }) {
  const many = field.kind === 'records';
  const of = field.of[0] ?? '';
  // A relation of pages is picked from the pages the client has whole already (`pagerelation.ts`), by title.
  const pages = namesPages(field);
  const table = (collections.value[project] ?? []).find((one) => one.name === of);
  const fields = table?.fields ?? others[of]?.fields ?? [];
  // A board's rows are its cards, whatever the board is titled.
  const words = pages ? { one: 'page', many: 'pages' } : of === 'board' ? { one: 'card', many: 'cards' } : rowWords(table ?? of);
  const [held, setHeld] = useState<string[]>(() => idsOf(value));
  const [typed, setTyped] = useState('');
  const [open, setOpen] = useState(false);
  const [offers, setOffers] = useState<Offer[] | null>(null);
  // What was typed when what is offered was asked for: until it is what is in the box, what is offered is of words gone.
  const [offersFor, setOffersFor] = useState('');
  // Enter was given before what was typed was read: the first found is added as it comes.
  const entered = useRef(false);
  const [marked, setMarked] = useState(0);
  // Whether the mark was moved with the arrows since what is offered came: until it is, Enter with nothing typed is
  // the form's, not this field's (a form that opens with the caret here must not have a row added by it).
  const [aimed, setAimed] = useState(false);
  // Every row this has read of the named table, so that one added is called by its name at once.
  const seen = useRef(new Map<string, Row>());
  const turn = useRef(0);
  const root = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const list = useId();
  const linked = useLinked(project, of, held, others, seen.current);
  // A board's Waits on names cards of other boards the person may read too, each with its project beside it, and one
  // they may not read as only that (`crossboard.ts`): what the card names of them is read once, what is added kept.
  const crossing = of === 'board' && field.depends === true;
  const [crossed, setCrossed] = useState<Map<string, Across>>(new Map());
  const cross = (ones: Across[]) => setCrossed((was) => new Map([...was, ...ones.flatMap((one) => (one.id ? [[one.id, one] as const] : []))]));
  useEffect(() => {
    if (crossing && self) void readAcross(self).then((read) => cross(read.waits_on), () => undefined);
  }, [crossing, self]);

  // What is offered for what is typed: read from the daemon, the last answer asked for kept and every earlier one not.
  const read = async (words: string, now: string[]) => {
    const mine = ++turn.current;
    if (pages) {
      wantTopics();
      const fresh = pageOffers(topics.peek(), words, [...now, ...(self ? [self] : [])], offering(words));
      setOffers(fresh);
      setOffersFor(words.trim());
      setMarked(0);
      setAimed(false);
      if (entered.current) {
        entered.current = false;
        if (fresh[0]) add(fresh[0].id, now);
      }
      return;
    }
    const asked = reading(project, of, askedFor(words, now.length + (self ? 1 : 0)));
    const ids = idsTyped(words, [...seen.current.keys(), ...now]);
    const byId = ids.length > 0 ? rowsApi.seen(project, of, {}, ids).then((answer) => answer.rows.flatMap((one) => (one.row ? [one.row] : [])), () => [] as Row[]) : Promise.resolve([] as Row[]);
    const elsewhere = crossing ? cardsElsewhere(project, words).catch(() => [] as Across[]) : Promise.resolve([] as Across[]);
    try {
      const [window, exact, theirs] = await Promise.all([asked, byId, elsewhere]);
      for (const row of [...window.rows, ...exact]) seen.current.set(row.id, row);
      if (mine !== turn.current) return;
      cross(theirs);
      const away = theirs.filter((one) => one.id && !now.includes(one.id)).map((one) => ({ id: one.id!, words: acrossSaid(one).words, beside: one.project }));
      const fresh = [...offered(exact, window.rows, now, self, fields, offering(words)), ...away];
      setOffers(fresh);
      setOffersFor(words.trim());
      setMarked(0);
      setAimed(false);
      if (entered.current) {
        entered.current = false;
        if (fresh[0]) add(fresh[0].id, now);
      }
    } catch {
      if (mine === turn.current) setOffers([]);
    }
  };
  const later = useRef<{ words: string; now: string[] }>({ words: '', now: [] });
  const typing = useMemo(() => coalesce(() => void read(later.current.words, later.current.now), TYPING), [project, of]);

  useEffect(() => {
    if (focused) input.current?.focus();
  }, []);
  // The pages come once they are read, and change as they do: what is offered of them is worked out again.
  const lines = pages ? topics.value : null;
  useEffect(() => {
    if (pages && open) void read(later.current.words, later.current.now);
  }, [lines]);

  const change = (next: string[]) => {
    setHeld(next);
    onChange(many ? next : (next[0] ?? null));
  };
  const add = (id: string, from = held) => {
    const next = adding(from, id, many);
    change(next);
    setTyped('');
    // A search still to be read is of words no longer in the box.
    later.current = { words: '', now: next };
    if (!many) {
      // One is the answer: the picker is done with, as a press on it is.
      input.current?.blur();
      return;
    }
    void read('', next);
  };
  const remove = (id: string) => {
    const next = removing(held, id);
    change(next);
    later.current = { words: typed, now: next };
    if (open) void read(typed, next);
  };
  const goTo = (id: string, words: string) => (button: HTMLElement) => {
    const at = button.getBoundingClientRect();
    const go = { label: `Go to ${goneToAs(project, of)}`, act: () => openNamed(project, of, id, others[of]?.rows) };
    offer({ x: at.left, y: at.bottom + 4 }, [go], { from: button, label: words });
  };

  const shown = offers ?? [];
  const at = Math.min(marked, Math.max(shown.length - 1, 0));
  const said = (id: string) => {
    const row = linked.get(id);
    const theirs = row ? undefined : crossed.get(id);
    if (theirs) return acrossSaid(theirs).words;
    return row ? knownBy(row, fields) : pages ? HIDDEN_PAGE : id;
  };
  return (
    <div
      class={classes('link-pick', open && 'open')}
      ref={root}
      onFocusOut={(event) => {
        if (root.current?.contains(event.relatedTarget as Node | null)) return;
        setOpen(false);
        setTyped('');
        turn.current += 1;
      }}
    >
      {held.length + withheld > 0 && (
        <ul class="link-pick-linked" aria-label={`Linked in ${label}`}>
          {held.map((id) => {
            const row = linked.get(id);
            const theirs = row ? undefined : crossed.get(id);
            if (theirs) return <CrossLinked key={id} one={theirs} id={id} onRemove={() => remove(id)} />;
            const gone = row === null;
            const hidden = pages && row === undefined;
            const words = said(id);
            return (
              <li key={id} class={classes('link-pick-one', gone && 'gone')} title={gone ? `There is no ${id} in ${of} any more` : hidden ? hiddenSaid : id}>
                {gone ? (
                  <span class="link-pick-name truncate">
                    <s>{id}</s> <span class="faint">no longer there</span>
                  </span>
                ) : hidden ? (
                  <span class="link-pick-name truncate">
                    <NamedWords one={{ words, hidden: true }} pages />
                  </span>
                ) : (
                  <button type="button" class="link-pick-name truncate" aria-haspopup="menu" onClick={(event) => goTo(id, words)(event.currentTarget)}>
                    <NamedWords one={{ words, icon: iconOfRow(row) }} pages={pages} />
                  </button>
                )}
                <button type="button" class="link-pick-x ghost" aria-label={`Remove ${words}`} title={`Remove ${words}`} onMouseDown={(event) => event.preventDefault()} onClick={() => remove(id)}>
                  ×
                </button>
              </li>
            );
          })}
          {/* Cards of other boards it names that the person may not read: only how many, nothing to press or remove, and
              kept by whatever they save (card 1119). */}
          {Array.from({ length: withheld }, (_, at) => (
            <li key={`withheld-${at}`} class="link-pick-one link-pick-across link-pick-withheld" title={WITHHELD_WHY}>
              <span class="link-pick-name truncate faint">{HIDDEN_CARD}</span>
            </li>
          ))}
        </ul>
      )}
      {
        <input
          ref={input}
          class="link-pick-add"
          role="combobox"
          aria-label={label}
          aria-expanded={open}
          aria-controls={list}
          aria-autocomplete="list"
          aria-activedescendant={open && shown.length > 0 ? `${list}-${at}` : undefined}
          value={typed}
          placeholder={held.length === 0 && placeholder ? placeholder : many ? `Add ${an(words.one)}` : held.length === 0 ? `Choose ${an(words.one)}` : `Change the ${words.one}`}
          onFocusIn={() => {
            if (open) return;
            setOpen(true);
            setOffers(null);
            void read(typed, held);
          }}
          onInput={(event) => {
            const now = event.currentTarget.value;
            setTyped(now);
            later.current = { words: now, now: held };
            typing();
          }}
          onKeyDown={(event) => {
            if (event.key === 'Escape' && open) {
              // The drawer or the form this is in closes on Escape too; this one is for what is open here.
              event.stopPropagation();
              input.current?.blur();
            } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
              event.preventDefault();
              setAimed(true);
              setMarked(moved(at, event.key === 'ArrowDown' ? 1 : -1, shown.length));
            } else if (event.key === 'Enter' && typed.trim() !== '' && offersFor !== typed.trim()) {
              // What is offered is of words typed before: the first of what these find is added once it is read.
              event.preventDefault();
              entered.current = true;
              void read(typed, held);
            } else if (event.key === 'Enter' && (typed.trim() !== '' || aimed) && shown[at]) {
              event.preventDefault();
              add(shown[at]!.id);
            } else if (event.key === 'Backspace' && typed === '' && held.length > 0) {
              event.preventDefault();
              remove(held.at(-1)!);
            }
          }}
        />
      }
      {open && (
        <div class="link-pick-menu">
          <div class="link-pick-hint">{offerSaid(typed, shown.length, offers === null || offersFor !== typed.trim(), words.many)}</div>
          <div id={list} role="listbox" aria-label={`${label} options`}>
            {shown.map((one, index) => (
              <div
                key={one.id}
                id={`${list}-${index}`}
                class={classes('link-pick-option', index === at && 'marked')}
                role="option"
                // Called what it is called; its id beside it is for the eye, to tell two called alike apart.
                aria-label={one.words}
                aria-selected={index === at}
                // Not to take the caret out of the box.
                onMouseDown={(event) => event.preventDefault()}
                onMouseMove={() => setMarked(index)}
                onClick={() => add(one.id)}
              >
                <span class="truncate">{pages ? <NamedWords one={{ words: one.words, icon: one.icon ?? null }} pages /> : one.words}</span>
                {one.beside && <span class="link-pick-beside faint">{one.beside}</span>}
                <span class="link-pick-id faint">{one.id}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

/**
 * A card of another board a card waits on, as the picker lists it: by its title with its project beside it, pressed to
 * open it on its board; one the person may not read only as that, with its id on hovering; each with its ×.
 */
function CrossLinked({ one, id, onRemove }: { one: Across; id: string; onRemove: () => void }) {
  const { words, beside } = acrossSaid(one);
  return (
    <li class="link-pick-one link-pick-across" title={one.hidden ? WITHHELD_WHY : `${id}, of ${beside}`}>
      {one.hidden ? (
        <span class="link-pick-name truncate faint">{words}</span>
      ) : (
        <button type="button" class="link-pick-name truncate" onClick={() => openNamed(one.project ?? '', 'board', id)}>
          {words} <span class="link-pick-beside faint">{beside}</span>
        </button>
      )}
      <button type="button" class="link-pick-x ghost" aria-label={`Remove ${words}`} title={`Remove ${words}`} onMouseDown={(event) => event.preventDefault()} onClick={onRemove}>
        ×
      </button>
    </li>
  );
}
