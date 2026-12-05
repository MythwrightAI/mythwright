// A topic's talk: the reply that answered it, while it stands answered,
// drawn first so that it is the first thing read; then its replies as a
// tree under a box that begins a new chain (`replies.tsx`). Where the topic
// is an article it is Comments in its page's drawer (`topicdrawer.tsx`), and
// on a thread it is the page under its head and summary, with the pages
// under it (`between`) after what answered it.

import type { ComponentChildren } from 'preact';
import { useMemo } from 'preact/hooks';
import { aboutOf, blocksOfMarkdown, found } from '../anchors.ts';
import { answerOf, onWordsOnly, resolvedChains } from '../replies.ts';
import type { Reply } from '../replies.ts';
import { mayAnswer } from '../topicpage.ts';
import type { TopicWhole } from '../topicpage.ts';
import { Prose } from '../ui.tsx';
import { when } from '../util.ts';
import { Replies, ReplyBox } from './replies.tsx';
import type { OnWordsSaid } from './replies.tsx';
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
}

/** How many replies there are, in words. */
export const repliesSaid = (count: number): string => (count === 1 ? '1 reply' : `${count} replies`);

export function Talk(props: Props) {
  const { topic, mayChange } = props;
  // A page whose discussion is off keeps what was said on its words, and nothing said of it as a whole is drawn or taken.
  const quiet = topic.discussion === false;
  const replies = quiet ? onWordsOnly(props.replies) : props.replies;
  // What answered it is drawn while it stands answered: one opened again or closed since keeps the reply named, and says nothing of it.
  const answered = topic.status === 'answered' ? topic.answer : null;
  const answer = answerOf(replies, answered);
  // What was said on a few words of its article quotes them: pressed, the page is brought to them (`topicwords.tsx`).
  const blocks = useMemo(() => blocksOfMarkdown(topic.body), [topic.body]);
  const summed = useMemo(() => blocksOfMarkdown(topic.summaryWhole), [topic.summaryWhole]);
  const words: OnWordsSaid = {
    // A summary's words are looked for in it; any other part's (References, a table, a box) are written in the article.
    found: (anchor) => found(anchor, anchor.part === 'summary' ? summed : blocks) !== null,
    resolved: resolvedChains(replies),
    to: (anchor) => toWords(topic.id, anchor),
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
          <p class="faint topic-discussion-off" role="note">
            Its discussion is off: comments on its words are here, and it takes no reply as a whole until the discussion is switched on in Details.
          </p>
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
