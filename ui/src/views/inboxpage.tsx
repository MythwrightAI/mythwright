// One line of the inbox as a page of its own: what a blueprint told
// whoever is signed in, opened by pressing its line in the box.
//
// Where it is about a card, it is headed by the card (its id and title,
// which open it) and the state the line says it is in, as a badge
// (`toldhead.ts`); otherwise by its first sentence. It says who told it
// (the factory's bot, by its name, and whose words it tells where the line
// kept that they are an agent's) and when, on the clock and from now, and how
// often where it was told again; its words whole, drawn as a channel's
// messages are, with what it asks of a person in a box of its own
// (`toldwords.tsx`); of a card, what can be done to it (`toldacts.tsx`),
// and of anything else what it is about, as something pressed that opens
// it as the line used to (a row over its table, a channel, something
// running); under that what it was told with, in tabs where its parts say
// any (`reviewed.tsx`); and what is done with the line itself: read, made
// to wait unread again, put away. It is read at the width and size of
// what is read (`READING`), as a document is.
//
// It reads the line by its id, which only its owner may (`GET
// /api/inbox/<id>`), and reads it again whenever the daemon says
// something of that line (`inbox.told`, `.read`, `.unread`, `.away`),
// so a page left open follows a telling made again with nothing polled.
// A line that is gone (it went with what it opened) says so.

import { useEffect, useRef } from 'preact/hooks';
import { ApiError } from '../api.ts';
import { fromOf, isOf, offeredOf, recordSaid, sentenceOf, thingOf, toldWhen, wordsOf } from '../inbox.ts';
import { showConnect } from './connect.tsx';
import { FollowedChanges } from './followedchanges.tsx';
import { InvitationActs } from './invitations.tsx';
import type { AboutRow, Changed, Line, Thing } from '../inbox.ts';
import { cardTitles, inbox, opened } from '../inboxed.ts';
import { hashed } from '../kept.ts';
import { piecesOf } from '../linked.ts';
import { attempt, channels, me, openTab, projects } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { actorKind, classes, when } from '../util.ts';
import { READING } from '../appearance.ts';
import { covers } from '../holds.ts';
import { agentOf, cardTitle, stateOf, wordsShown } from '../toldhead.ts';
import { Appearance } from './appearance.tsx';
import { CardActs, toAnswer } from './toldacts.tsx';
import { ToldWords } from './toldwords.tsx';
import { PathsIn, WordsOf } from './pathlink.tsx';
import { projectOfId } from '../pathlinked.ts';
import { openRow } from './records.tsx';
import { useKept } from './returned.tsx';
import { ToldParts } from './reviewed.tsx';
import { Running } from './running.tsx';
import { showLatestRun } from './pipelinerun.tsx';
import { runTitle } from '../runread.ts';
import { signs } from './signs.tsx';

/**
 * Words, with each web address in them a link the browser opens in a tab
 * of its own: the page fetches nothing from there, and the page opened
 * has no hold on this one.
 */
export function Linked({ words }: { words: string }) {
  return (
    <>
      {piecesOf(words).map((piece, at) =>
        piece.href ? (
          <a key={at} class="inbox-link" href={piece.href} target="_blank" rel="noopener noreferrer" title={piece.href}>
            {piece.text}
          </a>
        ) : (
          <PathsIn key={at} text={piece.text} />
        ),
      )}
    </>
  );
}

/** Shows what a blueprint said a line is about. A record is asked for first: one that is not the reader's to read, or is gone, shows nothing. */
export async function showThing(thing: Thing): Promise<void> {
  if (thing.kind === 'channel') return openTab({ kind: 'channel', id: thing.id });
  // What runs, and one run of it, are shown as a run: the run's page, of what runs its latest.
  if (thing.kind === 'running') return showLatestRun(thing.id);
  if (thing.kind === 'run') return openTab({ kind: 'run', id: thing.id });
  if (thing.kind === 'settings') return openTab({ kind: 'settings' });
  if (thing.kind === 'connect') return showConnect(thing.id);
  const row = await inbox.about(thing.id).catch(() => null);
  if (!row?.project || !row.collection) return;
  // A card is shown on its board, with its drawer; a row of any other table in the drawer, over its table.
  if (row.collection === 'board') return openTab({ kind: 'board', project: row.project }, { item: row.id });
  openTab({ kind: 'table', project: row.project, name: row.collection });
  openRow(row.project, row.collection, row);
}

/** What the page has of its line: the line as last read, or that it is gone, or why it could not be read. */
interface Read {
  line: Line | null;
  gone: boolean;
  failed: string | null;
}

/** The record a told line is about as it was read: whose it is and what it is called; nothing where it could not be read; `unread` until it is. */
type RowRead = AboutRow | null | 'unread';

/** Reads the record a told line is about, once for what it is called, and again as the line is told again. */
function useAboutRow(line: Line | null, thing: Thing | null): RowRead {
  const [row, setRow] = useKept<RowRead>(`about:${line?.place ?? ''}`, 'unread');
  useEffect(() => {
    if (thing?.kind !== 'record') return;
    let live = true;
    void inbox
      .about(thing.id)
      .then((found) => live && setRow(found))
      .catch(() => live && setRow(null));
    return () => void (live = false);
  }, [thing?.kind, thing?.id, line?.raised]);
  return row;
}

/** What a told line is about, as something pressed that opens it; nothing where it is about nothing. */
function About({ thing, row }: { thing: Thing | null; row: RowRead }) {
  if (!thing) return null;
  const head = <h2 class="inbox-page-label">What it is about</h2>;
  if (thing.kind === 'running' || thing.kind === 'run') {
    // Said for what it is, and pressed for the page of the run: of what runs, its latest.
    return (
      <section class="inbox-page-about">
        {head}
        <button type="button" class="ghost inbox-page-opens" title={thing.kind === 'run' ? 'Open this run' : 'Open its latest run'} onClick={() => void showThing(thing)}>
          {thing.kind === 'run' ? <span class="inbox-page-opens-says">{runTitle(thing.id)}</span> : <Running id={thing.id} plain />}
          <span class="faint">{thing.kind === 'run' ? 'a run, as a page of its own' : 'its latest run'}</span>
        </button>
      </section>
    );
  }
  if (thing.kind === 'connect') {
    return (
      <section class="inbox-page-about">
        {head}
        <button type="button" class="ghost inbox-page-opens" onClick={() => void showThing(thing)}>
          A file being made a table
        </button>
      </section>
    );
  }
  if (thing.kind === 'settings') {
    return (
      <section class="inbox-page-about">
        {head}
        <button type="button" class="ghost inbox-page-opens" onClick={() => void showThing(thing)}>
          System
        </button>
      </section>
    );
  }
  if (thing.kind === 'channel') {
    const channel = channels.value.find((one) => one.id === thing.id);
    return (
      <section class="inbox-page-about">
        {head}
        <button type="button" class="ghost inbox-page-opens" onClick={() => void showThing(thing)}>
          {channel ? hashed(channel) : thing.id}
        </button>
      </section>
    );
  }
  if (row === 'unread') {
    return (
      <section class="inbox-page-about">
        {head}
        <span class="faint">{thing.id}</span>
      </section>
    );
  }
  const name = projects.value.find((project) => project.id === row?.project)?.name ?? null;
  const said = recordSaid(thing.id, row, name);
  return (
    <section class="inbox-page-about">
      {head}
      {said.opens ? (
        <button type="button" class="ghost inbox-page-opens" title={`Open ${said.where}`} onClick={() => void showThing(thing)}>
          <span class="inbox-page-opens-says">{said.says}</span>
          <span class="faint">{said.where}</span>
        </button>
      ) : (
        <span class="inbox-page-gone">
          <code>{said.says}</code> <span class="faint">{said.where}</span>
        </span>
      )}
    </section>
  );
}

export function InboxPage({ id }: { id: string }) {
  const [read, setRead] = useKept<Read>('line', { line: null, gone: false, failed: null });
  // Of the readings on their way, only the one asked for last is taken.
  const asked = useRef(0);
  const readIt = async () => {
    const mine = ++asked.current;
    try {
      const line = await inbox.one(id);
      if (mine !== asked.current) return;
      opened.value = { ...opened.peek(), [id]: line };
      setRead({ line, gone: false, failed: null });
    } catch (error) {
      if (mine !== asked.current) return;
      if (error instanceof ApiError && error.status === 404) setRead({ line: null, gone: true, failed: null });
      else setRead((was) => ({ ...was, failed: error instanceof Error ? error.message : String(error) }));
    }
  };
  // Read as the page is made, and so again behind what it last had as it comes back.
  useEffect(() => void readIt(), [id]);
  useEvents('inbox.*', (event) => {
    if (isOf(id, event as unknown as Changed)) void readIt();
  }, [id]);

  const line = read.line;
  const thing = line
    ? thingOf(
        line,
        channels.value.map((channel) => channel.id),
      )
    : null;
  const row = useAboutRow(line, thing);
  // A card it is about heads the page: what its tab is called by too.
  const card = thing?.kind === 'record' && row !== 'unread' && row?.collection === 'board' ? row : null;
  const title = card ? cardTitle(card.data, card.id) : null;
  useEffect(() => {
    if (card && title !== null && cardTitles.peek()[card.id] !== title) cardTitles.value = { ...cardTitles.peek(), [card.id]: title };
  }, [card?.id, title]);
  if (read.gone) {
    return (
      <div class="inbox-page">
        <div class="view-head">
          <h1>Inbox message</h1>
        </div>
        <p class="inbox-page-none" role="status">
          This is no longer in your inbox: a line goes with what it opened when that is taken away, and a line is only ever its owner's to read.
        </p>
      </div>
    );
  }
  if (!line) {
    return <div class="empty">{read.failed ? `It could not be read: ${read.failed}` : 'Reading it'}</div>;
  }
  const now = Date.now();
  const told = toldWhen(line, now);
  const offered = offeredOf(line);
  const kind = actorKind(line.from);
  // A project's conductor is said by the name its message says (`Shop conductor`): its actor names only its project.
  const from = line.kind === 'following' || line.kind === 'invited' || kind === 'conductor' ? fromOf(line) : line.from.slice(line.from.indexOf(':') + 1);
  const state = stateOf(line);
  // Whose words the bot tells, where the line kept that they are an agent's: never whoever has the card now.
  const agent = agentOf(line);
  const says = line.says ?? wordsOf(line);
  const words = card ? wordsShown(says, card.id) : says;
  const project = card?.project ?? null;
  const name = projects.value.find((one) => one.id === project)?.name ?? project;
  const opensCard = () => thing && void showThing(thing);
  const act = async (work: () => Promise<unknown>) => {
    await attempt(work);
    await readIt();
  };
  return (
    // Read at the width and the size whoever reads chose for what is read, as a document is.
    <div class={classes('inbox-page', READING)}>
      <div class="view-head inbox-page-headed">
        {card ? (
          // Headed by the card it is about, which opens it, and its state: neither said twice.
          <h1 class="inbox-page-title inbox-card-head">
            <button type="button" class="ghost inbox-card-link" title={`Open card ${card.id} on the ${name} board`} onClick={opensCard}>
              <span class="inbox-card-id">{card.id}</span>
              <span class="inbox-card-title">{title}</span>
            </button>
          </h1>
        ) : (
          // Headed by its first sentence whole, on as many lines as it takes: its tab is called by its first words.
          <h1 class="inbox-page-title">{sentenceOf(line)}</h1>
        )}
        {state && (
          <span class={classes('badge', 'inbox-state', state.tone)} data-state={state.word}>
            {state.called}
          </span>
        )}
        <span class="grow" />
        <Appearance />
      </div>
      <article class={classes('inbox-page-message', line.read === null && 'unread')}>
        <header class="inbox-page-head">
          <span class="inbox-page-said">
            <span class="inbox-page-from">
              <strong>{from}</strong>
              {kind === 'bot' && <span class="faint"> · the factory's bot</span>}
              {kind === 'conductor' && <span class="faint"> · the project's conductor</span>}
            </span>
            {agent && (
              <span class="inbox-page-agent faint">
                , telling what <strong class="agent">{agent}</strong> said
              </span>
            )}
          </span>
          <time class="inbox-page-when" dateTime={new Date(line.raised).toISOString()} title={when(line.raised)}>
            {told.at} · {told.ago}
          </time>
        </header>
        {told.times && <p class="inbox-page-times faint">{told.times}</p>}
        <div class="inbox-page-words">
          {/* A file it names is of the project of what it is about, where that says one. */}
          <WordsOf.Provider value={project ?? channels.value.find((one) => one.id === line.place)?.project ?? projectOfId(line.place, projects.value.map((one) => one.id))}>
            <ToldWords text={words} onAnswer={card && covers(me.value?.principal.scopes ?? [], 'board:write') ? toAnswer : undefined} />
          </WordsOf.Provider>
        </div>
        {line.kind === 'invited' ? <InvitationActs id={line.about} /> : line.kind === 'following' ? <FollowedChanges line={line} /> : card ? <CardActs card={card.id} project={card.project} onOpen={opensCard} /> : <About thing={thing} row={row} />}
        <ToldParts line={line.id} kept={Array.isArray(line.parts) && line.parts.length > 0} />
        <footer class="inbox-page-acts">
          {line.away !== null && <span class="faint inbox-page-away">Put away. It is back in your inbox if it is told again.</span>}
          {offered.unread && (
            <button type="button" onClick={() => void act(() => inbox.unread(line.id))}>
              {signs.envelope(13)} Mark unread
            </button>
          )}
          {offered.read && (
            <button type="button" onClick={() => void act(() => inbox.read(line.id))}>
              Mark read
            </button>
          )}
          {offered.away && (
            <button type="button" onClick={() => void act(() => inbox.away(line.id))}>
              {signs.cross()} Put away
            </button>
          )}
        </footer>
      </article>
    </div>
  );
}
