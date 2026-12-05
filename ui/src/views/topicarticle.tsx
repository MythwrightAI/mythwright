// A topic's article, its page itself where it is one
// (`partsOf` in `topicpage.ts`): its summary where it has one, its post
// (the article itself, read by anybody and written in place as blocks by
// whoever may change it, saving itself: `topicdoc.tsx`),
// its headings read each with what the page puts beside it (`headed`), its
// References and the pages that link to it (`articleend.tsx`), and the
// pages directly under it at its end. The article's column has room at its
// left for a column of its contents (`contents`) and at its right for boxes
// beside it (`boxes`):
// each drawn only where it is handed something, and the column keeps a
// reader's width whatever is beside it. A note its post has for its top is
// drawn over all of them, and a series its post places at its end
// after its text (`boxes.tsx`); the post then leaves those out.
//
// The pages under a page are listed here and, on a thread, under its
// summary (`PagesIn`). A tracked question is a thread whatever its post
// says: its post is drawn there over the pages and replies (`ThreadPost`).

import type { ComponentChildren } from 'preact';
import { hrefOf } from '../address.ts';
import { boxedOf } from '../boxes.ts';
import { read } from '../prose.ts';
import { statusSaid } from '../topicpage.ts';
import type { Status, TopicWhole } from '../topicpage.ts';
import type { Named } from '../wikipage.ts';
import { ArticleEnd } from './articleend.tsx';
import { BoxesApart, NoteDrawn, SeriesDrawn } from './boxes.tsx';
import { openOf } from '../topicediting.ts';
import type { Editing } from '../topicediting.ts';
import { DocField } from './topicdoc.tsx';
import { TopicIcon } from './pageicon.tsx';
import type { Heading } from '../contents.ts';
import { Headed } from '../ui.tsx';
import { held } from '../pageblocks.ts';
import { UnplacedNote } from './pageblock.tsx';

/** A page directly under the topic, as its reading hands it: `unplaced` where its block was taken out of the body, by whom where that is known (card 905, B1). */
export interface Under extends Named {
  status: Status | null;
  unplaced?: string | null;
}

/** A page's address, as a link on the page: opened as a tab beside what is open when it is pressed. */
export const pageHref = (page: Named): string => hrefOf({ kind: 'topic', id: page.id, title: page.title });

/**
 * The pages directly under a page that have no block in its body (card 905, B1: those that have are drawn there), in
 * the order they stand, each opening its page, and said where its block was taken out; and, for whoever may write, a
 * way to add one.
 */
export function PagesIn({ pages, body = '', mayAdd, onAdd }: { pages: Under[]; body?: string; mayAdd: boolean; onAdd: () => void }) {
  if (pages.length === 0) return null;
  const ids = new Set(pages.map((page) => page.id));
  const blocked = new Set(held(body, (page) => ids.has(page)).map((one) => one.page));
  const listed = pages.filter((page) => !blocked.has(page.id));
  const adding = mayAdd && (
    <button type="button" class="ghost topic-new-page" onClick={onAdd}>
      + New page
    </button>
  );
  if (listed.length === 0) return adding ? <section class="topic-pages topic-pages-held" aria-label="Pages in it">
        {adding}
      </section> : null;
  return (
    <section class="topic-pages" aria-label="Pages in it">
      <h2 class="topic-part-label">Pages in it</h2>
      <ul class="topic-pages-list">
        {listed.map((page) => {
          const how = statusSaid(page.status);
          return (
            <li key={page.id}>
              <a class="topic-pages-line" href={pageHref(page)} data-topic={page.id}>
                <span class="topic-pages-glyph" aria-hidden="true">
                  <TopicIcon id={page.id} size={14} />
                </span>
                <span class="topic-pages-title">{page.title}</span>
                {how && <span class="faint topic-pages-status">{how}</span>}
              </a>
              {page.unplaced !== undefined && <UnplacedNote page={page.id} by={page.unplaced} mayClear={mayAdd} />}
            </li>
          );
        })}
      </ul>
      {adding}
    </section>
  );
}

interface Props {
  topic: TopicWhole;
  pages: Under[];
  /** Whether whoever reads it may change it, and add a page under it. */
  mayChange: boolean;
  /** Its summary's band, where the page draws one: at the top of the article. */
  summary?: ComponentChildren;
  /** Where the page asked the cursor to go. */
  editing: Editing;
  onAddPage: () => void;
  /** Saved empty, the post is no article: a topic that is no page of a wiki is a thread again. */
  onEmptied: () => void;
  /** Its post left before anything is saved in it, where Write an article began it: it is a thread again. */
  onLeave?: () => void;
  /** A column of what is in it, at its left; and boxes beside it, at its right. */
  contents?: ComponentChildren;
  boxes?: ComponentChildren;
  /** The cards of what was said on its words, in the page's margin at its right (`topicmargin.tsx`). */
  margin?: ComponentChildren;
  /** Whether there are comments on its words (or one begun), for which a centred or full-width column leaves room at its right (`appearance.css`). */
  margined?: boolean;
  /** What stands beside each heading of its post, where it is read (`topiccontents.tsx`). */
  headed?: (heading: Heading) => ComponentChildren;
}

/** What says nothing is kept as nothing, and not as the empty line an emptied editor gives; saved so, the post is taken away. */
const keptAs = (body: string) => (body.trim() ? body : '');

/** A thread's post, where the thread is a question that says something or is being written: over the pages in it and its replies. Written in place, as an article's is. */
export function ThreadPost(props: {
  topic: TopicWhole;
  mayChange: boolean;
  editing: Editing;
  onEmptied: () => void;
  /** Left before anything is saved in it, where Add post began it: the question has no post again. */
  onLeave?: () => void;
}) {
  const { topic, mayChange } = props;
  return (
    <section class="topic-post" aria-label="Post">
      <h2 class="topic-part-label">Post</h2>
      <DocField
        name="body"
        record={topic.id}
        saved={topic.body}
        editable={mayChange}
        {...openOf(props.editing, 'body')}
        empty=""
        kept={keptAs}
        onEmptied={props.onEmptied}
        onLeave={props.onLeave}
      />
    </section>
  );
}

/** A topic's article: as a tab's panel, its note over all, its contents at its left, its boxes at its right, the article between. */
export function Article(props: Props) {
  const { topic, pages, mayChange } = props;
  // Whoever may not change it is shown no empty post on a page that holds pages: those are what it says.
  const post = mayChange || topic.body.trim() || pages.length === 0;
  // What its post draws apart from its text, as last saved: its note at the top, and a series at its end.
  const boxed = boxedOf(read(topic.body));
  return (
    <div class="topic-article" id={`topic-article-${topic.id}`} data-margined={props.margined ? '' : undefined}>
      {boxed.head && (
        <section class="topic-head-note" aria-label="Note" data-part="note">
          <NoteDrawn box={boxed.head} record={topic.id} head />
        </section>
      )}
      {props.contents && <div class="topic-article-contents">{props.contents}</div>}
      <div class="topic-article-main topic-parts">
        {props.summary}
        {post && (
          <section class="topic-post" aria-label="Article">
            <Headed.Provider value={props.headed ?? null}>
              <BoxesApart.Provider value>
                <DocField
                  name="body"
                  record={topic.id}
                  saved={topic.body}
                  editable={mayChange}
                  {...openOf(props.editing, 'body')}
                  empty={mayChange ? '' : 'Nothing is written here yet.'}
                  kept={keptAs}
                  onEmptied={props.onEmptied}
                  onLeave={props.onLeave}
                />
              </BoxesApart.Provider>
            </Headed.Provider>
          </section>
        )}
        {boxed.end.length > 0 && (
          <section class="topic-boxes-end" aria-label="Series" data-part="series">
            {boxed.end.map((box, at) => (
              <SeriesDrawn key={at} box={box} record={topic.id} />
            ))}
          </section>
        )}
        <ArticleEnd topic={topic.id} body={topic.body} />
        <PagesIn pages={pages} body={topic.body} mayAdd={mayChange} onAdd={props.onAddPage} />
      </div>
      {props.boxes && (
        <aside class="topic-article-boxes" data-part="boxes">
          {props.boxes}
        </aside>
      )}
      {props.margin}
    </div>
  );
}
