// The line that says who is writing in a channel or a thread of it: in a
// channel and a thread the next line of what is said, under its last message
// (`log`, card 1176), and under a card's box on the card.
//
// Words that small, in the quietest colour there is, came and went unseen.
// So while somebody is writing three dots swell in turn before the words,
// and the words are a shade stronger. The line's room is there whether or
// not anybody is writing and the dots are drawn inside it, so nothing else
// moves as it comes and goes; whoever asked for less movement is shown
// the dots still.

import { typingLine } from '../typing.ts';

export function Typing({ names, log }: { names: string[]; log?: boolean }) {
  const says = typingLine(names);
  return (
    <div class={log ? 'typing-line typing-log' : 'typing-line'} aria-live="polite">
      {says && (
        // Said by the words; the dots are for the eye.
        <span class="typing-dots" aria-hidden="true">
          <i />
          <i />
          <i />
        </span>
      )}
      {says}
    </div>
  );
}
