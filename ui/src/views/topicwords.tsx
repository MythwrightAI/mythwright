// Comments on a few words of a topic's article, as Google Docs has them:
// Comment on the bar over words chosen (or Ctrl or Cmd, Alt and M) opens a
// card beside them, in the page's right margin (`topicmargin.tsx`), where
// every comment stands beside its words; the words are marked softly while
// what was said on them stands open; pressed, a mark makes its card the one
// being written in. Each is said on the
// topic as a library document's are (`anchored.tsx`): kept with the words
// it is about and a few either side, found again as the article changes,
// and drawn by the editor over its words, never written into its text.
//
// Each is also a reply in the drawer's Comments (`topictalk.tsx`), quoting
// its words: pressed, they bring the page to them; where they are no longer
// in the article, it says so, and the comment stays. Where the page has no
// room for cards beside the article (a phone, a page narrowed by the
// drawer), a card opens in the drawer's Comments instead. Resolved, its words are marked no
// more and it stays in Comments, where it may be opened again.

import { createContext } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { threadOf } from '../anchored.ts';
import type { Thread } from '../anchored.ts';
import { comments } from '../journey.ts';
import type { Anchor } from '../anchors.ts';
import { useThreads } from './anchored.tsx';
import { askWords, whoToAsk } from '../askedof.ts';
import { keepAsked, lastAsked } from '../askedkept.ts';
import { agents, keepDraft } from '../store.ts';
import { saidAs } from './comments.tsx';
import type { Active, MarginOf } from './topicmargin.tsx';

/** What the article's editor takes of the comments on its words, and Ask on the bar over words chosen. */
export type Words = ReturnType<typeof useThreads> & { ask?: (anchor: Anchor, placed: Parameters<ReturnType<typeof useThreads>['begin']>[1]) => void };

export const OnWordsOf = createContext<Words | null>(null);

/** The comments of a few words shown in the drawer's Comments, where the margin had no room for them: what puts them away, and the times they were asked for. */
export interface WordsAside {
  thread: Thread;
  asked: number;
  close(): void;
}

/**
 * What a topic's page holds of the comments on its article's words (`article`: whether it is one): what its editor
 * takes, and the card shown in its drawer's Comments, which `openComments` opens.
 */
export function useTopicWords(topic: string | null, body: string, article: boolean, openComments: () => void, project: string | null = null) {
  const [thread, setThread] = useState<Thread | null>(null);
  const record = article ? topic : null;
  const threads = useThreads(record, body, 'write', {
    thread,
    show: (one) => {
      setThread(one);
      openComments();
    },
  });
  // In the margin: the card being written in, the times one was asked for, and whether there is room there now.
  const [active, setActive] = useState<Active | null>(null);
  const [asked, setAsked] = useState(0);
  const room = useRef(false);
  const layer = useRef<HTMLElement | null>(null);
  useEffect(() => {
    setThread(null);
    setActive(null);
  }, [record]);
  const inMargin = (one: Active) => {
    setThread(null);
    setActive(one);
    setAsked((times) => times + 1);
  };
  const words: Words = {
    ...threads,
    // Begun or pressed: in the margin where it has room, and in the drawer where it has none.
    begin: (anchor, placed) => {
      const at = layer.current;
      if (room.current && at) return inMargin({ thread: { anchor, seqs: [] }, top: placed.box.top - at.getBoundingClientRect().top });
      threads.begin(anchor, { ...placed, margin: null });
    },
    open: (seqs, anchor, placed) => {
      if (room.current && layer.current) return inMargin({ thread: { anchor, seqs }, top: null });
      threads.open(seqs, anchor, { ...placed, margin: null });
    },
    // A comment begun as Comment begins one, its box holding the agent to ask (`askedof.ts`), its answer under it.
    ask: (anchor, placed) => {
      if (!record) return;
      const name = whoToAsk(agents.value, project, lastAsked());
      if (name) keepAsked(name);
      keepDraft(saidAs(record, anchor), { text: askWords(name), base: '' });
      words.begin(anchor, placed);
    },
    beside: null,
    opened: active ? openOf(threads.lines ?? [], active.thread) : threads.opened,
  };
  const margin: MarginOf | null = record
    ? {
        record,
        marked: threads.marked,
        active,
        setActive,
        asked,
        setRoom: (now) => {
          room.current = now;
          if (!now) setActive(null);
        },
        layer,
      }
    : null;
  const aside: WordsAside | null = thread && record ? { thread, asked: threads.asked, close: () => setThread(null) } : null;
  return { words: record ? words : null, aside, margin };
}

/** The comments a card stands for, whose mark is drawn as the open one. */
function openOf(lines: Parameters<typeof comments>[0], thread: Thread): number[] {
  return [...new Set([...thread.seqs, ...threadOf(comments(lines), thread).map(({ line }) => line.seq)])];
}

const TO_WORDS = 'topic-to-words';

/** Brings the page of the topic `record` to the words a comment is about (from its drawer's Comments). */
export function toWords(record: string, anchor: Anchor): void {
  window.dispatchEvent(new CustomEvent(TO_WORDS, { detail: { record, anchor } }));
}

/** Told when the page of the topic `record` is to be brought to a comment's words. */
export function useToWords(record: string, then: ((anchor: Anchor) => void) | null): void {
  const latest = useRef(then);
  latest.current = then;
  useEffect(() => {
    const heard = (event: Event) => {
      const { detail } = event as CustomEvent<{ record: string; anchor: Anchor }>;
      if (detail.record === record) latest.current?.(detail.anchor);
    };
    window.addEventListener(TO_WORDS, heard);
    return () => window.removeEventListener(TO_WORDS, heard);
  }, [record]);
}
