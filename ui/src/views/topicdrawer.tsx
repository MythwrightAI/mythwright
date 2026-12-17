// The drawer of a topic's page, opened from the gear at the right of its
// head (and from its status, by its title, at Details): what is of the
// topic beside what it says, a tab each, as a card's drawer has them.
//
// - **Details**: For you first, how the page reads for whoever has it open alone (Aa's six, `ForYou` of
//   `designpanel.tsx`, card 1485); a document's properties next, each changed here
//   (`docprops.tsx`, card 840); how it stands, chosen here by whoever may change it among
//   the four or none (Not tracked); where it is (its project, or the
//   workspace it is the own of); where it is in its wiki (the page it is
//   under, or none), moved by Move to… as the Topics panel moves it; who
//   made it and when; who follows it; and what is attached to it, the
//   pictures, films and files its text names (`recordfiles.tsx`): pressed,
//   each opens over the page, a film or a sound played there.
// - **Page** (in Details now): how its page is drawn where a site of its project shows it
//   (`topicpagetab.tsx`): its template, width, cover and colours.
// - **Comments**, with how many replies it has: its talk (`topictalk.tsx`),
//   what answered it and its replies as a tree, with the box a reply is
//   written in. Only an article's: a thread's replies are the page itself.
// - **History**, with how many revisions it has (`topichistory.tsx`).
// - Its **Design** panel (card 1221, `designpanel.tsx`), opened by Design in the page's top row: no tab, the drawer alone.
//
// The page holds what it read of the topic, and what is kept of its drawer
// by its tab: which tab was last open there, the reply asked for and the
// revision shown (`useKept` in `topicpage.tsx`). It says them here as it is
// drawn (`sayLive`), and the drawer draws what the page said last of its
// topic, so that the two never read it twice and the tab chosen outlives
// the drawer put away. The drawer reads the revisions itself, so that its
// tab says how many there are; again whenever the topic is written.

import { signal } from '@preact/signals';
import { useEffect, useRef, useState } from 'preact/hooks';
import { projectName, projects, speaker } from '../store.ts';
import type { Drawer } from '../store.ts';
import { goneBy } from '../drawerkept.ts';
import { peopleKnown, usePeople } from '../peopleknown.ts';
import type { Reply } from '../replies.ts';
import { revisionOf } from '../revisions.ts';
import type { Revision } from '../revisions.ts';
import { workspaces } from '../spaces.ts';
import { panesOf, paneShown, PANE_NAMES } from '../topicdrawer.ts';
import type { TopicPane } from '../topicdrawer.ts';
import { statusChoices } from '../topicpage.ts';
import type { Status, TopicWhole } from '../topicpage.ts';
import { topics, topicsApi } from '../topicsread.ts';
import { actorKind, classes, conductorName, when } from '../util.ts';
import type { Named } from '../wikipage.ts';
import { useKept } from './returned.tsx';
import { offer } from './rowmenu.tsx';
import { onWordsOnly } from '../replies.ts';
import { History } from './topichistory.tsx';
import { DiscussionSwitch, Talk } from './topictalk.tsx';
import { ThreadCard } from './anchored.tsx';
import type { WordsAside } from './topicwords.tsx';
import { VisualPane } from './topicvisual.tsx';
import type { Visuals } from './topicvisual.tsx';
import { Details as FileDetails } from './doctools.tsx';
import { DocProps } from './docprops.tsx';
import { NamedLines } from './namedhere.tsx';
import { propsOf } from '../docprops.ts';
import { tabCalled } from '../recordfiles.ts';
import type { DocLive } from './doctools.tsx';
import { WikiMoved } from './wikimoved.tsx';
import { AttachedPanel, useAttached } from './recordfiles.tsx';
import { PageGroup } from './topicpagetab.tsx';
import { DesignPane, ForYou } from './designpanel.tsx';
import { TitleLine } from './titleline.tsx';
import { pageHref } from './topicarticle.tsx';
import { DrawerTabs, openPageDrawer, pageOfDrawer, saidTo } from './pagetop.tsx';

/** What a topic's page says of its topic to its drawer, as it is drawn. */
export interface TopicLive {
  topic: TopicWhole;
  replies: Reply[];
  /** The pages above it, its wiki first: the last is the one it is under. */
  path: Named[];
  article: boolean;
  mayChange: boolean;
  /** The tab last chosen, kept by the page's tab. */
  pane: TopicPane;
  choose: (pane: TopicPane) => void;
  /** The reply asked for (an address, an inbox line, a search hit), marked in Comments. */
  asked: number | null;
  /** The times its Comments' box was asked for, which then takes the keyboard. */
  boxAsked?: number;
  /** The revision History shows, by its number; nothing for the list. */
  revision: number | null;
  onRevision: (nth: number | null) => void;
  /** Sets the topic's fields, as its page sets them. */
  set: (fields: Record<string, unknown>) => Promise<boolean>;
  changed: () => void;
  /** The comments on a few words of its article shown in Comments, where the margin had no room for them (`topicwords.tsx`). */
  words?: WordsAside | null;
  /** The moving pictures agents made of it (`topicvisual.tsx`). */
  visuals?: Visuals;
  /** What its file is and what can be done with it, where it is a library's document (`pagefile.tsx`). */
  document?: DocLive;
}

/** What each topic's page said last of its topic, by the topic's id. */
const { said: live, say, forget } = saidTo<TopicLive>();

/** Lets go of what a topic's page said, as the page goes. */
export const forgetLive = forget;

/**
 * What each topic is called as its page read it last, apart from the rest, so that the drawer's head follows a rename
 * and the frame that draws it is drawn again for nothing else.
 */
const titles = signal<Record<string, string>>({});

/** Says what a topic's page has of its topic now, for its drawer to draw. */
export function sayLive(now: TopicLive): void {
  const { id, title } = now.topic;
  say(id, now);
  if (titles.peek()[id] !== title) titles.value = { ...titles.peek(), [id]: title };
}

/** The topic the drawer `now` is of, where it is one of a topic's page. */
export function topicOfDrawer(now: Drawer | null): string | null {
  const of = pageOfDrawer(now);
  return of?.startsWith('topic:') ? of.slice('topic:'.length) : null;
}

/**
 * Opens the drawer of a topic's page. It has no page to open out on: it
 * is only ever opened beside the topic's own.
 */
export function openTopicDrawer(topic: TopicWhole): void {
  openPageDrawer(`topic:${topic.id}`, {
    // Called what the topic is called now, as its page last read it.
    get title() {
      return titles.value[topic.id] ?? topic.title;
    },
    body: () => <TopicDrawer key={topic.id} id={topic.id} />,
    gone: goneBy(() => topicsApi.read(topic.id)),
  });
}

/** The drawer's tabs, one row of them, and the one chosen under them. */
function TopicDrawer({ id }: { id: string }) {
  const now = live.value[id];
  const [revisions, setRevisions] = useKept<Revision[] | null>('history:read', null);
  const [failed, setFailed] = useState<string | null>(null);
  // Of the readings on their way, only the one asked for last is taken.
  const reading = useRef(0);
  const updated = now?.topic.updated;
  useEffect(() => {
    const mine = ++reading.current;
    topicsApi
      .revisions(id)
      .then((read) => {
        if (mine !== reading.current) return;
        setRevisions(read.map(revisionOf));
        setFailed(null);
      })
      .catch((error) => mine === reading.current && setFailed(error instanceof Error ? error.message : String(error)));
  }, [id, updated]);
  if (!now) return <p class="faint">Reading the page</p>;
  const { topic, article } = now;
  // Shown where it has some, or where one waits for its project's environment to be chosen there.
  const visual = (now.visuals?.all.length ?? 0) > 0 || now.visuals?.waiting === true;
  const shown = paneShown(now.pane, article, visual);
  // Its Design panel (card 1221) is the drawer alone, with no tabs: the gear by its title goes back to them.
  if (shown === 'design') return <DesignPane topic={topic} mayChange={now.mayChange} set={now.set} />;
  // With its discussion off, Comments holds what was said on its words alone, and counts that.
  const comments = (topic.discussion === false ? onWordsOnly(now.replies) : now.replies).filter((reply) => !reply.deleted).length;
  const counts: Record<TopicPane, number | null> = { details: null, comments, history: revisions?.length ?? null, visual: now.visuals?.all.length ?? null, design: null };
  const panes = panesOf(article, visual).map((pane) => ({ id: pane, name: PANE_NAMES[pane], count: counts[pane] }));
  return (
    <div class="record-tabs topic-drawer" data-topic={id} data-pane={shown}>
      <DrawerTabs panes={panes} shown={shown} label={article ? 'Details, comments and history' : 'Details and history'} kind="topic" of={id} onChoose={now.choose} />
      {shown === 'details' && <Details now={now} />}
      {shown === 'comments' && now.words && (
        <div class="topic-words-aside">
          <ThreadCard key={JSON.stringify(now.words.thread.anchor)} record={topic.id} thread={now.words.thread} asked={now.words.asked} onClose={now.words.close} aside />
        </div>
      )}
      {shown === 'comments' && (
        <Talk
          topic={topic}
          replies={now.replies}
          mayChange={now.mayChange}
          asked={now.asked}
          onChanged={now.changed}
          paned
          boxAsked={now.boxAsked}
          onDiscussion={(on) => void now.set({ discussion: on })}
        />
      )}
      {shown === 'visual' && now.visuals && <VisualPane topic={topic} of={now.visuals} />}
      {shown === 'history' && (
        <History topic={topic} mayChange={now.mayChange} of={article ? 'article' : 'thread'} revisions={revisions} failed={failed} shown={now.revision} onShow={now.onRevision} onRestore={now.set} />
      )}
    </div>
  );
}

/**
 * How a topic stands: to whoever may change it, pressed to choose another
 * among the four or none (Not tracked), which a topic with none is offered
 * as Add status; to anybody else, said, or that it is not tracked.
 */
export function StatusPick({ status, mayChange, onChoose }: { status: Status | null; mayChange: boolean; onChoose: (status: Status | null) => void }) {
  if (!mayChange) return status ? <span class={classes('topic-status', `is-${status}`)}>{status}</span> : <span class="faint">Not tracked</span>;
  const choose = (event: MouseEvent) => {
    const from = event.currentTarget as HTMLElement;
    const box = from.getBoundingClientRect();
    const items = statusChoices(status).map((one) => ({
      label: one.label,
      chosen: one.chosen,
      apart: one.value === null,
      ...(one.closed ? { closed: one.closed } : {}),
      act: () => void (one.chosen || onChoose(one.value)),
    }));
    offer({ x: box.left, y: box.bottom + 2 }, items, { from, label: 'Status' });
  };
  return status ? (
    <button type="button" class={classes('topic-status', 'topic-status-pick', `is-${status}`)} aria-haspopup="menu" title="Change its status" onClick={choose}>
      {status}
    </button>
  ) : (
    <button type="button" class="ghost topic-status-add" aria-haspopup="menu" title="Track it as a question" onClick={choose}>
      Add status
    </button>
  );
}

/** Where a topic is: the project it is of, or the workspace it is the own of; nothing where neither is known. */
export function placeSaid(topic: Pick<TopicWhole, 'project' | 'workspace'>): string {
  if (topic.project) return projects.value.find((one) => one.id === topic.project)?.name ?? topic.project;
  return workspaces.value.find((one) => one.id === topic.workspace)?.name ?? '';
}

/** Somebody by their actor, as the people read name them; an agent by its name, a project's conductor by its; anybody else as somebody. */
function nameOf(actor: string): string {
  const known = peopleKnown.value.find((one) => one.actor === actor)?.name;
  if (known) return known;
  if (actorKind(actor) === 'conductor') return conductorName(actor, speaker.value?.name ?? 'conductor', projectName);
  return actor.startsWith('agent:') ? actor.slice('agent:'.length) : 'somebody no longer here';
}

/** What is attached to a page, as a card's Attachments tab lists it: each opened over the page, a film played there. */
function PageAttached({ record, may }: { record: string; may: boolean }) {
  const [list, read] = useAttached(record);
  return (
    <section class="details-group details-attachments" aria-label="Attachments">
      <h3 class="details-group-head">{tabCalled(list?.length ?? null)}</h3>
      <AttachedPanel record={record} list={list} may={may} read={read} />
    </section>
  );
}

/** What a topic is and where, and how it stands, chosen here. */
function Details({ now }: { now: TopicLive }) {
  usePeople();
  const { topic, mayChange } = now;
  const [moving, setMoving] = useState(false);
  const above = now.path.at(-1) ?? null;
  const line = topics.value.find((one) => one.id === topic.id);
  const followers = topic.followers.map(nameOf);
  const place = placeSaid(topic);
  // A page's discussion (`kernel::topics::discussion_of`): its status and followers are said only while it is on.
  const on = topic.discussion !== false;
  return (
    <div class="topic-details" role="tabpanel" id={`topic-details-${topic.id}`} aria-labelledby={`topic-pane-details-${topic.id}`}>
      {/* How the page reads for whoever has it open, theirs alone, first (card 1485: set where settings are, under the
          gear, not in Design, which is the page's own for everybody). */}
      <ForYou />
      {/* Its properties next, a group of their own: its Title (the drawer beside its page says no name of its own), then a
          document's, changed here (card 840, `docprops.tsx`), and what names it, of each relation turned on to show here
          (card 851). */}
      <section class="details-group details-props" aria-label="Properties">
        <h3 class="details-group-head">Properties</h3>
        <dl class="topic-details-list">
          <TitleLine title={topic.title} set={mayChange ? (title) => now.set({ title }) : undefined} />
          {now.document?.of && propsOf(now.document.of.library.fields).length > 0 && (
            <>
              <DocProps project={now.document.project} library={now.document.of.library} record={now.document.of.record} dirty={false} />
              <NamedLines project={now.document.project} record={now.document.of.record} />
            </>
          )}
        </dl>
      </section>
      {/* How its page is drawn where a site shows it, what the Page tab held (the owner: in Details too). */}
      <PageGroup topic={topic} mayChange={mayChange} set={now.set} />
      <section class="details-group details-about" aria-label="About it">
      <dl class="topic-details-list">
        <dt title="Discussion">Discussion</dt>
        <dd class="topic-details-discussion">
          <DiscussionSwitch on={on} mayChange={mayChange} onSwitch={(discussion) => void now.set({ discussion })} />
        </dd>
        {on && (
          <>
            <dt title="Status">Status</dt>
            <dd class="topic-details-status">
              <StatusPick status={topic.status} mayChange={mayChange} onChoose={(status) => void now.set({ status })} />
            </dd>
          </>
        )}
        {place && (
          <>
            <dt title="In">In</dt>
            <dd class="topic-details-where">{place}</dd>
          </>
        )}
        <dt title="Under">Under</dt>
        <dd class="topic-details-under">
          {above ? (
            <a class="topic-details-page" href={pageHref(above)}>
              {above.title}
            </a>
          ) : (
            <span class="faint">A wiki of its own</span>
          )}
          {mayChange && line && (
            <button type="button" class="ghost topic-details-move" onClick={() => setMoving(true)}>
              Move to…
            </button>
          )}
        </dd>
        <dt title="Made">Made</dt>
        <dd class="topic-details-made">
          <span>
            {/* A file says nobody who wrote it: a library's document was made by whoever wrote its file. */}
            {topic.createdBy && topic.createdBy !== 'system' ? `By ${nameOf(topic.createdBy)}, ` : ''}
            <time dateTime={new Date(topic.created).toISOString()}>{when(topic.created)}</time>
          </span>
        </dd>
        {on && (
          <>
            <dt title="Followers">Followers</dt>
            <dd class="topic-details-followers">{followers.length ? followers.join(', ') : <span class="faint">Nobody follows it yet</span>}</dd>
          </>
        )}
      </dl>
      {now.document && <FileDetails now={now.document} publicAbove={now.document.of !== null && propsOf(now.document.of.library.fields).some((one) => one.name === 'public')} />}
      </section>
      {/* A library's document keeps what is put in it as files beside it, not as a record's attachments. */}
      {!now.document && <PageAttached record={topic.id} may={mayChange} />}
      {moving && line && <WikiMoved page={line} onClose={() => setMoving(false)} />}
    </div>
  );
}
