// The drawer of a topic's page, as plain values: which tabs it has, what an
// address says of it after the `#`, and what the page does with what it is
// asked to show (an address, an inbox line, a search hit, a link to a
// reply). A topic's page is its article, or its thread, alone; what else
// there is of it (how it stands and where, what was said on it, what it
// said before) is in the drawer its head's gear opens
// (`views/topicdrawer.tsx`). Holds nothing of the page, so that its cases
// can read it.

/**
 * A tab of a topic's drawer: what it is and where, its properties and how its page is drawn on a site (Details: the
 * owner folded the Page tab into it), its replies (Comments), its revisions (History), and the moving pictures agents
 * made of it (Visual). `design` is no tab: the drawer is the page's Design panel (card 1221, `views/designpanel.tsx`),
 * opened by the Design button in the page's top row, alone in it.
 */
export type TopicPane = 'details' | 'comments' | 'history' | 'visual' | 'design';

/** The tabs a topic's drawer can have, in the order they stand. */
export const PANES: readonly TopicPane[] = ['details', 'comments', 'history', 'visual'];

/** What each tab is called. */
export const PANE_NAMES: Record<TopicPane, string> = { details: 'Details', comments: 'Comments', history: 'History', visual: 'Visual', design: 'Design' };

/**
 * The tabs a topic's drawer has: an article's four, and Visual where it has
 * visuals or one is being asked for (`visual`); a thread's replies are the
 * page itself, so its drawer has Details and History alone.
 */
export function panesOf(article: boolean, visual = false): TopicPane[] {
  return PANES.filter((pane) => (pane === 'comments' ? article : pane === 'visual' ? article && visual : true));
}

/** The tab a drawer shows: the one last chosen where it has it (the Design panel on any page), and Details otherwise. */
export function paneShown(chosen: TopicPane, article: boolean, visual = false): TopicPane {
  if (chosen === 'design') return 'design';
  return panesOf(article, visual).includes(chosen) ? chosen : 'details';
}

/** A tab of the drawer as an address says it after the `#` (`#comments`, `#talk` as it was called before, `#history`, `#details`, `#design`, and `#page`, which is in Details now); nothing for what is none. */
export function paneOfPart(part: string | undefined): TopicPane | null {
  if (part === 'talk' || part === 'comments') return 'comments';
  if (part === 'page') return 'details';
  return part === 'details' || part === 'history' || part === 'visual' || part === 'design' ? part : null;
}

/** What a topic's page is asked to show: its drawer at a tab, or the page alone (`pane` nothing), at a reply or a revision (`seq`), or its article at a heading. */
export interface TopicAsk {
  topic: string;
  pane: TopicPane | null;
  seq: number | null;
  section?: string;
}

/**
 * What the page does with what it was asked, as the topic stands: the
 * drawer opened at a tab, or put away (`drawer` nothing); the reply to
 * mark and bring into view (`reply`), and the revision History shows
 * (`revision`), each nothing to change where it is not said. A reply of
 * an article is in its drawer's Comments; a reply of a thread is on the
 * page itself, which the drawer is put away from. History asked alone is
 * its list of revisions.
 */
export function answerTo(ask: Pick<TopicAsk, 'pane' | 'seq'>, article: boolean): { drawer: TopicPane | null; reply?: number; revision?: number | null } {
  const { pane, seq } = ask;
  if (pane === null) return { drawer: null };
  if (pane === 'history') return { drawer: 'history', revision: seq };
  if (pane === 'design') return { drawer: 'design' };
  if (pane === 'comments') {
    const reply = seq === null ? {} : { reply: seq };
    return article ? { drawer: 'comments', ...reply } : { drawer: null, ...reply };
  }
  return { drawer: 'details' };
}

/**
 * What the address bar says after the `#` of a topic's page, as it shows:
 * the drawer's tab where it is open (`comments`, `history` at the revision
 * shown, `details`), and otherwise the heading its article was taken to, or
 * nothing.
 */
export function showingOf(open: TopicPane | null, revision: number | null, section: string | undefined): { part: string; at?: number; section?: string } {
  if (open === 'history' && revision !== null) return { part: 'history', at: revision };
  if (open) return { part: open };
  return section ? { part: '', section } : { part: '' };
}

