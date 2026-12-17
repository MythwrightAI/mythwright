// A forum's topic as a page of its own, a page of a wiki, and a library's
// document (`DocumentPage`): where it is in its wiki at the left of its top
// row, each page above it pressed to open it, the last being the way up,
// and its title the end of that, renamed in place there by whoever may
// change it, how it stands after it (card 848: `pagewhere.tsx`). No row of
// tools stands under it: what is done to words is on the bar over them, and
// Comment is a button of the row, beside Design (`topicheld.tsx`). Under
// the row it is one of two things (`partsOf` in `topicpage.ts`), with
// nothing stored to say which:
//
// - An **article**, where it is no tracked question and its post says
//   something or it is a page under another: the article alone is the page
//   (`topicarticle.tsx`: its summary, its post, its References and the pages
//   that link to it (`articleend.tsx`), the pages under it).
// - A **thread**, where it is neither, and a tracked question (open,
//   answered or closed) whatever its post says: its summary, what answered
//   it, a question's post and the end of its article (its References and
//   the pages that link to it), the pages under it and its replies.
//
// The rest of it is in the drawer the gear at the right of its head opens
// (`topicdrawer.tsx`): Details (how it stands, chosen there; where it is and
// where in its wiki; who made it; who follows it), Comments (an article's
// replies, `topictalk.tsx`) and History (`topichistory.tsx`). A status set is
// said by the title, and pressed opens Details. Which tab the drawer was
// last open at is kept by the page's tab, said in the address bar while it
// is open (`#comments`, `#history/3`, `#details`), and asked for by an
// address, and by an inbox line, a search hit or a link of a reply, which
// opens Comments at that reply (on a thread, the reply on the page:
// `answerTo` in `topicdrawer.ts`, through `topicshown.ts`); an address of the
// topic alone shows its page with the drawer put away.
//
// Each part is drawn only where it says something, and offered at the head
// to whoever may change it where it does not: Add summary (over the title, with Add icon and Add cover), Add post on a
// question, and on any other thread Write an article.
//
// What it says is read by anybody, and written in place, always, by whoever
// may change it: its post (the article) and summary save themselves as they
// are written, a second after typing stops and as the page is left, the
// head saying how that stands (`topicdoc.tsx`, `topicheld.tsx`,
// `topicsaving.ts`); there is no Edit, Done or Cancel. A long article has
// Contents at its left, and each heading read a link to it (`#s/<slug>`:
// `topiccontents.tsx`); a question's post has neither.
//
// It reads the topic whole by its id or its title (`GET /api/pages/<it>`),
// which hands where it is (`path`) and the pages under it (`pages`) beside
// it, and reads it again whenever the daemon says something of it, of a
// page above it or under it, or of a page moved to it or away (`record.*`,
// `topic.*`), and whenever the topics as the page reads them say another
// page is under it than it has, so a page left open follows what is said
// there and what it is changed to, with nothing polled. An address that
// names it by its title, and its wiki's, is found among the topics read
// (`wikipage.ts`); where several pages are called so, the page says which
// they are. The body and the summary are documents kept in its row
// (`topicdoc.tsx`), saved through the door any record is changed by (`PATCH
// /api/records/<id>`), which goes with its revision whatever door changed
// it; its title the same, said on Enter and as its field is left, once for
// both. What is being written, there, in its title and in a reply's box,
// is kept by the tab while another is shown.
//
// A topic that is a question has a status, shown by its title and chosen
// in its drawer's Details by whoever may change it, among the four or none
// (Not tracked); one with none (a wiki's page, a thread that gathers what is
// known) shows none and offers no reply to be marked as what answered it.
//
// Whoever may change records may change it and mark what answered it, and
// whoever may write records may reply: who may view a topic, and at which
// level, is still to be built.

import { useEffect, useRef, useState } from 'preact/hooks';
import { hrefOf } from '../address.ts';
import { api, ApiError, call } from '../api.ts';
import { covers } from '../holds.ts';
import { replyOf } from '../replies.ts';
import type { Reply } from '../replies.ts';
import { attempt, closeTab, drawer, hints, me, openTab, tabKey, tabs, takeHint } from '../store.ts';
import { isTopicId, lineOf, partsOf, statusOf, topicOfEvent, wholeOf } from '../topicpage.ts';
import { isShelved, tabOfPage } from '../shelf.ts';
import type { Handed, Status, TopicLine, TopicWhole } from '../topicpage.ts';
import { readTopics, topics, topicsApi, topicsRead, wantTopics } from '../topicsread.ts';
import { askTopic, freshPages, sayTopicShowing, topicAsked } from '../topicshown.ts';
import { useEvents } from '../ui.tsx';
import { classes } from '../util.ts';
import { movedHereOrAway, namedIn, pathSaid, treeOfLines, underOf } from '../wikipage.ts';
import type { Named } from '../wikipage.ts';
import { pathOf } from '../wikis.ts';
import { Part as KeptPart, useKept } from './returned.tsx';
import { BranchStrip } from './designbranches.tsx';
import { besides, showBeside } from '../pagesbeside.ts';
import type { BranchLine } from '../topicsread.ts';
import { ArticleEnd } from './articleend.tsx';
import { Article, PagesIn, ThreadPost } from './topicarticle.tsx';
import { sideBoxes } from './boxes.tsx';
import type { Under } from './topicarticle.tsx';
import { focusIn } from '../topicediting.ts';
import type { Editing } from '../topicediting.ts';
import { Summary } from './topicdoc.tsx';
import { Talk } from './topictalk.tsx';
import { FieldIcon } from './pageicon.tsx';
import { TopicHeadIcon } from './topicicon.tsx';
import { AddCover, TopicCover } from './topiccover.tsx';
import { coverOf } from '../pagecover.ts';
import { PeekDesign } from './peekdesign.tsx';
import { CONTENTS_FROM } from '../contents.ts';
import { Contents, headingMarks, useSections } from './topiccontents.tsx';
import { FollowButton } from './followbutton.tsx';
import { LinkButton } from './pagehead.tsx';
import { answerTo, paneShown, showingOf } from '../topicdrawer.ts';
import type { TopicPane } from '../topicdrawer.ts';
import { forgetLive, openTopicDrawer, sayLive, topicOfDrawer } from './topicdrawer.tsx';
import { DesignOf, LaidSheet, PageTokens } from './layoutblocks.tsx';
import { DrawerGear, PageTop } from './pagetop.tsx';
import { PageWhere } from './pagewhere.tsx';
import { HeldBy, SavedMark, useHolding } from './topicheld.tsx';
import { runCommand } from '../commandlist.ts';
import { contextsAt } from '../keyed.ts';
import type { Saver } from './topicheld.tsx';
import { LiveFaces, LiveOf, useLive } from './topiclive.tsx';
import { OnWordsOf, useTopicWords } from './topicwords.tsx';
import { TopicMargin } from './topicmargin.tsx';
import { usePageWords } from './pagewords.tsx';
import { useVisuals, VisualsOf } from './topicvisual.tsx';
import { replyBegun } from './replies.tsx';
import { PROPERTIES_ASKED } from '../propsasked.ts';
import { sayPageRow } from '../pagerows.ts';
import { propsOf } from '../docprops.ts';
import { PeekProps } from './peekprops.tsx';
import { useChosenOutline } from '../chosenblock.ts';
import { usePageDesign } from './designpanel.tsx';
import { DocumentPlace, DocumentSource, DocumentTools, documentLive, FileOfPage, followed, libraryOf, useDocumentFile } from './pagefile.tsx';
import type { FileOf, Shown } from './pagefile.tsx';

/** What the page has of its topic: as last read, or that it is not there, or why it could not be read. */
interface Read {
  topic: TopicWhole | null;
  replies: Reply[];
  /** The pages above it, its wiki first; and those directly under it, in the order they stand. */
  path: Named[];
  pages: Under[];
  /** Its branches, where it is a page that has some (card 1221, P7). */
  branches: BranchLine[];
  gone: string | null;
  failed: string | null;
}

const NOTHING: Read = { topic: null, replies: [], path: [], pages: [], branches: [], gone: null, failed: null };

const namedOf = (value: unknown): Named => {
  const one = (value ?? {}) as Record<string, unknown>;
  const id = typeof one.id === 'string' ? one.id : '';
  return { id, title: typeof one.title === 'string' && one.title ? one.title : id };
};

/** How a topic stands, by its title, where it has a status: pressed, its drawer opens at Details, where it is chosen. */
function StatusBadge({ status, onOpen }: { status: Status; onOpen: () => void }) {
  return (
    <button type="button" class={classes('topic-status', 'topic-status-pick', `is-${status}`)} title="Its status: see and change it in Details" onClick={onOpen}>
      {status}
    </button>
  );
}

/** Where several pages are called what an address said: which they are, each by where it is, each a link to its page. */
function Several({ name, lines }: { name: string; lines: TopicLine[] }) {
  const tree = treeOfLines(topics.value);
  const titleOf = (id: string) => topics.value.find((one) => one.id === id)?.title ?? id;
  return (
    <div class="topic-page">
      <div class="view-head">
        <h1>{name}</h1>
      </div>
      <p class="topic-page-none" role="status">
        {lines.length} pages are called “{name}”. Which one?
      </p>
      <section class="topic-pages" aria-label="Pages called so">
        <ul class="topic-pages-list">
          {lines.map((line) => (
            <li key={line.id}>
              <a class="topic-pages-line" href={hrefOf({ kind: 'topic', id: line.id })} data-topic={line.id}>
                <span class="topic-pages-glyph" aria-hidden="true">
                  <FieldIcon said={line.icon} size={14} />
                </span>
                <span class="topic-pages-title">{pathSaid(pathOf(tree, line.id).slice(0, -1).map(titleOf), line.title)}</span>
              </a>
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
}

/**
 * A document of a project's library as the page it is (card 735): the one page view, given its file. Its tab is its
 * file's, so that its address, pin and Recents are what they were.
 */
/** A library's document as its page: in its own tab, or peeked at in the drawer beside its library (`peek`, `docpeek.tsx`). */
export function DocumentPage({ project, path, record, peek = false }: { project: string; path: string; record: string; peek?: boolean }) {
  const file = { project, path };
  const of = libraryOf(project, path);
  // How it is shown, kept by its tab: it opens written in place, as its page.
  const [chosen, setChosen] = useKept<Shown>('doc.shown', 'write');
  const doc = useDocumentFile(file, of, chosen);
  // Its drawer goes with its tab as that is closed (or the file taken away), as a file's did: opened from another group,
  // it would otherwise outlive the page it is of.
  useEffect(
    () => () => {
      const tab = tabKey({ kind: 'file', project, path });
      if (topicOfDrawer(drawer.peek()) === record && !tabs.peek().some((one) => tabKey(one) === tab)) drawer.value = null;
    },
    [record],
  );
  return <TopicPage id={record} document={{ file, of, doc, show: setChosen }} peek={peek} />;
}

/** What a page has of the file it is, where it is a library's document (`pagefile.tsx`). */
interface Filed {
  file: FileOf;
  of: ReturnType<typeof libraryOf>;
  doc: ReturnType<typeof useDocumentFile>;
  show: (shown: Shown) => void;
}

/**
 * A page. Peeked at (`peek`: a library's document in the drawer beside its library, card 872), it is the page itself,
 * written in place, with its properties over its text where its drawer would hold them: it has no drawer of its own, and
 * what its drawer would show (its comments, its history) opens it in a tab of its own.
 */
export function TopicPage({ id, wiki, document: filed, peek = false, beside }: { id: string; wiki?: string; document?: Filed; peek?: boolean; beside?: { onAway: () => void } }) {
  const [read, setRead] = useKept<Read>('topic', NOTHING);
  // The topics as the page reads them: what finds a page by its title, and says which pages are under one.
  useEffect(() => wantTopics(), []);
  const byName = !isTopicId(id);
  const found = byName && topicsRead.value ? namedIn(topics.value, wiki ?? null, id) : null;
  // By its id; by the one page its title, and its wiki's, says; by its title where none is called so, which the daemon then says is not there.
  const reading = !byName ? id : found && 'found' in found ? found.found.id : topicsRead.value && !found ? id : null;
  const named = useRef(reading);
  named.current = reading;
  // Of the readings on their way, only the one asked for last is taken.
  const asked = useRef(0);
  const readIt = async () => {
    const it = named.current;
    if (it === null) return;
    const mine = ++asked.current;
    try {
      const whole = await topicsApi.read(it);
      if (mine !== asked.current) return;
      // A library's page (an address or a link that named it) opens as what it is: a document as its file (`shelf.ts`).
      const shelved = lineOf(whole.page);
      if (isShelved(shelved) && !(filed && shelved.kind === 'document')) {
        openTab(tabOfPage(shelved));
        closeTab(tabKey({ kind: 'topic', id }), true);
        return;
      }
      // Each with whether its block was taken out of the body, and by whom where that is known (card 905, B1).
      const pages = (whole.pages ?? []).map((page) => {
        const said = page as Record<string, unknown>;
        const unplaced = 'unplaced' in said ? { unplaced: typeof said.unplaced === 'string' ? said.unplaced : null } : {};
        return { ...namedOf(page), status: statusOf(said.status), ...unplaced };
      });
      const branches = (whole.branches ?? []).filter((one): one is BranchLine => typeof (one as BranchLine)?.id === 'string');
      setRead({ topic: wholeOf(whole.page), replies: whole.replies.map(replyOf), path: (whole.path ?? []).map(namedOf), pages, branches, gone: null, failed: null });
    } catch (error) {
      if (mine !== asked.current) return;
      if (error instanceof ApiError && error.status === 404) setRead({ ...NOTHING, gone: error.message });
      else setRead((was) => ({ ...was, failed: error instanceof Error ? error.message : String(error) }));
    }
  };
  // Read as the page is made, and so again behind what it last had as it comes back.
  useEffect(() => void readIt(), [reading]);
  const ours = read.topic?.id ?? reading ?? id;
  // What is said of it, of a page above it or under it, and of a page moved to it or away from it.
  const near = [ours, ...read.path.map((page) => page.id), ...read.pages.map((page) => page.id)];
  useEvents(
    ['record.*', 'topic.*', 'comment.*', 'project.file.changed'],
    (event) => {
      const of = topicOfEvent(event)?.topic;
      if ((of && near.includes(of)) || movedHereOrAway(event, ours)) void readIt();
      // A document's file written by another program, or as its source, is the page written.
      else if (filed && event.topic === 'project.file.changed' && event.data?.project === filed.file.project && event.data?.path === filed.file.path) void readIt();
    },
    [near.join(' ')],
  );
  // A page made under it, or taken away from under it, is said of that page: the topics as they are read say so.
  const under = topicsRead.value && read.topic ? underOf(topics.value, read.topic.id).join(' ') : null;
  useEffect(() => {
    if (under !== null && under !== read.pages.map((page) => page.id).join(' ')) void readIt();
  }, [under]);
  const changed = () => {
    void readIt();
    void readTopics();
  };
  // A status, an answer: read again before it is said to be kept.
  const set = async (fields: Record<string, unknown>) => {
    const id = read.topic?.id;
    if (!id) return false;
    const done = await attempt(() => api.setRecord(id, fields));
    if (done === undefined) return false;
    void readTopics();
    await readIt();
    return true;
  };
  // The tab its drawer was last open at, the reply an address or an inbox line asked it to be opened at, and the
  // revision its history shows, where it shows one: kept by the page's tab, so that the drawer opens again as it was left.
  const [pane, setPane] = useKept<TopicPane>('pane', 'details');
  const [askedAt, setAskedAt] = useKept<number | null>('asked', null);
  const [revision, setRevision] = useKept<number | null>('revision', null);
  // Write an article and Add summary, pressed: what draws the part before anything is written in it.
  const [writing, setWriting] = useKept('writing', false);
  const [summing, setSumming] = useKept('summing', false);
  // Where the cursor was asked to go: into what was just begun.
  const [editing, setEditing] = useKept<Editing>('editing', {});
  const topic = read.topic;
  const scopes = me.value?.principal.scopes ?? [];
  const mayChange = covers(scopes, 'records:write');
  const parts = topic ? partsOf(topic, { mayChange, writing, summing }) : null;
  // Where its article is taken, and its headings (`topiccontents.tsx`).
  const sections = useSections(read.topic?.body ?? '', parts?.article ?? false, [read.topic?.body, parts?.article]);
  // The layout block chosen (card 1221), outlined where it is drawn, by its id: the same block whatever is done round it.
  useChosenOutline(() => sections.page.current, read.topic?.id ?? null);
  // Its documents saving themselves as they are written: the head says how that stands (`topicheld.tsx`). Each save
  // says what it began from and the page's sitting; what the daemon keeps is read again behind it.
  const saver: Saver = async (name, text, base, sitting, leaving, live) => {
    const id = read.topic?.id;
    if (!id) return null;
    const asked = { fields: { [name]: text }, base: { [name]: base }, sitting, ...(live === undefined ? {} : { live }) };
    try {
      const saved = await (leaving ? topicsApi.saveLeaving(id, asked) : topicsApi.save(id, asked));
      void readTopics();
      void readIt();
      const now = wholeOf(saved.page);
      return { text: name === 'body' ? now.body : now.summaryWhole, choose: saved.conflicts?.[name] ?? null };
    } catch {
      return null;
    }
  };
  const held = useHolding(sections.page, saver, mayChange, peek || beside !== undefined ? null : (read.topic?.id ?? null));
  // Written by several at once: who is here, and the room each document writes through (`topiclive.tsx`).
  // A document seen as its source (or as published) is written as its file there, and leaves the room its page writes
  // through: let go of where nobody else is in it, the page joins it afresh from what its file says as it is written in
  // as a page again.
  const asSource = filed !== undefined && filed.doc.shown !== 'write';
  const together = useLive(asSource ? null : (read.topic?.id ?? null), mayChange, me.value?.actor ?? '');
  // Whether its drawer is open: the drawer showing is this topic's.
  const open = topic !== null && topicOfDrawer(drawer.value) === topic.id;
  const openAt = (at: TopicPane) => {
    setPane(at);
    if (peek) return void (filed && openTab({ kind: 'file', ...filed.file }));
    // Drawn beside another page (card 1221, P7), it has no drawer of its own: it is opened in place, at it.
    if (beside && topic) return void openTab({ kind: 'topic', id: topic.id, title: topic.title });
    if (topic && !open) openTopicDrawer(topic);
  };
  // A document's properties are at the top of Details in its drawer (`topicdrawer.tsx`): asked for by the keyboard
  // (`page.properties`, `propsasked.ts`), the drawer opens there, or closes where it is open there already.
  const hasProps = filed?.of !== null && filed?.of !== undefined && propsOf(filed.of.library.fields).length > 0;
  const propsAsked = () => (open && pane === 'details' ? (drawer.value = null) : openAt('details'));
  // Its Design panel (card 1221, `designpanel.tsx`): the button in Aa's place and Alt, Shift and B open it in its drawer,
  // and close it; a block pressed while it is open is chosen.
  const design = usePageDesign({ topic, peek: peek || beside !== undefined, open, pane, openAt, close: () => (drawer.value = null), mayChange });
  // What is drawn beside it, where something is (`pagesbeside.ts`): a branch of it, or its page or another branch.
  const besideId = beside || peek || !topic ? null : (besides.value[topic.id] ?? null);
  // The row of its library it is, for what is drawn in its text and offered by its `/` menu of what names it (card 851).
  useEffect(() => {
    if (topic) sayPageRow(topic.id, filed?.of ? { project: filed.file.project, table: filed.of.library.name, record: filed.of.record } : null);
  }, [topic?.id, filed?.of?.record, filed?.of?.library.name]);
  // What was said on a few words of its article (`topicwords.tsx`): a card with no room beside them opens in Comments.
  const onWords = useTopicWords(topic?.id ?? null, topic?.body ?? '', parts?.article ?? false, () => openAt('comments'));
  // And on words of the page that are not written in an editor: its References, a table drawn, its info box (`pagewords.tsx`).
  usePageWords(topic?.id ?? null, mayChange ? onWords.words : null);
  // Comment on the page's tools with no words chosen: on the page as a whole, in its drawer's Comments, its box given the keyboard.
  const [boxAsked, setBoxAsked] = useState(0);
  const commentOnPage = () => {
    // On the page as a whole: what was said on words, opened there before, is put away, so the keyboard goes to the box.
    onWords.aside?.close();
    openAt('comments');
    setBoxAsked((was) => was + 1);
  };
  // Comment at the page's head, beside Design: on the words chosen in its article, as the bar over them and Ctrl or Cmd,
  // Alt and M do (`comment.add`), and with none chosen on the page as a whole. Pressed, the keyboard stays where it was
  // (`onMouseDown` on the button): in the article, with what is chosen in it.
  const comment = () => {
    const inDoc = document.activeElement?.closest('.topic-doc .ProseMirror') ?? null;
    if (inDoc && runCommand('comment.add', { el: inDoc, here: contextsAt(inDoc) })) return;
    commentOnPage();
  };
  // A document's comments asked for by name (the mark on its line in its library): its drawer opens on them, the box
  // one is said in given the keyboard, as it is opened and again while it is showing.
  const fileTab = filed ? tabKey({ kind: 'file', ...filed.file }) : null;
  const commentsAsked = fileTab !== null && hints.value[fileTab]?.comments === true;
  useEffect(() => {
    if (commentsAsked && topic && fileTab && takeHint(fileTab)) commentOnPage();
  }, [commentsAsked, topic !== null]);
  // A reply begun on a block of it (its Comment): its drawer's Comments, where its box takes it up.
  const begunHere = replyBegun.value?.topic === topic?.id && topic !== null;
  useEffect(() => {
    if (begunHere) commentOnPage();
  }, [begunHere]);
  // The moving pictures agents make of it (`topicvisual.tsx`), each shown in its drawer's Visual.
  const visuals = useVisuals(topic, mayChange, () => openAt('visual'));
  // What it was asked to show, taken up once it is read, since a reply of a thread is on the page and one of an article in its drawer.
  // Taken as it is asked when this is run, not as it was when the page was drawn: an address that changed between the two (an
  // article read, then `#history/1`) asked again, and the ask the page was drawn with would put away the newer one unseen.
  const wanted = topicAsked.value;
  useEffect(() => {
    const wanted = topicAsked.peek();
    if (!wanted || wanted.topic !== ours || !topic || !parts) return;
    topicAsked.value = null;
    const answer = answerTo(wanted, parts.article);
    if (answer.reply !== undefined) setAskedAt(answer.reply);
    if (answer.revision !== undefined) setRevision(answer.revision);
    if (answer.drawer) openAt(answer.drawer);
    else if (open) drawer.value = null;
    if (wanted.section) sections.jumpTo(wanted.section);
  }, [wanted, ours, topic?.id]);
  // What it has said to its drawer, let go of as it goes (it holds what the page draws).
  useEffect(() => {
    const id = topic?.id;
    return id ? () => forgetLive(id) : undefined;
  }, [topic?.id]);
  // What it has said to its drawer, as it is drawn.
  useEffect(() => {
    if (topic && parts) {
      const document = filed ? documentLive(filed.file, filed.of, filed.doc, filed.show, () => setPane('history')) : undefined;
      sayLive({ topic, replies: read.replies, path: read.path, article: parts.article, mayChange, pane, choose: setPane, asked: askedAt, revision, onRevision: setRevision, set, changed, words: onWords.aside, visuals, boxAsked, document });
    }
  });
  // What the address bar says of it after the `#`: its drawer's tab where it is open (at the revision shown on History),
  // and otherwise its article's heading it was taken to, or nothing.
  const showing = showingOf(open && parts ? paneShown(pane, parts.article, visuals.all.length > 0 || visuals.waiting) : null, revision, parts?.article ? sections.jump?.section : undefined);
  useEffect(() => {
    if (topic && !peek && !beside) sayTopicShowing(topic.id, showing.part, showing.at, showing.section);
  }, [topic?.id, showing.part, showing.at, showing.section]);

  if (found && 'several' in found) return <Several name={id} lines={found.several} />;
  if (read.gone) {
    return (
      <div class="topic-page">
        <div class="view-head">
          <h1>Page</h1>
        </div>
        <p class="topic-page-none" role="status">
          {read.gone}
        </p>
      </div>
    );
  }
  if (!topic || !parts) return <div class="empty">{read.failed ? `It could not be read: ${read.failed}` : 'Reading the page'}</div>;
  // A page made under it at once, called so until its title is written: opened with its title chosen in its field.
  const newPage = async () => {
    const made = await attempt(() => call<Handed>('POST', '/pages', { title: 'Untitled', under: topic.id }));
    if (made === undefined) return;
    freshPages.add(made.id);
    changed();
    openTab({ kind: 'topic', id: made.id, title: 'Untitled' });
  };
  // What is begun is begun with the cursor in it.
  const addSummary = () => {
    setSumming(true);
    setEditing((was) => focusIn(was, 'summary'));
  };
  const writeArticle = () => {
    setWriting(true);
    setEditing((was) => focusIn(was, 'body'));
  };
  const summary = parts.summary && <Summary record={topic.id} saved={topic.summaryWhole} editable={mayChange} editing={editing} onGone={() => setSumming(false)} />;
  // What a thread draws between what answered it and its replies: its post, where it is a question that has one, its sources and the pages that link to it, then the pages in it.
  const between = (
    <>
      {parts.post && (
        <ThreadPost
          topic={topic}
          mayChange={mayChange}
          editing={editing}
          onEmptied={() => setWriting(false)}
          onLeave={writing ? () => setWriting(false) : undefined}
        />
      )}
      <ArticleEnd topic={topic.id} body={topic.body} />
      <PagesIn pages={read.pages} body={topic.body} mayAdd={mayChange} onAdd={() => void newPage()} />
    </>
  );

  // A document seen as its source or as published: its head, and the file as that.
  const asFile = asSource ? filed : null;
  const page = (
    <FileOfPage.Provider value={filed?.file ?? null}>
    <HeldBy.Provider value={held.holding}>
      <LiveOf.Provider value={together.live}>
      <div
        ref={sections.page}
        class="topic-page reading-column page-themed"
        data-topic={topic.id}
        data-file={filed?.file.path}
        data-shows={parts.article ? 'article' : 'thread'}
        data-props={hasProps && !peek ? '' : undefined}
        data-peek={peek ? '' : undefined}
        data-beside={beside ? '' : undefined}
        {...{ [`on${PROPERTIES_ASKED}`]: hasProps && !peek ? propsAsked : undefined }}
        {...design.marks}
        onClickCapture={(event) => {
          design.press(event);
          if (filed) followed(event, filed.file.project, filed.file.path);
        }}
      >
        {/* The top of the page: where it is at the left, and what the page offers at the right, above the cover and the
            title, as a document's bar is: words follow words and icons icons (Follow, what adds a part, Close or Open
            again; then how the page is shown and the gear that opens its drawer). How saving stands stays with the title,
            which stays in sight while something is written. */}
        <PageTop
          inHead={peek}
          where={
            <PageWhere
              path={read.path}
              id={topic.id}
              title={topic.title}
              renaming={mayChange ? { onSaved: changed } : undefined}
              after={
                <>
                  {topic.status && <StatusBadge status={topic.status} onOpen={() => openAt('details')} />}
                  <LiveFaces faces={together.faces} />
                  {mayChange && <SavedMark said={held.said} />}
                </>
              }
            />
          }
        >
          {/* Peeked at in the drawer, its row is the drawer's head (card 1218): its Source, Design, link and pin act on it there,
              Design's text size on what is read in the drawer alone, and its gear opens it whole at its Details. */}
          {beside ? (
            <>
              <button type="button" class="ghost" onClick={() => openTab({ kind: 'topic', id: topic.id, title: topic.title })}>
                Open
              </button>
              <button type="button" class="ghost" aria-label="Put it away from beside the page" onClick={beside.onAway}>
                Put away
              </button>
            </>
          ) : peek ? (
            <>
              {/* Not Share, which its Public among its properties is, for its path to have the room. */}
              {filed && <DocumentTools file={filed.file} of={filed.of} doc={filed.doc} onShow={filed.show} shares={false} />}
              {/* Design, where its Aa stood (card 1218, spec 1246): the size of its text here, its look, and the way to its whole panel. */}
              <PeekDesign
                topic={topic}
                mayChange={mayChange}
                set={set}
                onWhole={() => {
                  askTopic(topic.id, 'design');
                  if (filed) openTab({ kind: 'file', ...filed.file });
                }}
              />
              {filed && <DocumentPlace file={filed.file} />}
              <DrawerGear open={false} label={`Open it in a tab at its ${parts.article ? 'details, comments and history' : 'details and history'}`} onPress={() => openAt(pane)} />
            </>
          ) : (
            <>
            {topic.discussion !== false && <FollowButton thing={{ kind: 'page', thing: topic.id }} />}
            {parts.writeArticle && (
              <button type="button" class="ghost topic-write-article" onClick={writeArticle}>
                Write an article
              </button>
            )}
            {parts.writePost && (
              <button type="button" class="ghost topic-write-post" onClick={writeArticle}>
                Add post
              </button>
            )}
            {mayChange &&
              topic.status !== null &&
              (topic.status === 'closed' ? (
                <button type="button" onClick={() => void set({ status: 'open' })}>
                  Open again
                </button>
              ) : (
                <button type="button" onClick={() => void set({ status: 'closed' })}>
                  Close
                </button>
              ))}
            {filed && <DocumentTools file={filed.file} of={filed.of} doc={filed.doc} onShow={filed.show} />}
            {/* Comment, its own button beside Design (it ended the row of tools that stood over the page). */}
            {mayChange && parts.article && (
              <button type="button" class="ghost topic-comment-button" aria-label="Comment" data-tip="Comment on the words chosen (Ctrl+Alt+M), or on the page" onMouseDown={(event) => event.preventDefault()} onClick={comment}>
                <svg width="15" height="15" viewBox="0 0 16 16" aria-hidden="true">
                  <path d="M2.5 3.5h11v7h-6l-3 2.5v-2.5h-2z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" />
                </svg>
                <span class="topic-comment-says">Comment</span>
              </button>
            )}
            {/* Design, where Aa was (card 1221); Aa's six are For you, first in Details under the gear (card 1485). */}
            <button type="button" class={classes('ghost design-button', design.designing && 'on')} aria-pressed={design.designing} data-tip="Design: this page as a web page, for everyone who reads it (Alt+Shift+B)" onClick={design.toggle}>
              Design
            </button>
            {filed && <DocumentPlace file={filed.file} />}
            {/* A page of a wiki copies its address as a document's does (its tools hold its own): by its title's words and its number. */}
            {!filed && <LinkButton tab={{ kind: 'topic', id: topic.id, title: topic.title }} />}
            {/* Its tabs, where the Design panel is open in its drawer: the gear goes to Details. */}
            <DrawerGear open={open && !design.designing} label={parts.article ? 'Details, comments and history' : 'Details and history'} onPress={() => (design.designing ? openAt('details') : open ? (drawer.value = null) : openAt(pane === 'design' ? 'details' : pane))} />
            </>
          )}
        </PageTop>
        {asFile ? (
          <DocumentSource file={asFile.file} doc={asFile.doc} marked={onWords.words?.marked} onMark={(seqs, anchor) => onWords.words?.open(seqs, anchor, { top: 0, margin: null })} />
        ) : (
        <>
        {/* What it says of its branches: a branch, whose it is; a page, its branches, each put beside it by a press (P7). */}
        {!peek && <BranchStrip topic={topic} branches={read.branches} onDesign={() => (design.designing ? undefined : design.toggle())} />}
        <TopicCover topic={topic} mayChange={mayChange} onSet={set} />
        <TopicHeadIcon
          topic={topic}
          mayChange={mayChange}
          onSet={(icon) => set({ icon })}
          covered={coverOf(topic.cover) !== null}
          beside={
            mayChange && (
              <>
                <AddCover topic={topic} onSet={set} />
                {/* Hidden until it is written: offered with Add icon and Add cover, over the title, as they are. */}
                {parts.addSummary && (
                  <button type="button" class="ghost topic-add-summary" onClick={addSummary}>
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                      <path d="M4 6h16M4 12h10M4 18h7" />
                    </svg>
                    Add summary
                  </button>
                )}
              </>
            )
          }
        />
        {/* Peeked at, its properties stand over its text, changed there (`docpeek.tsx`). */}
        {peek && filed?.of && (
          <PeekProps
            project={filed.file.project}
            library={filed.of.library}
            record={filed.of.record}
            title={topic.title}
            setTitle={
              mayChange
                ? async (title) => {
                    await api.setRecord(topic.id, { title });
                    changed();
                  }
                : undefined
            }
          />
        )}
        {/* Its layout blocks are drawn from the design library of its project: its colours, components and forms. */}
        <PageTokens project={topic.project} />
        <LaidSheet project={topic.project} />
        <DesignOf.Provider value={topic.project}>
        {parts.article ? (
          <OnWordsOf.Provider value={mayChange ? onWords.words : null}>
          <VisualsOf.Provider value={mayChange ? visuals : null}>
          <Article
            topic={topic}
            pages={read.pages}
            mayChange={mayChange}
            summary={summary}
            editing={editing}
            onAddPage={() => void newPage()}
            onEmptied={() => setWriting(false)}
            onLeave={writing ? () => setWriting(false) : undefined}
            contents={sections.headings.length >= CONTENTS_FROM ? <Contents topic={topic.id} headings={sections.headings} onJump={sections.jumpTo} /> : undefined}
            headed={headingMarks(topic.id, sections.jumpTo)}
            boxes={sideBoxes(topic.body, topic.id)}
            margin={mayChange && onWords.margin ? <TopicMargin of={onWords.margin} covered={open} /> : undefined}
            margined={mayChange && onWords.margin !== null && (onWords.margin.marked.length > 0 || onWords.margin.active !== null)}
          />
          </VisualsOf.Provider>
          </OnWordsOf.Provider>
        ) : (
          <>
            {summary}
            <Talk topic={topic} replies={read.replies} mayChange={mayChange} asked={askedAt} onChanged={changed} paned={false} between={between} />
          </>
        )}
        </DesignOf.Provider>
        </>
        )}
        </div>
        {filed?.doc.doings.asked}
      </LiveOf.Provider>
    </HeldBy.Provider>
    </FileOfPage.Provider>
  );
  if (!besideId) return page;
  // Beside another, each is a page of its own: its own editor, room and what it keeps by the tab (`Part`).
  return (
    <div class="pages-beside" data-beside-of={topic.id}>
      {page}
      <div class="page-beside">
        <KeptPart name={`beside:${besideId}`}>
          <TopicPage key={besideId} id={besideId} beside={{ onAway: () => showBeside(topic.id, null) }} />
        </KeptPart>
      </div>
    </div>
  );
}
