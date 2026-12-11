// A record's history: what happened to it, oldest first.
//
// The daemon keeps it, a line an event, as each happens, and never changes
// a line or takes one away. This reads it and shows it, and reads it again
// when it is told another line was written. It is shown wherever a card
// is: in its drawer on the board, in the tools panel, and on the fleet.
//
// What was said on a record (what anyone said, and on a card something an
// agent asked) is in the same history, and is drawn as what was said and
// by whom. A record's form shows it apart from what happened, in two of
// the one row of tabs at its top (`RecordTabs`, which a card's `CardTabs`
// is too); elsewhere the two are drawn together, in the order it all did.

import type { ComponentChildren } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { aboutOf } from '../anchors.ts';
import type { HistoryLine } from '../api.ts';
import type { Speaker, Spoken } from '../journey.ts';
import { coalesce } from '../events.ts';
import { comments, drawn, happened, paragraphsOf, saidNow, speakerOf, viaOf } from '../journey.ts';
import { oneOf } from '../sits.ts';
import { folded, moreCalled, parentOf, threadsOf } from '../threads.ts';
import type { Thread } from '../threads.ts';
import { aboutCards, tabOf } from '../cardtabs.ts';
import { showCardTab } from '../cardasked.ts';
import { agents, collections, speaker } from '../store.ts';
import { knownBy, said as cellSaid } from '../table.ts';
import type { Row } from '../table.ts';
import { useEvents } from '../ui.tsx';
import { actorKind, classes, initials, when } from '../util.ts';
import { earlierOf } from '../earlier.ts';
import { WithCode } from './codeblock.tsx';
import { openEarlier } from './earlier.tsx';
import { folded as sittingsFolded, sittingSaid } from '../sittings.ts';
import type { Folded } from '../sittings.ts';
import { SittingSaves } from './sitting.tsx';
import { ChangedMark, changedOf, ChangedWords, ChangeMenu } from './changing.tsx';
import { PathsIn } from './pathlink.tsx';
import { openRow } from './records.tsx';
import { readAbout } from './seen.tsx';
import { ReplyBox } from './replybox.tsx';
import type { Replying } from './replybox.tsx';
import { TurnsUnder } from './turnsunder.tsx';
import { CommentReactions } from './reactions.tsx';
import { reactionsOf } from '../reactions.ts';
import { asComments, isSending, readOfComments, withComing } from '../commentsending.ts';
import { commentsOnWay } from '../onway.ts';

/**
 * A record's history, oldest first, with one person's saves of it in one sitting folded into the newest of them (card
 * 853): what each line it draws stands for, by its place, and the places of the saves folded away.
 */
function sittingsOf(lines: HistoryLine[]): { at: Map<number, Folded<HistoryLine>>; folded: Set<number> } {
  const at = new Map<number, Folded<HistoryLine>>();
  const away = new Set<number>();
  for (const one of sittingsFolded([...lines].reverse(), (line) => line.actor ?? line.who)) {
    at.set(one.line.seq, one);
    for (const save of one.saves.slice(1)) away.add(save.seq);
  }
  return { at, folded: away };
}

/** What a history says where nothing of it has been kept. */
const UNKEPT = "Nothing has been kept of this yet. A board keeps its cards' history once what keeps the board says what that is; apply it again and what has already happened is filled in.";

/** A record's history as it is now: null while it is first being read. */
export function useJourney(record: string): HistoryLine[] | null {
  const [lines, setLines] = useState<HistoryLine[] | null>(null);
  // Of no record, nothing is read: a page that may be of one asks all the same.
  const reload = useMemo(() => coalesce(() => void (record ? api.history(record) : Promise.resolve([])).then(setLines, () => setLines([])), 100), [record]);
  useEffect(() => {
    setLines(null);
    reload();
  }, [reload]);
  // And as what was said on it is edited, redacted or deleted.
  useEvents(['collection.history', 'comment.*'], (event) => event.data?.record === record && reload(), [record]);
  // What it holds of what was said on it on its way is done with (`onway.ts`); what is said next is kept after it.
  useEffect(() => {
    if (record && lines) commentsOnWay.seen(record, readOfComments(comments(lines)));
  }, [record, lines]);
  return lines;
}

export function Journey({ record }: { record: string }) {
  return <Lines lines={useJourney(record)} />;
}

/** What the page knows of who is who, for drawing whoever a line is of: the agents there are, and every table read. */
function useKnown(): { agents: Set<string>; tables: { project: string; name: string }[] } {
  const names = new Set(agents.value.map((one) => one.name));
  const tables = Object.entries(collections.value).flatMap(([project, all]) => all.map((one) => ({ project, name: one.name })));
  return { agents: names, tables };
}

/**
 * Whoever a line is of, with their picture beside their name,
 * the same face as beside what they say in a channel; the two pressed, or
 * reached by the keyboard, open where they are read about (`readAbout`).
 * A record that asked is drawn as the bot that speaks for it, the record
 * named after, pressed to open its row. With `alone`, the picture alone,
 * for a line whose sentence says the name.
 */
function Speaking({ who, alone }: { who: Speaker; alone?: boolean }) {
  const kind = who.actor ? actorKind(who.actor) : 'system';
  // Its letters are drawn by the style sheet (`data-letters`), so that what a line says, read or copied, is its words alone.
  const face = <span class={classes('avatar', 'face', kind)} aria-hidden="true" data-letters={who.actor ? initials(who.name) : '·'} />;
  const named = alone ? null : <strong class="journey-who">{who.name}</strong>;
  const by = who.actor ? (
    <button type="button" class="journey-by" data-actor={who.actor} aria-label={alone ? `Read about ${who.name}` : undefined} title={`Read about ${who.name}`} onClick={() => readAbout(who.actor!, who.name)}>
      {face}
      {named}
    </button>
  ) : (
    <span class="journey-by">
      {face}
      {named}
    </span>
  );
  return (
    <>
      {by}
      {who.record && <ForRecord record={who.record} />}
    </>
  );
}

/** The record a bot spoke for, after the bot: `, for the contest of shop-370`, pressed to open its row. */
function ForRecord({ record }: { record: NonNullable<Speaker['record']> }) {
  const [row, setRow] = useState<Row | null>(null);
  useEffect(() => void api.record(record.id).then(setRow, () => setRow(null)), [record.id]);
  const table = (collections.value[record.project] ?? []).find((one) => one.name === record.table);
  const about = table?.about && row ? cellSaid(row.data[table.about]).trim() : '';
  const words = row && table ? (about ? `the ${oneOf(table.name)} of ${about}` : knownBy(row, table.fields)) : record.id;
  return (
    <>
      {', for '}
      {row ? (
        <button type="button" class="ghost link journey-for" data-record={record.id} title={`Open ${record.id}`} onClick={() => openRow(record.project, record.table, row)}>
          {words}
        </button>
      ) : (
        <span class="journey-for">{words}</span>
      )}
    </>
  );
}

/**
 * Where what a question said on a card for a record that asks is marked: the card's tab of that record's table, where
 * its row and what the question names under it are (`cardtabs.tsx`). Nothing for anything else, or a table that is no
 * tab of a card.
 */
function TabOfRecord({ line, record }: { line: HistoryLine; record: NonNullable<Speaker['record']> }) {
  const card = cellSaid(line.data?.id);
  const tab = aboutCards('board', collections.value[record.project] ?? []).find((one) => one.name === record.table);
  if (!tab || line.data?.collection !== 'board' || !card) return null;
  return (
    <button type="button" class="ghost link journey-tab" data-tab={tab.name} onClick={() => showCardTab(card, tab.name)}>
      See it in {tabOf(tab).label}
    </button>
  );
}

/** One line of a history as it is drawn: something said, by whom, or something that happened. `at` marks the one a line of somebody's inbox opened. */
/** One on its way (`sending`) is drawn faint, saying Sending… where its time will be, with nothing to press. */
function Line({ line, said, bot, at, one, sending }: { line: HistoryLine; said: Spoken | null; bot: string | null; at?: boolean; one?: Folded<HistoryLine>; sending?: boolean }) {
  const sitting = one && one.saves.length > 1 ? one : null;
  const known = useKnown();
  const who = speakerOf(line, said, bot, known.agents, known.tables);
  // A question a program from before asked is no comment, and is not changed as one.
  const of = said && changedOf({ line, said });
  const record = line.topic === 'record.commented' && typeof line.data?.id === 'string' ? line.data.id : undefined;
  return said ? (
    <li key={line.seq} data-seq={sending ? undefined : line.seq} data-sending={sending ? -line.seq : undefined} aria-busy={sending || undefined} class={classes('journey-spoken', said.asks && 'asks', at && 'journey-at', sending && 'sending')}>
      <span class="journey-when faint">
        <Speaking who={who} /> {said.asks ? 'asked' : said.answers ? 'answered' : parentOf(line) !== null ? 'replied' : 'said'} · {sending ? <span class="journey-sending">Sending…</span> : when(line.ts)}
        {said.public && (
          <span class="journey-public" title="Marked public by whoever said it: it may be told outside the factory. What is not marked stays here.">
            public
          </span>
        )}
        <ChangedMark of={of!} />
        {record && <ChangeMenu record={record} of={of!} who={who.name} />}
      </span>
      {said.on && <span class="comment-on">on “{aboutOf(said.on)}”</span>}
      <ChangedWords record={record} of={of!}>
        <div class="journey-words">
          <WithCode text={said.words} words={(words) => <PathsIn text={words} named />} />
        </div>
      </ChangedWords>
      {record && <CommentReactions record={record} seq={line.seq} reactions={reactionsOf(line.data)} adds={!of!.deleted} />}
      {said.asks && who.record && <TabOfRecord line={line} record={who.record} />}
    </li>
  ) : (
    <li key={line.seq} data-seq={line.seq} class={at ? 'journey-at' : undefined}>
      <span class="journey-when faint">{when(line.ts)}</span>
      <span class="journey-said">
        <Speaking who={who} alone />
        <WithCode text={saidNow(sitting ? { ...line, said: sittingSaid(sitting) } : line, bot)} words={(words) => paragraphsOf(words).map((one, at) => <span class="journey-para" key={at}>{one}</span>)} />
        {/* The blueprint that did it is detail, never who did it: that is the factory's bot. */}
        {viaOf(line) && <span class="journey-via faint"> · via {viaOf(line)}</span>}
        {/* A long field that changed: what it said before, a press away, as a wiki page's revisions are. */}
        {sitting && (
          <SittingSaves one={sitting} record={typeof line.data?.id === 'string' ? line.data.id : null}>
            {(save) => (
              <li key={save.seq} class="sitting-save" data-seq={save.seq}>
                <span>{when(save.ts)}</span>
                <span>{saidNow(save, bot)}</span>
              </li>
            )}
          </SittingSaves>
        )}
        {!sitting && typeof line.data?.id === 'string' && earlierOf(line).length > 0 && (
          <button type="button" class="ghost link journey-earlier" data-seq={line.seq} onClick={() => openEarlier(String(line.data?.id), line.seq, `${saidNow(line, bot)} · ${when(line.ts)}`)}>
            Earlier text
          </button>
        )}
      </span>
    </li>
  );
}

/** The history itself, for whatever has already read it; `children` go between its heading and its lines. */
export function Lines({ lines, children, empty }: { lines: HistoryLine[] | null; children?: ComponentChildren; empty?: string }) {
  const bot = speaker.value?.name ?? null;
  return (
    <div class="journey" aria-label="History">
      <h3>History</h3>
      {children}
      {lines === null && <p class="faint">Reading</p>}
      {lines?.length === 0 && <p class="faint">{empty ?? UNKEPT}</p>}
      {lines && lines.length > 0 && (
        <ol>
          {(() => {
            const sittings = sittingsOf(lines);
            return drawn(lines)
              .filter(({ line }) => !sittings.folded.has(line.seq))
              .map(({ line, said }) => <Line key={line.seq} line={line} said={said} bot={bot} one={sittings.at.get(line.seq)} />);
          })()}
        </ol>
      )}
    </div>
  );
}

/**
 * What was said on a record, as a tab's panel: the box something is said
 * in (`box`) and every line of its history that is something said
 * (`comments` in `journey.ts`), by its threads (`threads.ts`): each comment
 * that answers nothing with its replies under it, the earlier of more than
 * three folded, and where `reply` says where, Reply under each, which opens
 * a box of its own (`replybox.tsx`). `at` is the comment a line of somebody's
 * inbox opened, by its place in the history: marked, its thread unfolded,
 * and brought into view once it is drawn, once only for each asking (a
 * comment asked for while the history is still being read again, one said a
 * moment ago, is brought into view when it comes).
 */
/** `asking`: where agents are asked in what is said on it (a card's comments), the conversation and what says words there again. */
/** `record` is what it is said on: what is on its way there is drawn where it lands, faint, until it is read back (`onway.ts`). */
export function SaidPanel({ record, lines, box, at, reply, asking }: { record?: string; lines: HistoryLine[] | null; box?: ComponentChildren; at?: number | null; reply?: Replying | null; asking?: { thread: string; again: (words: string) => Promise<unknown> } }) {
  const bot = speaker.value?.name ?? null;
  const said = lines && comments(lines);
  const coming = record && said ? asComments(commentsOnWay.still(record, readOfComments(said))) : [];
  const threads = said ? withComing(threadsOf(said), coming) : null;
  const list = useRef<HTMLDivElement>(null);
  const there = at != null && (said ?? []).some(({ line }) => line.seq === at);
  useEffect(() => {
    if (there) list.current?.querySelector(`[data-seq="${at}"]`)?.scrollIntoView({ block: 'center' });
  }, [at, there]);
  return (
    <div class="talked-panel" role="tabpanel" aria-label="Comments">
      {box}
      {lines === null && <p class="faint">Reading</p>}
      {said?.length === 0 && coming.length === 0 && <p class="faint">Nothing has been said on it yet.</p>}
      {threads && threads.length > 0 && (
        <div class="comment-threads" ref={list}>
          {threads.map((thread) => (
            <ThreadOf key={thread.top.line.seq} thread={thread} bot={bot} at={at ?? null} reply={reply ?? null} />
          ))}
        </div>
      )}
      {asking && said && <TurnsUnder thread={asking.thread} last={said.findLast(({ line }) => line.actor?.startsWith('user:'))?.said.words ?? null} again={asking.again} />}
    </div>
  );
}

/** One comment and the replies under it, with Reply under them where replies may be written. */
function ThreadOf({ thread, bot, at, reply }: { thread: Thread; bot: string | null; at: number | null; reply: Replying | null }) {
  const [open, setOpen] = useState(false);
  const [writing, setWriting] = useState(false);
  const { hidden, shown } = folded(thread.replies, open, at);
  const top = thread.top;
  return (
    <div class={classes('comment-thread', isSending(top) && 'sending')} data-thread={isSending(top) ? undefined : top.line.seq}>
      <ol>
        <Line line={top.line} said={top.said} bot={bot} at={top.line.seq === at} sending={isSending(top)} />
      </ol>
      {thread.replies.length > 0 && (
        <div class="comment-replies" aria-label={`Replies to ${top.said.who}`} role="group">
          {hidden > 0 && (
            <button type="button" class="ghost link replies-more" aria-expanded="false" onClick={() => setOpen(true)}>
              {moreCalled(hidden)}
            </button>
          )}
          <ol>
            {shown.map((one) => (
              <Line key={one.line.seq} line={one.line} said={one.said} bot={bot} at={one.line.seq === at} sending={isSending(one)} />
            ))}
          </ol>
        </div>
      )}
      {/* One on its way is answered once it is kept. */}
      {reply &&
        !isSending(top) &&
        (writing ? (
          <ReplyBox reply={reply} parent={top.line.seq} who={top.said.who} onDone={() => setWriting(false)} />
        ) : (
          <button type="button" class="ghost link reply-open" aria-label={`Reply to ${top.said.who}`} onClick={() => setWriting(true)}>
            Reply
          </button>
        ))}
    </div>
  );
}

/** What happened to a record, as a tab's panel (`happened` in `journey.ts`), with no box. */
/** `at` is a line asked for by its place in the history (from a stage of a card's path): marked, and brought into view once it is drawn. */
export function HappenedPanel({ lines, empty, at = null }: { lines: HistoryLine[] | null; empty?: string; at?: number | null }) {
  const bot = speaker.value?.name ?? null;
  const rest = lines && happened(lines);
  const sittings = rest ? sittingsOf(rest) : null;
  // A line folded into a sitting is marked by the line it is folded into.
  const marked = at === null || !sittings ? null : sittings.folded.has(at) ? ([...sittings.at.values()].find((one) => one.saves.some((save) => save.seq === at))?.line.seq ?? null) : at;
  const list = useRef<HTMLOListElement>(null);
  const there = marked !== null && (rest ?? []).some((line) => line.seq === marked);
  useEffect(() => {
    if (there) list.current?.querySelector(`[data-seq="${marked}"]`)?.scrollIntoView({ block: 'center' });
  }, [marked, there]);
  return (
    <div class="talked-panel" role="tabpanel" aria-label="History">
      {lines === null && <p class="faint">Reading</p>}
      {rest?.length === 0 && <p class="faint">{empty ?? UNKEPT}</p>}
      {rest && sittings && rest.length > 0 && (
        <ol ref={list}>
          {rest
            .filter((line) => !sittings.folded.has(line.seq))
            .map((line) => (
              <Line key={line.seq} line={line} said={null} bot={bot} one={sittings.at.get(line.seq)} at={line.seq === marked} />
            ))}
        </ol>
      )}
    </div>
  );
}
