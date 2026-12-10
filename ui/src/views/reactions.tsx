// Reactions drawn under a message or a comment (card 1168): each emoji put
// on it with how many put it there, pressed by whoever already did, and
// saying who did where it is pointed at or held; a press puts the reader's
// on or takes it back. Add reaction opens the emoji picker by it
// (`emojipicker.tsx`). What the daemon says of each is what is drawn
// (`reactions.ts`): a message's held messages are changed as it is told,
// and whatever shows a comment reads it again.

import { useRef, useState } from 'preact/hooks';
import type { Reaction } from '../api.ts';
import { changeMessage, mine, reactToComment, reactToMessage, whoReacted } from '../reactions.ts';
import { attempt, me } from '../store.ts';
import { classes } from '../util.ts';
import { EmojiPicker } from './emojipicker.tsx';
import { EmojiShown } from './ownemoji.tsx';
import { signs } from './signs.tsx';

/** A button that opens the emoji picker by itself, `label` what it says; the emoji chosen is handed to `onChoose`. */
export function EmojiButton({ label, onChoose, class: kind, act, tip }: { label: string; onChoose: (emoji: string) => void; class?: string; act?: string; tip?: string }) {
  const opener = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  return (
    <>
      <button
        ref={opener}
        type="button"
        class={classes('ghost icon emoji-open', kind)}
        data-act={act}
        aria-label={label}
        aria-haspopup="dialog"
        aria-expanded={open}
        title={tip ?? label}
        // Before a box it is beside loses the caret, which a click would take: the emoji goes where the caret was.
        onMouseDown={(event) => event.preventDefault()}
        onClick={() => setOpen(!open)}
      >
        {signs.smile()}
      </button>
      {open && (
        <EmojiPicker
          opener={opener}
          label={label}
          onChoose={(emoji) => {
            setOpen(false);
            onChoose(emoji);
          }}
          onClose={() => setOpen(false)}
        />
      )}
    </>
  );
}

/** The reactions on something, and Add reaction after them where there are any; `onToggle` puts the reader's on or takes it back. */
export function Reactions({ reactions, onToggle }: { reactions: readonly Reaction[]; onToggle: (emoji: string, on: boolean) => void }) {
  const actor = me.value?.actor;
  if (reactions.length === 0) return null;
  return (
    <div class="reactions" role="group" aria-label="Reactions">
      {reactions.map((one) => {
        const pressed = mine(one, actor);
        return (
          <button
            key={one.emoji}
            type="button"
            class={classes('reaction', pressed && 'on')}
            aria-pressed={pressed}
            aria-label={`${whoReacted(one, actor)}. ${pressed ? 'Take yours back' : 'React with it too'}`}
            title={whoReacted(one, actor)}
            data-emoji={one.emoji}
            onClick={() => onToggle(one.emoji, !pressed)}
          >
            <span class="reaction-emoji">
              <EmojiShown emoji={one.emoji} />
            </span>
            <span class="reaction-count">{one.by.length}</span>
          </button>
        );
      })}
      <EmojiButton label="Add reaction" class="reaction-add" onChoose={(emoji) => onToggle(emoji, true)} />
    </div>
  );
}

/** Puts the reader's `emoji` on a message or takes it back, drawn at once from what the daemon answers. */
export async function toggleOnMessage(message: { id: string; channel: string }, emoji: string, on: boolean): Promise<void> {
  const done = await attempt(() => reactToMessage(message.id, emoji, on));
  if (done) changeMessage(message.channel, message.id, (said) => ({ ...said, reactions: done.reactions }));
}

/** The reactions under a message. */
export function MessageReactions({ message }: { message: { id: string; channel: string; reactions?: Reaction[] } }) {
  return <Reactions reactions={message.reactions ?? []} onToggle={(emoji, on) => void toggleOnMessage(message, emoji, on)} />;
}

/**
 * The reactions under what was said on a record at `seq`, with Add reaction always where `adds`; `then` is handed its
 * reactions as the daemon answers, for whatever draws the comment before it reads it again.
 */
export function CommentReactions({ record, seq, reactions, adds = false, then }: { record: string; seq: number; reactions?: Reaction[] | null; adds?: boolean; then?: (now: Reaction[]) => void }) {
  const toggle = async (emoji: string, on: boolean) => {
    const done = await attempt(() => reactToComment(record, seq, emoji, on));
    if (done) then?.(done.reactions);
  };
  const all = reactions ?? [];
  if (all.length === 0 && adds)
    return (
      <div class="reactions none">
        <EmojiButton label="Add reaction" class="reaction-add" onChoose={(emoji) => void toggle(emoji, true)} />
      </div>
    );
  return <Reactions reactions={all} onToggle={(emoji, on) => void toggle(emoji, on)} />;
}
