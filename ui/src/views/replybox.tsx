// The box a reply to a comment on a record is written in, opened by Reply
// under the comment's thread: what is written is a reply to the comment the
// thread begins with (`threads.ts`), named people are told as by any comment,
// and on a card an agent named there, or following the card, answers in the
// thread. What is being written is kept until it is sent or let go, as the
// record's own box keeps it; Ctrl and Enter send it, Escape puts the box away.

import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { draftOf, keepDraft } from '../store.ts';
import { commentsOnWay } from '../onway.ts';
import { wordsBack } from '../sending.ts';
import { Refused, useSender } from './sendingbox.tsx';
import { replyCalled } from '../threads.ts';
import { TagBox } from './tagbox.tsx';

/** Where replies are written: the record, who is offered as `@` is typed (`tagbox.tsx`), and what to do once one is said. */
export interface Replying {
  record: string;
  among: 'record' | 'card';
  onSaid?: () => void;
}

export function ReplyBox({ reply, parent, who, onDone }: { reply: Replying; parent: number; who: string; onDone: () => void }) {
  const kept = `reply:${reply.record}:${parent}`;
  const [words, setWords] = useState(draftOf(kept)?.text ?? '');
  const drawn = useRef<HTMLDivElement>(null);
  useEffect(() => drawn.current?.querySelector('textarea')?.focus(), []);
  const write = (text: string) => {
    setWords(text);
    keepDraft(kept, text.trim() ? { text, base: '' } : null);
  };
  // Drawn under the thread at once, faint, the box emptied and kept open until it is kept; refused, its words back in it
  // and what the daemon said under it (`onway.ts`).
  const sender = useSender(commentsOnWay);
  const send = async () => {
    const said = words.trim();
    if (!said || sender.busy) return;
    write('');
    const back = (body: string) => write(wordsBack(body, draftOf(kept)?.text ?? ''));
    if (await sender.send({ place: reply.record, parent, body: said }, () => api.say(reply.record, said, false, undefined, parent).then(() => null), back)) {
      onDone();
      reply.onSaid?.();
    }
  };
  const placeholder = reply.among === 'card' ? 'Reply. Name somebody with @ and they are told; name an agent and it answers in this thread.' : 'Reply. Name somebody with @ and they are told in their inbox.';
  return (
    <div class="reply-say" ref={drawn}>
      <TagBox
        among={reply.among}
        rows={2}
        value={words}
        label={replyCalled(who)}
        placeholder={placeholder}
        onInput={write}
        onKeyDown={(event) => {
          if (event.key === 'Escape') {
            // The box's alone: the drawer it is in stays.
            event.preventDefault();
            event.stopPropagation();
            onDone();
          } else if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
            event.preventDefault();
            void send();
          }
        }}
      />
      <div class="row">
        <span class="grow" />
        <button type="button" class="ghost" onClick={onDone}>
          Cancel
        </button>
        <button type="button" class="reply-send" disabled={!words.trim() || sender.busy} aria-busy={sender.busy || undefined} onClick={() => void send()}>
          {sender.busy ? 'Replying…' : 'Reply'}
        </button>
      </div>
      <Refused failed={sender.failed} />
    </div>
  );
}
