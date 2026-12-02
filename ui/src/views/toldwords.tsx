// What a told line says, on its page: drawn as a channel's messages are
// (`Prose`: headings, bold, lists, code and its blocks, links, a file of a
// project a link to it, a card's id the card), with the part that asks
// something of a person set apart in a box of its own, its heading kept
// (`asksIn`), and a way from it to the box that answers on the card where
// the line is about one.

import { asksIn } from '../toldhead.ts';
import { Prose } from '../ui.tsx';

export function ToldWords({ text, onAnswer }: { text: string; onAnswer?: () => void }) {
  const { before, asks, after } = asksIn(text);
  if (!asks) return <Prose text={text} />;
  return (
    <>
      {before && (
        <div class="inbox-words-part">
          <Prose text={before} />
        </div>
      )}
      <section class="inbox-asks" aria-label="What is asked of you">
        <div class="inbox-asks-words">
          <Prose text={asks} />
        </div>
        {onAnswer && (
          <button type="button" class="inbox-asks-answer" onClick={onAnswer}>
            Answer on the card
          </button>
        )}
      </section>
      {after && (
        <div class="inbox-words-part">
          <Prose text={after} />
        </div>
      )}
    </>
  );
}
