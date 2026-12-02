// A forum's topic as a page of its own, and a page of a
// wiki: where it is in its wiki over its title, each page above it pressed
// to open it, the last being the way up; what it is called and how it
// stands at its head, its title written in place by whoever may change it.
// Under that it is one of two things (`partsOf` in `topicpage.ts`), with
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
import { isTopicId, lineOf, partsOf, statusOf, titled, topicOfEvent, wholeOf } from '../topicpage.ts';
import { isShelved, tabOfPage } from '../shelf.ts';
import type { Handed, Status, TopicLine, TopicWhole } from '../topicpage.ts';
import { readTopics, topics, topicsApi, topicsRead, wantTopics } from '../topicsread.ts';
import { freshPages, sayTopicShowing, topicAsked } from '../topicshown.ts';
import { useEvents } from '../ui.tsx';
import { classes } from '../util.ts';
import { crumbsOf, movedHereOrAway, namedIn, pathSaid, treeOfLines, underOf } from '../wikipage.ts';
import type { Named } from '../wikipage.ts';
import { pathOf } from '../wikis.ts';
import { useKept } from './returned.tsx';
import { offer } from './rowmenu.tsx';
import { ArticleEnd } from './articleend.tsx';
import { Article, PagesIn, ThreadPost, pageHref } from './topicarticle.tsx';
import { sideBoxes } from './boxes.tsx';
import type { Under } from './topicarticle.tsx';
import { focusIn } from '../topicediting.ts';
import type { Editing } from '../topicediting.ts';
import { Summary } from './topicdoc.tsx';
import { Talk } from './topictalk.tsx';
import { FieldIcon, TopicIcon } from './pageicon.tsx';
import { TopicHeadIcon } from './topicicon.tsx';
import { AddCover, TopicCover } from './topiccover.tsx';
import { coverOf } from '../pagecover.ts';
import { Appearance } from './appearance.tsx';
import { CONTENTS_FROM } from '../contents.ts';
import { Contents, headingMarks, useSections } from './topiccontents.tsx';
import { FollowButton } from './followbutton.tsx';
import { answerTo, paneShown, showingOf } from '../topicdrawer.ts';
import type { TopicPane } from '../topicdrawer.ts';
import { openTopicDrawer, sayLive, topicOfDrawer } from './topicdrawer.tsx';
import { DesignOf, PageTokens } from './layoutblocks.tsx';
import { DrawerGear, PageTop } from './pagetop.tsx';
import { EditingTools, HeldBy, SavedMark, useHolding } from './topicheld.tsx';
import type { Saver } from './topicheld.tsx';
import { LiveFaces, LiveOf, useLive } from './topiclive.tsx';
import { OnWordsOf, useTopicWords } from './topicwords.tsx';
import { TopicMargin } from './topicmargin.tsx';
import { usePageWords } from './pagewords.tsx';
import { useVisuals, VisualsOf } from './topicvisual.tsx';
import { replyBegun } from './replies.tsx';
import { DocProps } from './docprops.tsx';
import { DocumentPlace, DocumentSource, DocumentTools, documentLive, FileOfPage, followed, libraryOf, useDocumentFile } from './pagefile.tsx';
import type { FileOf, Shown } from './pagefile.tsx';

/** What the page has of its topic: as last read, or that it is not there, or why it could not be read. */
interface Read {
  topic: TopicWhole | null;
  replies: Reply[];
  /** The pages above it, its wiki first; and those directly under it, in the order they stand. */
  path: Named[];
  pages: Under[];
  gone: string | null;
  failed: string | null;
}

const NOTHING: Read = { topic: null, replies: [], path: [], pages: [], gone: null, failed: null };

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

/**
 * Where a page is, over its title: its wiki and each page above it, each
 * pressed to open it, the last being the way up. A long path keeps the
 * wiki and the last two, and the rest are a menu under `…`.
 */
function Path({ path }: { path: Named[] }) {
  if (path.length === 0) return null;
  const { shown, folded } = crumbsOf(path);
  const fold = (event: MouseEvent) => {
    const from = event.currentTarget as HTMLElement;
    const box = from.getBoundingClientRect();
    const items = folded.map((page) => ({ label: page.title, act: () => openTab({ kind: 'topic', id: page.id, title: page.title }) }));
    offer({ x: box.left, y: box.bottom + 2 }, items, { from, label: 'The pages between' });
  };
  return (
    <nav class="topic-path" aria-label="Where it is">
      {shown.map((page, at) => (
        <span class="topic-path-part" key={page === 'fold' ? 'fold' : page.id}>
          {at > 0 && (
            <span class="topic-path-sep" aria-hidden="true">
              ›
            </span>
          )}
          {page === 'fold' ? (
            <button type="button" class="ghost topic-path-fold" aria-haspopup="menu" aria-label={`${folded.length} pages between`} onClick={fold}>
              …
            </button>
          ) : (
            <a class="topic-path-page" href={pageHref(page)} title={at === shown.length - 1 ? `Up to ${page.title}` : page.title}>
              <TopicIcon id={page.id} size={13} />
              {page.title}
            </a>
          )}
        </span>
      ))}
    </nav>
  );
}

/**
 * What a page is called, written in place by whoever may change it: said on
 * Enter and as the field is left, once for both, through the door any
 * record is changed by. A page just made from a page's foot opens with it
 * chosen, to be written.
 */
function TitleField({ topic, onSaved }: { topic: TopicWhole; onSaved: () => void }) {
  const [typed, setTyped] = useKept<string | null>('title:typed', null);
  const [wrong, setWrong] = useState<string | null>(null);
  const asked = useRef<string | null>(null);
  const field = useRef<HTMLTextAreaElement>(null);
  useEffect(() => {
    if (!freshPages.delete(topic.id)) return;
    field.current?.focus();
    field.current?.select();
  }, [topic.id]);
  const save = async () => {
    if (typed === null) return;
    const { title, refused } = titled(typed);
    if (refused) return setWrong(refused);
    if (title === topic.title) return setTyped(null);
    if (title === asked.current) return;
    asked.current = title;
    setWrong(null);
    try {
      await api.setRecord(topic.id, { title });
      setTyped(null);
      onSaved();
    } catch (error) {
      setWrong(error instanceof Error ? error.message : String(error));
    } finally {
      asked.current = null;
    }
  };
  return (
    <form
      class="topic-title-form"
      onSubmit={(event) => {
        event.preventDefault();
        void save();
      }}
    >
      {/* A box that wraps, as a long title does: as wide as what is written in it, and as tall, which what stands
          behind it with the same words says (`.topic-title-sized`). */}
      <span class="topic-title-sized" data-said={`${typed ?? topic.title} `}>
        <textarea
          ref={field}
          class={classes('topic-page-title', 'topic-title-field', typed !== null && 'unsaved')}
          aria-label="Title"
          rows={1}
          cols={1}
          value={typed ?? topic.title}
          maxLength={200}
          aria-invalid={wrong ? 'true' : undefined}
          aria-describedby={wrong ? 'topic-title-wrong' : undefined}
          onInput={(event) => {
            setTyped(event.currentTarget.value);
            setWrong(null);
          }}
          onKeyDown={(event) => {
            // Enter says it: a title is one line.
            if (event.key === 'Enter') {
              event.preventDefault();
              return void save();
            }
            if (event.key !== 'Escape' || typed === null) return;
            event.stopPropagation();
            setTyped(null);
            setWrong(null);
          }}
          onBlur={() => void save()}
        />
      </span>
      {wrong && (
        <p id="topic-title-wrong" role="alert" class="error-text topic-title-wrong">
          {wrong}
        </p>
      )}
    </form>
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
export function DocumentPage({ project, path, record }: { project: string; path: string; record: string }) {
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
  return <TopicPage id={record} document={{ file, of, doc, show: setChosen }} />;
}

/** What a page has of the file it is, where it is a library's document (`pagefile.tsx`). */
interface Filed {
  file: FileOf;
  of: ReturnType<typeof libraryOf>;
  doc: ReturnType<typeof useDocumentFile>;
  show: (shown: Shown) => void;
}

export function TopicPage({ id, wiki, document: filed }: { id: string; wiki?: string; document?: Filed }) {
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
      const pages = (whole.pages ?? []).map((page) => ({ ...namedOf(page), status: statusOf((page as Record<string, unknown>).status) }));
      setRead({ topic: wholeOf(whole.page), replies: whole.replies.map(replyOf), path: (whole.path ?? []).map(namedOf), pages, gone: null, failed: null });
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
  // Its documents saving themselves as they are written: the head says how that stands (`topicheld.tsx`). Each save
  // says what it began from and the page's sitting; what the daemon keeps is read again behind it.
  const head = useRef<HTMLDivElement>(null);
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
  const held = useHolding(head, saver, mayChange);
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
    if (topic && !open) openTopicDrawer(topic);
  };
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
  // What it has said to its drawer, as it is drawn.
  useEffect(() => {
    if (topic && parts) {
      const document = filed ? documentLive(filed.file, filed.of, filed.doc, filed.show, () => setPane('history')) : undefined;
      sayLive({ topic, replies: read.replies, path: read.path, article: parts.article, mayChange, pane, choose: setPane, asked: askedAt, revision, onRevision: setRevision, set, changed, words: onWords.aside, visuals, boxAsked, document });
    }
  });
  // What the address bar says of it after the `#`: its drawer's tab where it is open (at the revision shown on History),
  // and otherwise its article's heading it was taken to, or nothing.
  const showing = showingOf(open && parts ? paneShown(pane, parts.article, visuals.all.length > 0) : null, revision, parts?.article ? sections.jump?.section : undefined);
  useEffect(() => {
    if (topic) sayTopicShowing(topic.id, showing.part, showing.at, showing.section);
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
      <PagesIn pages={read.pages} mayAdd={mayChange} onAdd={() => void newPage()} />
    </>
  );

  // A document seen as its source or as published: its head, and the file as that.
  const asFile = asSource ? filed : null;
  return (
    <FileOfPage.Provider value={filed?.file ?? null}>
    <HeldBy.Provider value={held.holding}>
      <LiveOf.Provider value={together.live}>
      <div
        ref={sections.page}
        class="topic-page reading-column page-themed"
        data-topic={topic.id}
        data-file={filed?.file.path}
        data-shows={parts.article ? 'article' : 'thread'}
        onClickCapture={filed ? (event) => followed(event, filed.file.project, filed.file.path) : undefined}
      >
        {/* The top of the page: where it is at the left, and what the page offers at the right, above the cover and the
            title, as a document's bar is: words follow words and icons icons (Follow, what adds a part, Close or Open
            again; then how the page is shown and the gear that opens its drawer). How saving stands stays with the title,
            which stays in sight while something is written. */}
        <PageTop where={<Path path={read.path} />}>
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
          <Appearance />
          {filed && <DocumentPlace file={filed.file} />}
          <DrawerGear open={open} label={parts.article ? 'Details, comments and history' : 'Details and history'} onPress={() => (open ? (drawer.value = null) : openAt(pane))} />
        </PageTop>
        {asFile ? (
          <DocumentSource file={asFile.file} doc={asFile.doc} marked={onWords.words?.marked} onMark={(seqs, anchor) => onWords.words?.open(seqs, anchor, { top: 0, margin: null })} />
        ) : (
        <>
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
        <div ref={head} class={classes('view-head topic-page-head', held.writing && 'is-writing')} data-holds-top={held.writing ? '' : undefined}>
          {mayChange ? <TitleField topic={topic} onSaved={changed} /> : <h1 class="topic-page-title">{topic.title}</h1>}
          {topic.status && <StatusBadge status={topic.status} onOpen={() => openAt('details')} />}
          <span class="grow" />
          <LiveFaces faces={together.faces} />
          {mayChange && <SavedMark said={held.said} />}
          {mayChange && <EditingTools held={held} onComment={parts.article ? commentOnPage : undefined} />}
        </div>
        {/* Its layout blocks are drawn from the design library of its project: its colours, components and forms. */}
        <PageTokens project={topic.project} />
        <DesignOf.Provider value={topic.project}>
        {parts.article ? (
          <OnWordsOf.Provider value={mayChange ? onWords.words : null}>
          <VisualsOf.Provider value={mayChange ? visuals : null}>
          <Article
            topic={topic}
            pages={read.pages}
            mayChange={mayChange}
            summary={
              // A document's properties stand at the top of its article, over its summary, where its library declares any (`docprops.tsx`).
              filed?.of ? (
                <>
                  <DocProps project={filed.file.project} library={filed.of.library} record={filed.of.record} dirty={false} />
                  {summary}
                </>
              ) : (
                summary
              )
            }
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
}
