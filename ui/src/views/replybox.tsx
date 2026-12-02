// The box a reply to a comment on a record is written in, opened by Reply
// under the comment's thread: what is written is a reply to the comment the
// thread begins with (`threads.ts`), named people are told as by any comment,
// and on a card an agent named there, or following the card, answers in the
// thread. What is being written is kept until it is sent or let go, as the
// record's own box keeps it; Ctrl and Enter send it, Escape puts the box away.

import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { attempt, draftOf, keepDraft } from '../store.ts';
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
  const send = async () => {
    const said = words.trim();
    if (!said) return;
    if (await attempt(() => api.say(reply.record, said, false, undefined, parent))) {
      write('');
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
        <button type="button" class="reply-send" disabled={!words.trim()} onClick={() => void send()}>
          Reply
        </button>
      </div>
    </div>
  );
}
