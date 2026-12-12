// A topic's page asked to show its drawer at one of its tabs, and at one of
// its replies or revisions: an address that names its comments
// (`/topic/<title>#comments`, `#comments/r-42`, and `#talk` as they were
// called before), its history (`#history`, `#history/3`) or its details
// (`#details`), or one that names it alone, which is the page with no
// drawer, or its article at a heading (`#s/<slug>`); an inbox line of
// somebody named in a reply, a search hit or a link to a reply, which opens
// its comments at that reply, marked and brought into view (on a thread, the
// reply on the page itself: `answerTo` in `topicdrawer.ts`). Said here and
// taken up by the page as it is drawn; and what the page shows now, which
// the address bar says while it shows (`address.ts`, `shownNow`), as a Git
// page's is (`gitshown.ts`).

import { signal } from '@preact/signals';
import { openTab } from './store.ts';
import type { Tab } from './tab.ts';
import type { TopicAsk, TopicPane } from './topicdrawer.ts';

/** What a topic's page is asked to show, until the page takes it up. */
export const topicAsked = signal<TopicAsk | null>(null);

/** Asks a topic's page to show its drawer at a tab (the page alone where none), at a reply, revision or heading where one is said, without opening it: whoever asks opens it. */
export function askTopic(topic: string, pane: TopicPane | null, seq: number | null = null, section?: string): void {
  topicAsked.value = section ? { topic, pane, seq, section } : { topic, pane, seq };
}

/** Opens a topic's page with its comments at the reply said at `seq`: in `tab`, which is a library's document's own (`tabOfPage`) for one. */
export function showReply(topic: string, seq: number, tab: Tab = { kind: 'topic', id: topic }): void {
  askTopic(topic, 'comments', seq);
  openTab(tab);
}

/**
 * What each topic's page shows now, by the topic's id: the tab its drawer
 * is open at (`comments`, `details`, or `history` at the revision shown),
 * nothing where it is put away; and the heading of its article it was last
 * taken to (`section`).
 */
export const topicShowing = signal<Record<string, { part: string; at?: number; section?: string }>>({});

/** Says what a topic's page shows now, as the page chooses it. */
export function sayTopicShowing(topic: string, part: string, at?: number, section?: string): void {
  const was = topicShowing.peek()[topic];
  if ((was?.part ?? '') === part && was?.at === at && was?.section === section) return;
  topicShowing.value = { ...topicShowing.peek(), [topic]: { part, ...(at === undefined ? {} : { at }), ...(section ? { section } : {}) } };
}

/** The pages just made from a page's foot, whose title is to be written: each opens with its title chosen in its field. */
export const freshPages = new Set<string>();
