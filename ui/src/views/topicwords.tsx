// Comments on a few words of a topic's article, as Google Docs has them:
// Comment on the bar over words chosen (or Ctrl or Cmd, Alt and M) opens a
// card beside them; the words are marked softly while what was said on them
// stands open; pressed, a mark opens its card again. Each is said on the
// topic as a library document's are (`anchored.tsx`): kept with the words
// it is about and a few either side, found again as the article changes,
// and drawn by the editor over its words, never written into its text.
//
// Each is also a reply in the drawer's Comments (`topictalk.tsx`), quoting
// its words: pressed, they bring the page to them; where they are no longer
// in the article, it says so, and the comment stays. A card that has no
// room beside the article opens there. Resolved, its words are marked no
// more and it stays in Comments, where it may be opened again.

import { createContext } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import type { Thread } from '../anchored.ts';
import type { Anchor } from '../anchors.ts';
import { useThreads } from './anchored.tsx';

/** What the article's editor takes of the comments on its words. */
export type Words = ReturnType<typeof useThreads>;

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
export function useTopicWords(topic: string | null, body: string, article: boolean, openComments: () => void) {
  const [thread, setThread] = useState<Thread | null>(null);
  const record = article ? topic : null;
  const threads = useThreads(record, body, 'write', {
    thread,
    show: (one) => {
      setThread(one);
      openComments();
    },
  });
  useEffect(() => setThread(null), [record]);
  const aside: WordsAside | null = thread && record ? { thread, asked: threads.asked, close: () => setThread(null) } : null;
  return { words: record ? threads : null, aside };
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
