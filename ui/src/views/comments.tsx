// Comments on a record: what was said on it, apart from what happened to it.
//
// A record's history keeps both, in the order it all happened. A comment
// is a line of it that is something said; this draws those by themselves,
// with a line to add one, wherever the thing commented on is looked at:
// in the drawer for a mockup, and in a record's.
// A list of records shows which of them have any, with a mark that says
// how many and opens the record with its comments showing.
//
// Nothing here is asked for on a timer. A record's comments are read with
// its history and again when a line is written to it; how many each
// record of a table has is read once for the table and again when a line
// of something said is written for one of them.

import type { ComponentChildren } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import type { HistoryLine } from '../api.ts';
import { keyOf, saidOn } from '../anchored.ts';
import type { Anchor } from '../anchors.ts';
import { commentedOn, Latest, markCalled, WRITTEN } from '../commented.ts';
import { coalesce } from '../events.ts';
import { comments, happened } from '../journey.ts';
import type { Comment } from '../journey.ts';
import { draftOf, keepDraft } from '../store.ts';
import { asComments, isSending, readOfComments } from '../commentsending.ts';
import { commentsOnWay } from '../onway.ts';
import { wordsBack } from '../sending.ts';
import { Refused, useSender } from './sendingbox.tsx';
import type { Sender } from './sendingbox.tsx';
import type { Carried } from '../commentsending.ts';
import { OfRecord } from './pathlink.tsx';
import { Prose, useEvents } from '../ui.tsx';
import { isDocumentId, isTopicId } from '../topicpage.ts';
import { ChangedMark, changedOf, ChangedWords, ChangeMenu } from './changing.tsx';
import { TagBox } from './tagbox.tsx';
import { classes, when } from '../util.ts';
import { Lines, useJourney } from './journey.tsx';
import { useKept } from './returned.tsx';
import { CommentReactions } from './reactions.tsx';
import { reactionsOf } from '../reactions.ts';

/** A speech bubble: what stands for comments wherever they are counted or opened. */
export function CommentIcon() {
  return (
    <svg width="15" height="15" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" aria-hidden="true">
      <path d="M2.5 3.5h11v7.5h-6l-3 2.5v-2.5h-2z" />
    </svg>
  );
}

/**
 * How many things were said on each record of a table, by the record's
 * id; nothing for one nothing was said on, and nothing at all until it is
 * read, or where it may not be. One request for the table, and another
 * when a line of something said is written for one of its records.
 */
export function useCommented(project: string, name: string): Record<string, number> {
  const [counts, setCounts] = useKept<Record<string, number>>(`commented:${project}/${name}`, {});
  // Another table's counts are not this one's; the counts its tab last had are, until they are read again.
  const was = useRef(`${project}/${name}`);
  const reload = useMemo(() => {
    const latest = new Latest();
    const read = () => call<{ commented: Record<string, number> }>('GET', `/collections/${encodeURIComponent(project)}/${encodeURIComponent(name)}/commented`);
    // Where it cannot be read the marks say nothing of how many, and are still there to open.
    return coalesce(() => void latest.read(read).then((got) => got && setCounts(got.read.commented), () => {}), 100);
  }, [project, name]);
  useEffect(() => {
    if (was.current !== `${project}/${name}`) setCounts({});
    was.current = `${project}/${name}`;
    reload();
  }, [reload]);
  useEvents([WRITTEN, 'comment.deleted', 'comment.reacted'], (event) => commentedOn(event, project, name) && reload(), [project, name]);
  return counts;
}

/**
 * The mark at the end of a record's line in a list. Where something was
 * said it shows how many; where nothing was it is drawn only while its
 * line is pointed at or it is reached by keyboard, in room that is kept
 * for it, so that nothing in the line moves.
 */
export function CommentMark({ count, title, onOpen }: { count: number; title: string; onOpen: () => void }) {
  return (
    <button class={classes('ghost comment-mark', count > 0 && 'has')} aria-label={markCalled(count, title)} title={count > 0 ? 'Open it with what was said on it' : 'Open it to comment on it'} onClick={onOpen}>
      <CommentIcon />
      {count > 0 && <span class="comment-count">{count}</span>}
    </button>
  );
}

/**
 * What is being written on a record and is not sent yet. It is kept in the store: the page it is written on is put
 * away when another tab is shown. On a few words of a document (`on`), it is kept for those words and sent with them.
 */
/** Where what is being written of a comment is kept, by its record and the words it is on. */
export const saidAs = (record: string, on?: Anchor): string => (on ? `say:${record}@${keyOf(on)}` : `say:${record}`);

function useSaying(record: string, asked = 0, on?: Anchor, parent?: number): { saying: string; write: (text: string) => void; say: () => Promise<void>; sender: Sender<number, Carried> } {
  const unsaid = saidAs(record, on);
  const [saying, setSaying] = useState(draftOf(unsaid)?.text ?? '');
  // Another record shown where this one was has its own; and asked for, what was being written may have been begun
  // elsewhere (a block's Comment), and is read again.
  useEffect(() => setSaying(draftOf(unsaid)?.text ?? ''), [unsaid, asked]);
  const write = (text: string) => {
    setSaying(text);
    keepDraft(unsaid, text.trim() ? { text, base: '' } : null);
  };
  // Drawn where it lands at once, faint, and the box emptied; refused, its words back in it (`onway.ts`).
  const sender = useSender(commentsOnWay);
  const say = async () => {
    const words = saying.trim();
    if (!words || sender.busy) return;
    write('');
    const back = (body: string) => {
      const text = wordsBack(body, draftOf(unsaid)?.text ?? '');
      keepDraft(unsaid, { text, base: '' });
      setSaying(text);
    };
    await sender.send({ place: record, parent: parent ?? null, body: words, ...(on ? { with: { on } } : {}) }, () => api.say(record, words, false, on, parent).then(() => null), back);
  };
  return { saying, write, say, sender };
}

/**
 * The line a comment is added by. Enter sends it and Shift with Enter
 * begins another line; it is as tall as what is written in it. `asked`
 * counts the times the comments were asked for by name, and puts the
 * cursor here each time. Who can be named is offered as an `@` is typed,
 * as the composer offers them (`TagBox`): named, they are told in their
 * inbox; in a topic's (a comment on its words), every agent, and `[[`
 * offers its pages.
 */
export function AddComment({ record, asked, on, parent }: { record: string; asked?: number; on?: Anchor; parent?: number }) {
  const { saying, write, say, sender } = useSaying(record, asked, on, parent);
  const box = useRef<HTMLTextAreaElement>(null);
  // A library's document is a page as a topic is: an agent named on its words is asked there (card 1244).
  const topic = isTopicId(record) || isDocumentId(record);
  useEffect(() => {
    const area = box.current;
    if (!area) return;
    area.style.height = 'auto';
    area.style.height = `${area.scrollHeight + 2}px`;
  }, [saying]);
  useEffect(() => {
    if (!asked) return;
    box.current?.focus();
    // At the end of what is there, once it is drawn: after what a block's Comment began.
    requestAnimationFrame(() => {
      const area = box.current;
      if (area) area.setSelectionRange(area.value.length, area.value.length);
    });
  }, [asked]);
  return (
    <div class="comment-add">
      <TagBox
        boxRef={box}
        rows={1}
        value={saying}
        label="Add a comment"
        placeholder="Add a comment… Name somebody with @"
        among={topic ? 'topic' : 'record'}
        page={topic ? record : null}
        onInput={write}
        onKeyDown={(event) => {
          if (event.key !== 'Enter' || event.shiftKey || event.isComposing) return;
          event.preventDefault();
          void say();
        }}
      />
      <button type="button" disabled={!saying.trim() || sender.busy} aria-busy={sender.busy || undefined} onClick={() => void say()}>
        {sender.busy ? 'Commenting…' : 'Comment'}
      </button>
      <Refused failed={sender.failed} class="comment-add-refused" />
    </div>
  );
}

/**
 * Comments as they are read: who, when, whether it was marked public, and the words. One on a few words of a
 * document says what they were where it is shown away from them (`onWords`: whether they are still in the text).
 */
/** `coming`: those on their way, drawn after the rest, faint (`comingOf`). */
export function CommentList({ list, onWords, record, coming = [] }: { list: Comment[]; onWords?: (anchor: Anchor) => boolean; record?: string; coming?: Comment[] }) {
  return (
    <ol class="comment-list">
      {list.map((one) => (
        <CommentLine key={one.line.seq} comment={one} onWords={onWords} record={record} />
      ))}
      {coming.map((one) => (
        <CommentLine key={one.line.seq} comment={one} onWords={onWords} />
      ))}
    </ol>
  );
}

/**
 * Those said on `record` that are on their way, as comments drawn after the comments read (`said`, all of the
 * record's): of them, those `of` takes (on a few words, say), until the record's history read again holds them.
 */
export function comingOf(record: string, said: Comment[], of: (one: Comment) => boolean = () => true): Comment[] {
  return asComments(commentsOnWay.still(record, readOfComments(said))).filter(of);
}

/** One comment of a list: what it is on, who said it and when, and its words, which `words` may draw otherwise (folded). */
export function CommentLine({ comment, onWords, record, words }: { comment: Comment; onWords?: (anchor: Anchor) => boolean; record?: string; words?: (drawn: ComponentChildren) => ComponentChildren }) {
  const { line, said } = comment;
  const of = changedOf(comment);
  // One on its way: faint, Sending… where its time will be, and nothing to press.
  const sending = isSending(comment);
  // Drawn as a channel's message is: links (to pages too), code, emphasis, and names as mentions.
  const drawn = <Prose text={said.words} {...(record ? { attached: record } : {})} />;
  return (
    <li class={classes('comment', sending && 'sending')} data-seq={sending ? undefined : line.seq} data-sending={sending ? -line.seq : undefined} aria-busy={sending || undefined}>
      {said.on && onWords && <span class={classes('comment-on', !onWords(said.on) && 'gone')}>{saidOn(said.on, onWords(said.on))}</span>}
      <span class="comment-by faint">
        <strong class="comment-who">{said.who}</strong>
        {said.asks ? ' asked' : ''} · {sending ? <span class="comment-sending">Sending…</span> : <time dateTime={new Date(line.ts).toISOString()}>{when(line.ts)}</time>}
        {said.public && (
          <span class="journey-public" title="Marked public by whoever said it: it may be told outside the factory. What is not marked stays here.">
            public
          </span>
        )}
        <ChangedMark of={of} />
        {record && <ChangeMenu record={record} of={of} who={said.who} />}
      </span>
      <ChangedWords record={record} of={of}>
        {words ? words(drawn) : <div class="comment-words">{drawn}</div>}
      </ChangedWords>
      {record && <CommentReactions record={record} seq={line.seq} reactions={reactionsOf(line.data)} adds={!of.deleted} />}
    </li>
  );
}

/**
 * The comments on something that has no page of its own to show them on,
 * in the drawer: all of them, the line to add one, and after them what
 * happened to it, which is the rest of its history.
 */
export function Commented({ record, path, empty }: { record: string; path: string; empty: string }) {
  const lines = useJourney(record);
  const said = comments(lines ?? []);
  const coming = lines ? comingOf(record, said) : [];
  const rest: HistoryLine[] | null = lines && happened(lines);
  return (
    <div class="stack">
      <code class="faint truncate">{path}</code>
      <section class="comments in-drawer" aria-label="Comments">
        <h3>Comments</h3>
        {lines === null && <p class="faint">Reading</p>}
        {lines !== null && said.length === 0 && coming.length === 0 && <p class="faint">Nobody has commented on it yet.</p>}
        {(said.length > 0 || coming.length > 0) && (
          <OfRecord record={record}>
            <CommentList list={said} record={record} coming={coming} />
          </OfRecord>
        )}
        <AddComment record={record} />
      </section>
      <Lines lines={rest} empty={empty} />
    </div>
  );
}
