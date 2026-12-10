// A topic's replies, drawn as a tree: each under the one it
// answers (`replies.ts`), with Reply beside it, which opens a box under it,
// and, for whoever may change the topic, what marks it as what answered the
// topic. A long chain starts folded past its third reply, saying how many
// are under the fold; the chain that holds the answer never does. What is
// typed in a box is kept by the topic's tab while another is shown, and
// who may be named there is offered as an `@` is typed (`TagBox`). A
// picture pasted, dropped or chosen there is attached to the topic and
// written in (`picturein.tsx`), and drawn in the reply (`pictured.tsx`).
// A chain begun on a few words of an article (`topicwords.tsx`) quotes
// them, pressed to be brought to them, or says they are no longer there;
// whoever may reply resolves it, or opens it again. A reply posted is
// drawn faint where it will land at once, saying Sending… in place of its
// time, until the topic read again holds it (`replysending.ts`); one the
// daemon refuses is taken back out, its words back in the box.

import type { Ref } from 'preact';
import { signal } from '@preact/signals';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { chainOf, counted, startsFolded, tree } from '../replies.ts';
import { scrollsItself } from '../returned.ts';
import type { Node, Reply } from '../replies.ts';
import { api } from '../api.ts';
import type { Anchor } from '../anchors.ts';
import { attempt, me } from '../store.ts';
import { sendingUnder, sentAndRead, stillSending } from '../replysending.ts';
import type { Sending } from '../replysending.ts';
import { topicsApi } from '../topicsread.ts';
import { Prose } from '../ui.tsx';
import { classes, when } from '../util.ts';
import { usePicturesIn } from './picturein.tsx';
import { useKept, useKeptRef } from './returned.tsx';
import { ChangedMark, ChangedWords, ChangeMenu } from './changing.tsx';
import { TagBox } from './tagbox.tsx';
import { folds, shownOf, startsFolded as threadStartsFolded, threadKey } from '../threadfold.ts';
import { isFolded, sawOpen, turnFold } from '../threadfoldkept.ts';
import { ChainFold, Clamped, myHandle, wordsFold } from './threadfolded.tsx';
import { TurnsUnder } from './turnsunder.tsx';
import { CommentReactions } from './reactions.tsx';

/** The replies on their way, of every topic: each drawn where it will land until its topic read again holds it. */
const sending = signal<Sending[]>([]);
let sendingKey = 0;
/** The largest number of each topic's replies as they were last drawn: a reply posted now is said after it. */
const readUpTo = new Map<string, number>();

/** A box a reply is written in, under what it answers (`parent`), or for a new chain of the topic's own. */
/** `asked` counts the times it was asked for by name (Comment on the page's tools): each time, it takes the keyboard. */
export function ReplyBox(props: { topic: string; parent: number | null; onDone: () => void; onCancel?: () => void; label: string; asked?: number }) {
  const box = useRef<HTMLTextAreaElement>(null);
  useEffect(() => {
    if (props.asked) box.current?.focus();
  }, [props.asked]);
  const [draft, setDraft] = useKept<string>(`reply:${props.parent ?? 'topic'}`, '');
  const [busy, setBusy] = useState(false);
  // What the daemon said where it refused the last one, under the box, its words back in it.
  const [failed, setFailed] = useState<string | null>(null);
  // A reply to the page as a whole begun elsewhere (a block's Comment): taken up here, after what was being written.
  const begun = props.parent === null ? replyBegun.value : null;
  useEffect(() => {
    if (!begun || begun.topic !== props.topic) return;
    replyBegun.value = null;
    const next = begun.begun(draft);
    setDraft(next);
    requestAnimationFrame(() => {
      box.current?.focus();
      box.current?.setSelectionRange(next.length, next.length);
    });
  }, [begun]);
  // A picture pasted, dropped or chosen is attached to the topic and written in where the caret is.
  const pictures = usePicturesIn(props.topic, draft, setDraft);
  const send = async (event: Event) => {
    event.preventDefault();
    if (draft.trim() === '' || busy || pictures.arriving) return;
    const body = draft;
    const mine: Sending = {
      key: ++sendingKey,
      topic: props.topic,
      parent: props.parent,
      body,
      by: me.value?.actor ?? '',
      who: me.value?.account?.name || 'You',
      after: readUpTo.get(props.topic) ?? 0,
      seq: null,
    };
    // Drawn where it will land and the box emptied at once: what was written never leaves the page while it is sent.
    sending.value = [...sending.value, mine];
    setDraft('');
    setFailed(null);
    setBusy(true);
    try {
      const sent = await topicsApi.reply(props.topic, body, props.parent);
      // Known by its number from now: the reply read back takes its place, and it is drawn once.
      sending.value = sending.value.map((one) => (one.key === mine.key ? { ...one, seq: sent.seq } : one));
      setBusy(false);
      props.onDone();
    } catch (error) {
      sending.value = sending.value.filter((one) => one.key !== mine.key);
      // Its words back in the box, before anything written there since.
      setDraft((now) => (now.trim() === '' ? body : `${body}\n\n${now}`));
      setFailed(error instanceof Error ? error.message : String(error));
      setBusy(false);
    }
  };
  return (
    // A reply under another is drawn where it lands, which is where its box was: the box is away while it is sent, and back
    // with its words should it be refused.
    <form class={classes('topic-reply-box', busy && props.parent !== null && 'sent-away')} ref={pictures.held as Ref<HTMLFormElement>} onSubmit={send} onPaste={pictures.onPaste} onDragOver={pictures.onDragOver} onDrop={pictures.onDrop}>
      {/* Who may be named is offered as an `@` is typed, as on a card's comments; an agent named there answers under it. */}
      <TagBox
        boxRef={box}
        among="topic"
        page={props.topic}
        label={props.label}
        placeholder={props.parent === null ? 'Say something on this page' : 'Write a reply'}
        value={draft}
        rows={3}
        onInput={setDraft}
        onKeyDown={(event) => {
          if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) void send(event);
          if (event.key === 'Escape' && props.onCancel) {
            event.stopPropagation();
            props.onCancel();
          }
        }}
      />
      <div class="topic-reply-box-acts">
        {pictures.chooseButton}
        {pictures.arriving && <span class="faint topic-reply-arriving">Attaching…</span>}
        <span class="grow" />
        {props.onCancel && (
          <button type="button" class="ghost" onClick={props.onCancel}>
            Cancel
          </button>
        )}
        <button class="primary" type="submit" disabled={draft.trim() === '' || busy || pictures.arriving} aria-busy={busy || undefined}>
          {busy ? (props.parent === null ? 'Posting…' : 'Replying…') : props.parent === null ? 'Post' : 'Reply'}
        </button>
      </div>
      {failed && (
        <p class="error-text topic-reply-failed" role="alert">
          {failed}
        </p>
      )}
    </form>
  );
}

interface Props {
  topic: string;
  replies: Reply[];
  /** The reply that answered the topic, by the number it was said at. */
  answer: number | null;
  /** Whether whoever reads it may reply, and may mark what answered it. */
  mayReply: boolean;
  mayMark: boolean;
  /** Read again, once something was said or marked. */
  onChanged: () => void;
  /** The reply the page was opened at (an inbox line of somebody named in it): marked, its chain unfolded, brought into view once. */
  asked?: number | null;
  /** Of chains begun on a few words of an article: what they say of them. */
  words?: OnWordsSaid;
}

/** What a topic's Comments says of chains begun on a few words of its article. */
export interface OnWordsSaid {
  /** Whether the words are in the article as it is. */
  found(anchor: Anchor): boolean;
  /** The chains that stand resolved, by the number their first reply was said at. */
  resolved: Set<number>;
  /** Brings the page to them. */
  to(anchor: Anchor): void;
  /** The words, as they are quoted. */
  about(anchor: Anchor): string;
}

/** A reply on its way: who says it, Sending… where its time will be, and its words, faint, with nothing to press. */
function SendingOne({ one }: { one: Sending }) {
  return (
    <li class="topic-reply sending" data-sending={one.key} aria-busy="true">
      <article class="topic-reply-body">
        <header class="topic-reply-head">
          <strong class="topic-reply-who">{one.who}</strong>
          <span class="faint topic-reply-sending">Sending…</span>
        </header>
        <div class="topic-reply-words">
          <Prose text={one.body} attached={one.topic} />
        </div>
      </article>
    </li>
  );
}

/** One reply, what it answers being drawn around it, and what answers it under it. */
function One(props: Props & { node: Node; folded: Set<number>; turn: (seq: number) => void; open: number | null; setOpen: (seq: number | null) => void; coming: Sending[]; listed: Set<number> }) {
  const { node } = props;
  const reply = node.reply;
  const isAnswer = props.answer === reply.seq;
  const answering = sendingUnder(props.coming, reply.seq, props.listed);
  const folded = props.folded.has(reply.seq);
  const asked = props.asked === reply.seq;
  const of = { seq: reply.seq, actor: reply.by, words: reply.body, through: false, changes: reply.changes ?? [], deleted: reply.deleted === true };
  const drawn = useRef<HTMLLIElement>(null);
  // Brought into view once, as it is first drawn: a tab shown again is scrolled where it was left.
  const broughtTo = useKeptRef<number | null>('replies:brought', null);
  useEffect(() => {
    if (!asked || broughtTo.current === reply.seq) return;
    broughtTo.current = reply.seq;
    scrollsItself();
    const there = () => drawn.current?.scrollIntoView({ block: 'center' });
    there();
    // Kept in view as what is above it comes to its height (a post's or a summary's editor is loaded after the
    // replies are drawn, and pushed it out of view on a thread; what answered it comes over the replies in a drawer's
    // Comments), until whoever reads does something on the page.
    const page = drawn.current?.closest('.topic-page, .topic-drawer');
    if (!page) return;
    const growing = new ResizeObserver(there);
    growing.observe(page);
    const acts = ['wheel', 'touchstart', 'pointerdown', 'keydown'];
    const stop = () => {
      growing.disconnect();
      for (const act of acts) window.removeEventListener(act, stop, true);
    };
    for (const act of acts) window.addEventListener(act, stop, true);
    return stop;
  }, [asked]);
  const mark = async () => {
    await attempt(() => topicsApi.answer(props.topic, isAnswer ? null : reply.seq));
    props.onChanged();
  };
  // Begun on a few words: what they are, and whether what was said on them stands resolved.
  const on = reply.parent === null && props.words ? (reply.on ?? null) : null;
  const resolved = on !== null && props.words!.resolved.has(reply.seq);
  // A chain begun on words folds as a thread of comments does (`threadfold.ts`): its first reply, how many more, its
  // newest and any naming whoever reads; never one that holds the reply that answered the topic or the one asked for.
  const handle = myHandle();
  const chain = on !== null && node.depth === 1 ? chainOf(node).map((one) => ({ seq: one.reply.seq, words: one.reply.body, node: one })) : null;
  const chainKey = threadKey(props.topic, reply.seq);
  const held = chain !== null && chain.some((one) => one.seq === props.answer || one.seq === props.asked);
  const chainUsual = chain !== null && threadStartsFolded(chain) && !held;
  const chainFolds = chain !== null && folds(chain, handle);
  const chainFolded = chainFolds && isFolded(chainKey, chainUsual);
  useLayoutEffect(() => {
    if (chain !== null && !chainFolded) sawOpen(chainKey);
  }, [chainKey, chain !== null, chainFolded]);
  const longWords = wordsFold(props.topic, reply.seq, reply.body, handle);
  const stand = async () => {
    if (on === null) return;
    await attempt(() => api.resolve(props.topic, on, !resolved, reply.seq));
    props.onChanged();
  };
  return (
    <li
      ref={drawn}
      class={classes('topic-reply', isAnswer && 'answer', asked && 'asked', on !== null && 'on-words', resolved && 'resolved')}
      data-seq={reply.seq}
      data-depth={node.depth}
      aria-current={asked ? 'true' : undefined}
      data-fold-key={chainFolds ? chainKey : undefined}
      data-fold-usual={chainFolds ? String(chainUsual) : undefined}
      data-folded={chainFolds ? String(chainFolded) : undefined}
    >
      <article class="topic-reply-body">
        <header class="topic-reply-head">
          <strong class="topic-reply-who">{reply.who || reply.by || 'somebody'}</strong>
          <time class="faint" dateTime={new Date(reply.at).toISOString()} title={when(reply.at)}>
            {when(reply.at)}
          </time>
          {isAnswer && <span class="topic-answered-mark">answered it</span>}
          {resolved && <span class="topic-resolved-mark">resolved</span>}
          <ChangedMark of={of} />
          <ChangeMenu record={props.topic} of={of} who={reply.who || 'somebody'} />
        </header>
        {on !== null &&
          (props.words!.found(on) ? (
            <button type="button" class="ghost topic-reply-on" title="Show these words in the article" onClick={() => props.words!.to(on)}>
              <q>{props.words!.about(on)}</q>
            </button>
          ) : (
            <p class="topic-reply-on gone">
              <q>{props.words!.about(on)}</q> <span class="faint">about words no longer there</span>
            </p>
          ))}
        <ChangedWords record={props.topic} of={of}>
          <Clamped class="topic-reply-words" fold={longWords}>
            <Prose text={reply.body} attached={props.topic} />
          </Clamped>
        </ChangedWords>
        <footer class="topic-reply-acts">
          <CommentReactions record={props.topic} seq={reply.seq} reactions={reply.reactions} adds={!of.deleted} then={props.onChanged} />
          {props.mayReply && (
            <button type="button" class="ghost" aria-expanded={props.open === reply.seq} onClick={() => props.setOpen(props.open === reply.seq ? null : reply.seq)}>
              Reply
            </button>
          )}
          {props.mayMark && !of.deleted && (
            <button type="button" class="ghost" onClick={() => void mark()}>
              {isAnswer ? 'Not the answer' : 'Mark as the answer'}
            </button>
          )}
          {on !== null && props.mayReply && (
            <button type="button" class="ghost" onClick={() => void stand()}>
              {resolved ? 'Reopen' : 'Resolve'}
            </button>
          )}
        </footer>
        {props.open === reply.seq && (
          <ReplyBox
            topic={props.topic}
            parent={reply.seq}
            label={`Reply to ${reply.who || 'this'}`}
            onCancel={() => props.setOpen(null)}
            onDone={() => {
              props.setOpen(null);
              props.onChanged();
            }}
          />
        )}
      </article>
      {chain && chainFolded ? (
        <ul class="topic-replies-under">
          {shownOf(chain, true, handle)
            .slice(1)
            .map((shown) =>
              'more' in shown ? (
                <ChainFold key={`more:${shown.more}`} more={shown.more} onUnfold={() => turnFold(chainKey, chainUsual)} />
              ) : (
                <One key={shown.comment.seq} {...props} node={{ ...shown.comment.node, under: [] }} />
              ),
            )}
        </ul>
      ) : node.under.length > 0 &&
        (folded ? (
          <button type="button" class="ghost topic-reply-more" onClick={() => props.turn(reply.seq)}>
            {counted(node) === 1 ? '1 more reply' : `${counted(node)} more replies`}
          </button>
        ) : (
          <ul class="topic-replies-under">
            {node.under.map((under) => (
              <One key={under.reply.seq} {...props} node={under} />
            ))}
            {answering.map((one) => (
              <SendingOne key={`sending:${one.key}`} one={one} />
            ))}
          </ul>
        ))}
      {node.under.length === 0 && answering.length > 0 && (
        <ul class="topic-replies-under">
          {answering.map((one) => (
            <SendingOne key={`sending:${one.key}`} one={one} />
          ))}
        </ul>
      )}
      {chainFolds && !chainFolded && (
        <button type="button" class="ghost thread-fold" aria-expanded="true" onClick={() => turnFold(chainKey, chainUsual)}>
          Fold
        </button>
      )}
      {/* How an agent asked in this chain stands: the chain is its conversation. */}
      {node.depth === 1 && (
        <TurnsUnder
          thread={`topic:${props.topic}:${reply.seq}`}
          last={chainOf(node).findLast((one) => one.reply.by?.startsWith('user:'))?.reply.body ?? null}
          again={async (words) => {
            await attempt(() => topicsApi.reply(props.topic, words, reply.seq));
            props.onChanged();
          }}
        />
      )}
    </li>
  );
}

/** The replies of a topic, as a tree. */
export function Replies(props: Props) {
  const top = tree(props.replies);
  // Which chains were turned from how they start, kept by the tab: a long one starts folded past its third reply.
  const [turned, setTurned] = useKept<number[]>('replies:turned', []);
  const [open, setOpen] = useKept<number | null>('replies:open', null);
  // The chain that holds the answer, and the one the page was opened at, never start folded.
  // A chain begun on words folds as a thread of comments does, in `One`.
  const first = startsFolded(
    top.filter((node) => !(props.words && node.reply.on)),
    [props.answer, props.asked ?? null].filter((seq): seq is number => seq !== null),
  );
  const folded = new Set([...first].filter((seq) => !turned.includes(seq)));
  const turn = (seq: number) => setTurned((was) => (was.includes(seq) ? was.filter((one) => one !== seq) : [...was, seq]));
  // Those on their way, until the replies as read hold them; those they now hold are done with.
  const onWay = stillSending(sending.value, props.topic, props.replies);
  const listed = new Set(props.replies.map((reply) => reply.seq));
  readUpTo.set(props.topic, Math.max(0, ...listed));
  useEffect(() => {
    const read = sentAndRead(sending.peek(), props.topic, props.replies);
    if (read.length > 0) sending.value = sending.peek().filter((one) => !read.includes(one));
  }, [props.replies]);
  const atTop = sendingUnder(onWay, null, listed);
  if (top.length === 0 && atTop.length === 0) return <p class="faint topic-replies-none">Nobody has replied yet.</p>;
  return (
    <ul class="topic-replies">
      {top.map((node) => (
        <One key={node.reply.seq} {...props} node={node} folded={folded} turn={turn} open={open} setOpen={setOpen} coming={onWay} listed={listed} />
      ))}
      {atTop.map((one) => (
        <SendingOne key={`sending:${one.key}`} one={one} />
      ))}
    </ul>
  );
}

/**
 * A reply to a page as a whole begun elsewhere (card 735: a block's Comment in a page's editor, as a library's
 * document's was): what it begins with, by its page, taken up by the page's reply box once it is drawn; the page
 * opens its drawer's Comments for it.
 */
export const replyBegun = signal<{ topic: string; begun: (draft: string) => string } | null>(null);

/** Begins a reply to the page `topic` as a whole with what `begun` makes of what is being written there. */
export function beginReply(topic: string, begun: (draft: string) => string): void {
  replyBegun.value = { topic, begun };
}
