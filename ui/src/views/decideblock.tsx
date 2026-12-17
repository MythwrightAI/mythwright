// A page's question answered where it is written (card 1237): a `decide`
// block drawn as its choices, each a button of one segmented control, the one
// chosen marked, who chose it and when said beside it in small words. Comment
// opens a small box under it; each comment is said under the choices with who
// said it and when, an agent's marked as one: an agent a block for people asks
// replies there with a comment and no choice, and never chooses (card 1290). A choice may be changed, and History lists every answer,
// the first first. Everything is reached by Tab and pressed by Enter or Space.
//
// What it answers is kept by the daemon beside the page (`decided.ts`), never
// written into the page: drawn in a page's editor it is the block read in its
// page (its question and id, `decide.ts`). In a channel's message (card 1372)
// it is the block as the daemon read it in the message (`msgdecided.ts`), its
// answers kept beside the message. With its words alone it is its choices and
// nothing to press. A block that says `many` is choices each pressed on and off,
// every press an answer of the ones pressed; the last is not taken off. More
// than four choices (sixteen at most, card 1377) are a grid of two columns, or
// three past eight, each of the first ten pressed by its key (1 to 9, then 0)
// and the arrows moving among them as they are laid out. A block that puts
// its choices under headings (`group:`), or offers more than the factory's
// `decide.find_after`, is drawn as sections with a box to find one
// (`decidelong.tsx`, card 1479).

import { useContext, useEffect, useRef, useState } from 'preact/hooks';
import { drawnOf, gridOf, keyOf, movedTo } from '../decide.ts';
import type { Decide } from '../decide.ts';
import { byAgent, chosenOf, decide, didOf, mayNotReply, notTheirs, pageDecided, readDecided } from '../decided.ts';
import type { Asked, Decided, Where } from '../decided.ts';
import { AskedIn, answerMessage } from '../msgdecided.ts';
import { decideLimits } from '../decidelimits.ts';
import { LongChoices } from './decidelong.tsx';
import { ago } from '../util.ts';

export function DecideBlock({ text, record }: { text: string; record: string | null }) {
  const { block, placed } = drawnOf(text);
  const asked = useContext(AskedIn);
  // In a message, a block read in its place is the message's; else one in a page read in its place is the page's.
  const where: Where | null = !placed ? null : asked ? { message: asked.message, channel: asked.channel } : record ? { page: record } : null;
  const page = where && 'page' in where ? where.page : null;
  useEffect(() => {
    if (page) void readDecided(page);
  }, [page]);
  const kept = !where ? undefined : 'page' in where ? (pageDecided.value[where.page] ?? []).find((one) => one.block === block.id) : asked?.blocks.find((one) => one.block === block.id);
  return <Drawn block={block} where={where} kept={kept ?? null} />;
}

/** Sends an answer of `block` where it is asked: to its page, or to its message. */
async function sent(where: Where, block: string, asked: Asked): Promise<void> {
  if ('page' in where) return decide(where.page, block, asked);
  return answerMessage({ id: where.message, channel: where.channel }, block, asked);
}

function Drawn({ block, where, kept }: { block: Decide; where: Where | null; kept: Decided | null }) {
  const [commenting, setCommenting] = useState(false);
  const [words, setWords] = useState('');
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const [history, setHistory] = useState(false);
  const area = useRef<HTMLTextAreaElement>(null);
  const group = useRef<HTMLDivElement>(null);
  // A choice pressed by its key keeps the keyboard once its answer is sent: its button is disabled meanwhile.
  const again = useRef<number | null>(null);
  useEffect(() => {
    if (busy || again.current === null) return;
    // In a long list the choice is found by its words, wherever its section has drawn it.
    const choice = block.choices[again.current] ?? '';
    const long = group.current?.querySelector<HTMLButtonElement>(`button.decide-choice[data-choice="${CSS.escape(choice)}"]`);
    (long ?? group.current?.querySelectorAll<HTMLButtonElement>(':scope > button')[again.current])?.focus({ preventScroll: true });
    again.current = null;
  }, [busy]);
  // The box takes the keyboard as it opens, and only then.
  useEffect(() => {
    if (commenting) area.current?.focus({ preventScroll: true });
  }, [commenting]);
  const why = where ? notTheirs(block.who, where) : null;
  const can = where !== null && !block.wrong && !why && !busy;
  // A comment with no choice is no answer: an agent a block for people asks replies under it (card 1290).
  const replies = where !== null && !block.wrong && !mayNotReply(where);
  const chosen = chosenOf(kept?.answer);
  const many = block.many === true;
  const send = async (asked: Asked) => {
    if (!where) return;
    setBusy(true);
    setFailed(null);
    try {
      await sent(where, block.id, asked);
      return true;
    } catch (error) {
      setFailed(error instanceof Error ? error.message : String(error));
      return false;
    } finally {
      setBusy(false);
    }
  };
  const comments = (kept?.history ?? []).filter((one) => one.comment);
  const called = block.question || 'Decide';
  // Of several, each press is an answer of those pressed now; the last pressed is not taken off.
  const press = (choice: string) => {
    const on = chosen.includes(choice);
    if (!many) {
      if (!on) void send({ choice });
      return;
    }
    const now = on ? chosen.filter((one) => one !== choice) : block.choices.filter((one) => one === choice || chosen.includes(one));
    if (now.length) void send({ choice: now });
  };
  // More than four choices are a grid (card 1377): two columns up to eight, three past that.
  const grid = gridOf(block.choices.length);
  // Under headings, or past the factory's `decide.find_after`, a long list drawn in sections with a box to find one.
  const finds = block.choices.length > decideLimits.value.find_after;
  const long = finds || (block.groups?.length ?? 0) > 0;
  return (
    <div class="decide" data-block={block.id} data-chosen={chosen.join(' | ')} data-many={many ? 'yes' : undefined} role="group" aria-label={called}>
      <div class="decide-row">
        {long ? (
          <LongChoices
            block={block}
            called={called}
            chosen={chosen}
            many={many}
            can={can}
            finds={finds}
            holder={group}
            press={(choice, by) => {
              if (by === 'key') again.current = block.choices.indexOf(choice);
              press(choice);
            }}
          />
        ) : (
        <div
          class={grid ? 'pills decide-choices decide-grid' : 'pills decide-choices'}
          role={many ? 'group' : 'radiogroup'}
          aria-label={called}
          data-columns={grid ?? undefined}
          style={grid ? { '--decide-columns': String(grid) } : undefined}
          ref={group}
          onKeyDown={
            grid
              ? (event) =>
                  keyed(event, block.choices, (choice) => {
                    again.current = block.choices.indexOf(choice);
                    press(choice);
                  })
              : undefined
          }
        >
          {block.choices.map((choice, nth) => {
            const on = chosen.includes(choice);
            const last = many && on && chosen.length === 1;
            const key = grid ? keyOf(nth) : null;
            return (
              <button
                type="button"
                key={choice}
                role={many ? 'checkbox' : 'radio'}
                aria-checked={on}
                aria-keyshortcuts={key ?? undefined}
                disabled={!can || last}
                title={last ? 'Choose another before taking this one off.' : undefined}
                onClick={() => press(choice)}
              >
                {grid ? (
                  // Past the tenth no key, and its place kept, so that every choice's words stand in one line.
                  <kbd class="decide-key" aria-hidden="true">
                    {key ?? ''}
                  </kbd>
                ) : null}
                <span>{choice}</span>
              </button>
            );
          })}
        </div>
        )}
        {many ? <span class="faint decide-many">One or more</span> : null}
        {replies ? (
          <button type="button" class="link decide-comment-open" aria-expanded={commenting} onClick={() => setCommenting(!commenting)}>
            Comment
          </button>
        ) : null}
        {kept?.answer ? (
          <span class="faint decide-said">
            {kept.answer.who}, {ago(kept.answer.at)}
          </span>
        ) : null}
      </div>
      {block.wrong ? <p class="faint decide-wrong">Not answered as written: {block.wrong}.</p> : null}
      {why && where ? <p class="faint decide-why">{why}</p> : null}
      {failed ? (
        <p class="decide-failed" role="alert">
          {failed}
        </p>
      ) : null}
      {commenting ? (
        <form
          class="decide-comment"
          onSubmit={(event) => {
            event.preventDefault();
            if (!words.trim()) return;
            void send({ comment: words }).then((done) => {
              if (!done) return;
              setWords('');
              setCommenting(false);
            });
          }}
        >
          <textarea
            aria-label="Comment"
            rows={2}
            value={words}
            ref={area}
            onInput={(event) => setWords((event.target as HTMLTextAreaElement).value)}
            onKeyDown={(event) => {
              if (event.key === 'Escape') setCommenting(false);
              if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) (event.currentTarget.form as HTMLFormElement | null)?.requestSubmit();
            }}
          />
          <div class="decide-comment-acts">
            <button type="submit" disabled={busy || !words.trim()}>
              Comment
            </button>
            <button type="button" class="link" onClick={() => setCommenting(false)}>
              Cancel
            </button>
          </div>
        </form>
      ) : null}
      {comments.length ? (
        <ul class="decide-comments">
          {comments.map((one) => (
            <li key={one.nth} data-kind={byAgent(one) ? 'agent' : 'person'}>
              <span class="decide-comment-who">{one.who}</span>
              {byAgent(one) ? <span class="badge plain decide-comment-agent">agent</span> : null} <span class="faint">{ago(one.at)}</span>
              <p>{one.comment}</p>
            </li>
          ))}
        </ul>
      ) : null}
      {kept && kept.history.length > 1 ? (
        <div class="decide-history">
          <button type="button" class="link faint" aria-expanded={history} onClick={() => setHistory(!history)}>
            History ({kept.history.length})
          </button>
          {history ? (
            <ol>
              {kept.history.map((one) => (
                <li key={one.nth}>
                  {one.who} {didOf(one)} <span class="faint">{ago(one.at)}</span>
                </li>
              ))}
            </ol>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}

/** A key pressed in a grid of choices: a number presses its choice, an arrow moves among them as they are laid out. */
function keyed(event: KeyboardEvent, choices: string[], press: (choice: string) => void) {
  const group = event.currentTarget as HTMLElement;
  const buttons = [...group.querySelectorAll<HTMLButtonElement>(':scope > button')];
  if (event.altKey || event.ctrlKey || event.metaKey) return;
  const numbered = /^[0-9]$/.test(event.key) ? (event.key === '0' ? 9 : Number(event.key) - 1) : -1;
  if (numbered >= 0) {
    const button = buttons[numbered];
    if (!button || button.disabled) return;
    event.preventDefault();
    event.stopPropagation();
    button.focus();
    press(choices[numbered]!);
    return;
  }
  const at = buttons.indexOf(document.activeElement as HTMLButtonElement);
  if (at < 0) return;
  // The columns as they are drawn, which a narrow screen may make fewer.
  const columns = Math.max(1, getComputedStyle(group).gridTemplateColumns.split(' ').filter((one) => one.length > 0).length);
  const next = movedTo(event.key, at, buttons.length, columns);
  if (next === null) return;
  event.preventDefault();
  event.stopPropagation();
  buttons[next]?.focus();
}
