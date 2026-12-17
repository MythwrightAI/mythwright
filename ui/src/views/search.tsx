// Search across everything its reader may read: what is written in files,
// documents, blueprints, messages, cards, rows and topics (with what was
// said on them), and projects, channels, people, agents and runs by what
// they are called. Opened by Ctrl and K, and by Ctrl, Shift and F.
//
// The index is kept by the daemon in the background. While it is catching
// up, searching still works on what has been indexed so far, and the bar at
// the bottom says how far along it is.

import type { ComponentChildren } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, SEARCH_LIMIT } from '../api.ts';
import type { Hit } from '../api.ts';
import { chips, said, without } from '../queried.ts';
import { isArchived } from '../archived.ts';
import { heldHits, merged } from '../heldhits.ts';
import type { Held } from '../heldhits.ts';
import { stopped } from '../sent.ts';
import { active, attempt, channels, indexing, openTab, paletteOpen, paletteWith, projectName, projects, tabs } from '../store.ts';
import { tabKey } from '../tab.ts';
import { topics } from '../topicsread.ts';
import { showReply } from '../topicshown.ts';
import { Modal, useFocus } from '../ui.tsx';
import { count, found } from '../util.ts';
import { showRow } from './records.tsx';
import { TopicIcon } from './pageicon.tsx';
import { readAbout } from './seen.tsx';

const MARK_START = '';
const MARK_END = '';
const KINDS: Record<Hit['kind'], string> = {
  file: 'file',
  message: 'message',
  card: 'card',
  document: 'document',
  record: 'row',
  topic: 'page',
  project: 'project',
  channel: 'channel',
  person: 'person',
  agent: 'agent',
  run: 'run',
};
/** What a search can be narrowed to, as it is offered: everything, or one kind of thing. */
export const NARROWED: [Hit['kind'] | null, string][] = [
  [null, 'All'],
  ['topic', 'Pages'],
  ['document', 'Documents'],
  ['record', 'Rows'],
  ['file', 'Files'],
  ['message', 'Messages'],
  ['card', 'Cards'],
  ['project', 'Projects'],
  ['channel', 'Channels'],
  ['person', 'People'],
  ['agent', 'Agents'],
  ['run', 'Runs'],
];

/** What a hit is shown as: its kind, and of something said on a topic, a reply. */
function kindOf(hit: Hit): string {
  return hit.kind === 'topic' && hit.link.reply !== undefined ? 'reply' : KINDS[hit.kind];
}

/** The project of the tab being looked at, where it is one's: what is of it counts for more. */
function lookedAt(): string | undefined {
  const tab = tabs.value.find((one) => tabKey(one) === active.value);
  if (!tab) return undefined;
  if (tab.kind === 'project') return tab.id;
  return 'project' in tab && typeof tab.project === 'string' ? tab.project : undefined;
}

/**
 * Whether a hit is an archived channel or conversation, or something said in one: found as ever, and said to be archived,
 * as its page says at its head (card 1456), by what the page read of the channels.
 */
function archivedIn(hit: Hit): boolean {
  const channel = hit.link.channel;
  if (!channel || (hit.kind !== 'message' && hit.kind !== 'channel')) return false;
  return isArchived(channels.value.find((one) => one.id === channel || one.name === channel));
}

/** Where a hit is, in words: its project, and where in it where that says more. */
function whereOf(hit: Hit): string {
  return [hit.project ? projectName(hit.project) : null, hit.place].filter(Boolean).join(' · ');
}

/** What a search answered: what it found (`null` while nothing is asked), and what it searched instead where words found nothing. */
export interface Answer {
  hits: Hit[] | null;
  instead: string | null;
}
const UNASKED: Answer = { hits: null, instead: null };

/**
 * How long typing is let go on before the daemon is asked, in ms: one asked at each key would answer in time (a search
 * takes the engine 2 to 25 ms since card 1300, and one made stale is stopped), and this lets a run of keys pressed
 * together go as one. A kind chosen asks at once (card 1301).
 */
export const TYPING = 40;

/**
 * What `text` finds among `kind`, and which hit is chosen. The dialog and the Search panel ask the same way. What the
 * page holds that answers it by name is shown the moment it is typed, and as soon as the page has read it
 * (`heldhits.ts`); the daemon is asked a moment after typing stops, a question replaced since stopped and its answer
 * dropped, and what it answers is put after what was shown, which stays where it was. `first` is what to show until the
 * first answer comes (what the panel was left showing), and `keep` is told each answer as it is shown.
 */
export function useSearched(text: string, kind: Hit['kind'] | null, first: Answer = UNASKED, keep?: (answer: Answer) => void) {
  // What the daemon answered last: shown under what the page holds until it answers what is asked now.
  const [answer, setAnswer] = useState<Answer>(first);
  const [chosen, setChosen] = useState(0);
  const asked = useRef(text);
  const page: Held = { projects: projects.value, channels: channels.value, pages: topics.value };
  const held = useMemo(() => (text.trim() ? heldHits(text, kind, page) : []), [text, kind, page.projects, page.channels, page.pages]);
  useEffect(() => {
    const typed = asked.current !== text;
    asked.current = text;
    if (typed) setChosen(0);
    if (!text.trim()) {
      setAnswer(UNASKED);
      keep?.(UNASKED);
      return;
    }
    const stop = new AbortController();
    const here = lookedAt();
    const answered = (next: Answer) => {
      setAnswer(next);
      keep?.({ hits: merged(held, next.hits), instead: next.instead });
    };
    const ask = () => {
      void api
        .search(text.trimStart(), undefined, kind ?? undefined, here, stop.signal)
        .then((found) => {
          if (stop.signal.aborted) return;
          answered({ hits: found.hits, instead: found.instead ?? null });
          // One of what was shown at once stays chosen: it is where it was.
          setChosen((was) => (was < held.length ? was : 0));
          indexing.value = found.index;
        })
        .catch((err) => {
          if (!stop.signal.aborted && !stopped(err)) answered({ hits: [], instead: null });
        });
    };
    const timer = setTimeout(ask, typed ? TYPING : 0);
    return () => {
      stop.abort();
      clearTimeout(timer);
    };
  }, [text, kind]);
  return { hits: text.trim() ? merged(held, answer.hits) : answer.hits, instead: answer.instead, chosen, setChosen };
}

/** Up and Down through what was found, and Enter opens the one chosen: the same in the dialog and the panel. */
export function hitKeys(event: KeyboardEvent, hits: Hit[] | null, chosen: number, choose: (nth: number) => void, open: (hit: Hit) => void): void {
  if (!hits || hits.length === 0) return;
  if (event.key === 'ArrowDown') {
    event.preventDefault();
    choose((chosen + 1) % hits.length);
  } else if (event.key === 'ArrowUp') {
    event.preventDefault();
    choose((chosen - 1 + hits.length) % hits.length);
  } else if (event.key === 'Enter') {
    event.preventDefault();
    open(hits[chosen]!);
  }
}

/** The kinds of thing a search can be narrowed to, one pressed. The caret stays in the box: narrowing is part of asking. */
export function KindPills({ kind, onKind, class: more }: { kind: Hit['kind'] | null; onKind: (kind: Hit['kind'] | null) => void; class?: string }) {
  return (
    <div class={more ? `pills ${more}` : 'pills'} role="group" aria-label="Look among">
      {NARROWED.map(([one, name]) => (
        <button key={name} type="button" aria-pressed={kind === one} onMouseDown={(event) => event.preventDefault()} onClick={() => onKind(one)}>
          {name}
        </button>
      ))}
    </div>
  );
}

/** One thing found: its kind, what it is called and where it is, and the words in it that matched. */
export function HitLine({ hit, chosen, onChoose, onOpen }: { hit: Hit; chosen: boolean; onChoose: () => void; onOpen: () => void }) {
  return (
    <button class="hit" role="option" aria-selected={chosen} onMouseMove={onChoose} onClick={onOpen}>
      <span class="row">
        <span class="badge plain">{kindOf(hit)}</span>
        {hit.kind === 'topic' && hit.link.id && <TopicIcon id={hit.link.id} size={14} />}
        <strong class="truncate">{hit.title}</strong>
        {archivedIn(hit) && <span class="badge plain hit-archived">Archived</span>}
        <span class="grow" />
        {whereOf(hit) && <span class="faint truncate hit-where">{whereOf(hit)}</span>}
      </span>
      <span class="snippet">{marked(hit.snippet)}</span>
    </button>
  );
}

/** What stands where nothing was found yet: what to do while nothing is typed, and that nothing matches once something is. */
export function HitsNone({ hits }: { hits: Hit[] | null }) {
  const progress = indexing.value;
  const busy = progress && progress.phase !== 'idle';
  if (hits === null) return <div class="empty hits-none">Type to search everything you may read. Results open in a tab.</div>;
  if (hits.length > 0) return null;
  return (
    <div class="empty hits-none">
      <strong>Nothing matches</strong>
      {busy && <span>The index is still being built; try again in a moment.</span>}
    </div>
  );
}

export function Palette() {
  // What a side panel's box handed on, once: opened again by its keys it begins empty.
  const [text, setText] = useState(() => paletteWith.peek().text);
  // The one kind of thing being looked for, or everything.
  const [kind, setKind] = useState<Hit['kind'] | null>(() => paletteWith.peek().kind);
  // What was searched instead of what was typed, where words that found nothing were tried as near ones.
  const { hits, instead, chosen, setChosen } = useSearched(text, kind);
  const input = useFocus<HTMLInputElement>();
  useEffect(() => {
    paletteWith.value = { text: '', kind: null };
    // Typed on from where it was left: the caret after what was handed on, and after anything typed since the keys that
    // opened it, which is already in the box by now (a key pressed at once once went before what was typed, card 1301).
    const end = input.current?.value.length ?? 0;
    input.current?.setSelectionRange(end, end);
  }, []);
  const list = useRef<HTMLDivElement>(null);
  const close = () => (paletteOpen.value = false);

  useEffect(() => list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }), [chosen]);

  const open = (hit: Hit) => {
    close();
    openHit(hit);
  };

  const progress = indexing.value;
  const busy = progress && progress.phase !== 'idle';
  return (
    <Modal wide class="search-dialog" onClose={close}>
      <input
        ref={input}
        class="palette-input"
        value={text}
        placeholder="Search everything"
        aria-label="Search"
        onInput={(event) => setText(event.currentTarget.value)}
        onKeyDown={(event) => hitKeys(event, hits, chosen, setChosen, open)}
      />
      {/* Each filter typed, as a chip of its own that its × takes out of what was typed. */}
      {chips(text).length > 0 && (
        <div class="palette-chips" role="group" aria-label="Filters">
          {chips(text).map((chip) => (
            <span key={`${chip.start}:${chip.key}`} class="palette-chip">
              {said(chip)}
              <button
                type="button"
                class="ghost"
                aria-label={`Remove ${said(chip)}`}
                title="Remove"
                onMouseDown={(event) => event.preventDefault()}
                onClick={() => setText(without(text, chip))}
              >
                ×
              </button>
            </span>
          ))}
        </div>
      )}
      {/* Under what is looked for: how much of it was found, and what the search can be made to do. */}
      <div class="palette-tools">
        <KindPills kind={kind} onKind={setKind} />
        <span class="palette-found" aria-live="polite">
          {hits ? found(hits.length, SEARCH_LIMIT) : ''}
        </span>
        <span class="grow" />
        <button class="ghost" title="Read everything again from the start. Searching goes on working while it does." onClick={() => void attempt(() => api.reindex())}>
          Rebuild the index
        </button>
      </div>
      {instead && hits && hits.length > 0 && (
        <div class="palette-instead" aria-live="polite">
          Showing results for <strong>{instead}</strong>
        </div>
      )}
      <div class="palette-results" ref={list} role="listbox">
        <HitsNone hits={hits} />
        {hits?.map((hit, index) => (
          <HitLine key={hit.reference} hit={hit} chosen={index === chosen} onChoose={() => setChosen(index)} onOpen={() => open(hit)} />
        ))}
      </div>
      <div class="palette-foot">
        {busy ? (
          <>
            <span>{progress.phase === 'scanning' ? 'Looking for what changed' : progress.total === undefined ? 'Indexing' : `Indexing ${progress.done ?? 0} of ${progress.total}`}</span>
            <div class="bar grow" role="progressbar" aria-valuemin={0} aria-valuemax={progress.total} aria-valuenow={progress.done}>
              <i style={`width:${progress.total ? Math.round(((progress.done ?? 0) / progress.total) * 100) : 5}%`} />
            </div>
          </>
        ) : (
          <span class="grow">{progress?.docs !== undefined ? `${count(progress.docs)} documents indexed` : ''}</span>
        )}
        <span class="kbd">Esc</span>
      </div>
    </Modal>
  );
}

/** Opens what was found, at the place in it that matched. */
export function openHit(hit: Hit): void {
  const { link } = hit;
  if (hit.kind === 'message' && link.channel) openTab({ kind: 'channel', id: link.channel }, { message: link.id });
  else if (hit.kind === 'card' && hit.project) openTab({ kind: 'board', project: hit.project }, { item: link.id });
  // A document at the heading nearest what matched: its line, as text, and the heading itself, as blocks or a page.
  else if (hit.kind === 'document' && hit.project && link.path) {
    openTab({ kind: 'file', project: hit.project, path: link.path }, link.line ? { line: link.line } : undefined);
    toPlace(link.heading, matchedIn(hit.snippet));
  }
  else if (hit.kind === 'record' && link.at && link.table && link.id) showRow(link.at, link.table, link.id);
  // Something said on a topic opens its talk there; the topic itself, its page.
  else if (hit.kind === 'topic' && link.id) {
    if (link.reply !== undefined) showReply(link.id, link.reply);
    else {
      openTab({ kind: 'topic', id: link.id });
      toPlace(link.heading, matchedIn(hit.snippet));
    }
  } else if (hit.kind === 'project' && link.id) openTab({ kind: 'project', id: link.id });
  else if (hit.kind === 'channel' && link.channel) openTab({ kind: 'channel', id: link.channel });
  else if ((hit.kind === 'person' || hit.kind === 'agent') && link.actor) readAbout(link.actor, link.name ?? hit.title);
  else if (hit.kind === 'run' && link.run) openTab({ kind: 'run', id: link.run });
  else if (hit.kind === 'run' && link.instance) openTab({ kind: 'instance', id: link.instance });
  else if (hit.project && link.path) openTab({ kind: 'file', project: hit.project, path: link.path });
}

/** The words of a snippet that matched, as the index marked them: the first run of them. */
export function matchedIn(snippet: string): string | undefined {
  const start = snippet.indexOf(MARK_START);
  const end = snippet.indexOf(MARK_END, start + 1);
  return start < 0 || end < 0 ? undefined : snippet.slice(start + 1, end).trim() || undefined;
}

/**
 * Brings what matched into view in the page that has the keyboard, as the page or document opened is drawn: the first
 * block that says `words` after the heading that says `heading` (where it has one), in the middle of the window, or the
 * heading itself where no block says them. Watched for until it is there, for as long as a page takes to be read, and
 * not after. A document seen as its source is taken to its line by its tab (`line`).
 */
function toPlace(heading: string | null | undefined, words: string | undefined): void {
  if (!heading && !words) return;
  const sought = words?.toLowerCase();
  const find = (): HTMLElement | null => {
    const view = document.querySelector('.view[data-focused="true"]');
    if (!view) return null;
    const under = heading ? [...view.querySelectorAll<HTMLElement>(':is(h1, h2, h3, h4, h5, h6)')].find((one) => one.textContent?.trim() === heading) : undefined;
    // A library's document's own heading is its page's title, no heading of its text: what matched is sought from its top.
    if (!sought) return under ?? null;
    const blocks = [...view.querySelectorAll<HTMLElement>(':is(p, li, td, th, blockquote, pre, h1, h2, h3, h4, h5, h6)')];
    const after = (one: HTMLElement) => !under || under === one || Boolean(under.compareDocumentPosition(one) & Node.DOCUMENT_POSITION_FOLLOWING);
    return blocks.find((one) => after(one) && (one.textContent ?? '').toLowerCase().includes(sought)) ?? under ?? null;
  };
  const bring = () => {
    const found = find();
    if (!found) return false;
    found.scrollIntoView({ block: 'center' });
    return true;
  };
  if (bring()) return;
  const watching = new MutationObserver(() => bring() && watching.disconnect());
  watching.observe(document.body, { childList: true, subtree: true });
  setTimeout(() => watching.disconnect(), 4000);
}

/** A snippet with the matched words emphasised. */
export function marked(snippet: string): ComponentChildren[] {
  const out: ComponentChildren[] = [];
  let rest = snippet;
  while (rest.length > 0) {
    const start = rest.indexOf(MARK_START);
    if (start < 0) {
      out.push(rest);
      break;
    }
    const end = rest.indexOf(MARK_END, start);
    if (start > 0) out.push(rest.slice(0, start));
    out.push(<mark>{rest.slice(start + 1, end < 0 ? undefined : end)}</mark>);
    rest = end < 0 ? '' : rest.slice(end + 1);
  }
  return out;
}
