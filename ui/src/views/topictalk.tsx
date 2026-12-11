// A topic's talk: the reply that answered it, while it stands answered,
// drawn first so that it is the first thing read; then its replies as a
// tree under a box that begins a new chain (`replies.tsx`). Where the topic
// is an article it is Comments in its page's drawer (`topicdrawer.tsx`), and
// on a thread it is the page under its head and summary, with the pages
// under it (`between`) after what answered it.

import type { ComponentChildren } from 'preact';
import { useMemo, useState } from 'preact/hooks';
import { aboutOf, blocksOfMarkdown, found } from '../anchors.ts';
import { articleOf, isArticlePart } from '../articlepart.ts';
import { answerOf, onWordsOnly, resolvedChains } from '../replies.ts';
import type { Reply } from '../replies.ts';
import { mayAnswer } from '../topicpage.ts';
import type { TopicWhole } from '../topicpage.ts';
import { Prose } from '../ui.tsx';
import { when } from '../util.ts';
import { Replies, ReplyBox } from './replies.tsx';
import type { OnWordsSaid } from './replies.tsx';
import { openBeside } from './articledrawer.tsx';
import { toWords } from './topicwords.tsx';

interface Props {
  topic: TopicWhole;
  replies: Reply[];
  /** Whether whoever reads it may reply, and mark what answered it. */
  mayChange: boolean;
  /** The reply the page was asked to show (an inbox line, a link to it): marked, its chain unfolded, brought into view once. */
  asked: number | null;
  onChanged: () => void;
  /** Whether it is Comments in the drawer beside an article; on a thread it is the page. */
  paned: boolean;
  /** What a thread draws between what answered it and its replies: the pages under it. */
  between?: ComponentChildren;
  /** The times its box was asked for (Comment on the page's tools, with no words chosen): each time it takes the keyboard. */
  boxAsked?: number;
  /** Switches its discussion on or off, where whoever reads it may change the page: the switch its Details have, here too. */
  onDiscussion?: (on: boolean) => void;
}

/**
 * A page's discussion switched on or off: in its Details, and in Comments where its discussion is off. `named` says
 * Discussion beside it, where no Details line names it.
 */
export function DiscussionSwitch({ on, mayChange, onSwitch, named = false }: { on: boolean; mayChange: boolean; onSwitch: (on: boolean) => void; named?: boolean }) {
  return (
    <label class="discussion-switch" title={on ? 'Replies, an answer, a status and followers are on' : 'Switch it on for replies, an answer, a status and followers'}>
      <input type="checkbox" role="switch" class="switch" aria-label="Discussion" checked={on} disabled={!mayChange} onChange={(event) => onSwitch(event.currentTarget.checked)} />
      <span>{named ? `Discussion ${on ? 'on' : 'off'}` : on ? 'On' : 'Off'}</span>
    </label>
  );
}

/** How many replies there are, in words. */
export const repliesSaid = (count: number): string => (count === 1 ? '1 reply' : `${count} replies`);

export function Talk(props: Props) {
  const { topic, mayChange } = props;
  // A page whose discussion is off keeps what was said on its words, and nothing said of it as a whole is drawn or taken.
  const quiet = topic.discussion === false;
  // Switched on here, the switch stays where it was pressed until the tab is left, so that it may be switched off again.
  const [switched, setSwitched] = useState(false);
  const switchable = props.onDiscussion !== undefined && mayChange;
  const onSwitch = (on: boolean) => {
    setSwitched(true);
    props.onDiscussion?.(on);
  };
  const replies = quiet ? onWordsOnly(props.replies) : props.replies;
  // What answered it is drawn while it stands answered: one opened again or closed since keeps the reply named, and says nothing of it.
  const answered = topic.status === 'answered' ? topic.answer : null;
  const answer = answerOf(replies, answered);
  // What was said on a few words of its article quotes them: pressed, the page is brought to them (`topicwords.tsx`).
  const blocks = useMemo(() => blocksOfMarkdown(topic.body), [topic.body]);
  const summed = useMemo(() => blocksOfMarkdown(topic.summaryWhole), [topic.summaryWhole]);
  // Words of an article the page links to, read beside it (card 1272): there while the page says its link, and opened beside it.
  const article = (anchor: { part?: string }) => articleOf([topic.body, topic.summaryWhole], anchor.part ?? '');
  const words: OnWordsSaid = {
    // A summary's words are looked for in it; any other part's (References, a table, a box) are written in the article.
    found: (anchor) => (isArticlePart(anchor.part) ? article(anchor) !== null : found(anchor, anchor.part === 'summary' ? summed : blocks) !== null),
    resolved: resolvedChains(replies),
    to: (anchor) => {
      const url = isArticlePart(anchor.part) ? article(anchor) : null;
      if (url) openBeside(url, topic.id);
      else toWords(topic.id, anchor);
    },
    about: (anchor) => aboutOf(anchor, 120),
  };
  const parts = (
    <>
      {answer && (
        <section class="topic-answer" aria-label="What answered it">
          <h2 class="topic-part-label">Answered by {answer.who || answer.by}</h2>
          <div class="topic-answer-words">
            <Prose text={answer.body} attached={topic.id} />
          </div>
          <time class="faint" dateTime={new Date(answer.at).toISOString()}>
            {when(answer.at)}
          </time>
        </section>
      )}
      {props.between}
      <section class="topic-replies-part" aria-label="Replies">
        <h2 class="topic-part-label">{repliesSaid(replies.filter((reply) => !reply.deleted).length)}</h2>
        {quiet && (
          <div class="topic-discussion-off" role="note">
            <p class="faint">{switchable ? 'Its discussion is off: comments on its words are here. Switch it on for replies to the page as a whole.' : 'Its discussion is off: comments on its words are here, and it takes no reply as a whole.'}</p>
            {switchable && <DiscussionSwitch on={false} mayChange onSwitch={onSwitch} named />}
          </div>
        )}
        {!quiet && switchable && switched && (
          <div class="topic-discussion-on">
            <DiscussionSwitch on mayChange onSwitch={onSwitch} named />
          </div>
        )}
        {mayChange && !quiet && <ReplyBox topic={topic.id} parent={null} label="Reply to the page" onDone={props.onChanged} asked={props.boxAsked} />}
        <Replies topic={topic.id} replies={replies} answer={answered} asked={props.asked} mayReply={mayChange} mayMark={mayChange && mayAnswer(topic.status)} onChanged={props.onChanged} words={words} />
      </section>
    </>
  );
  if (!props.paned) return parts;
  return (
    <div class="topic-talk topic-parts" role="tabpanel" id={`topic-comments-${topic.id}`} aria-labelledby={`topic-pane-comments-${topic.id}`}>
      {parts}
    </div>
  );
}
