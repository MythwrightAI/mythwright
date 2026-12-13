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
// every press an answer of the ones pressed; the last is not taken off.

import { useContext, useEffect, useRef, useState } from 'preact/hooks';
import { drawnOf } from '../decide.ts';
import type { Decide } from '../decide.ts';
import { byAgent, chosenOf, decide, didOf, mayNotReply, notTheirs, pageDecided, readDecided } from '../decided.ts';
import type { Asked, Decided, Where } from '../decided.ts';
import { AskedIn, answerMessage } from '../msgdecided.ts';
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
  return (
    <div class="decide" data-block={block.id} data-chosen={chosen.join(' | ')} data-many={many ? 'yes' : undefined} role="group" aria-label={called}>
      <div class="decide-row">
        <div class="pills decide-choices" role={many ? 'group' : 'radiogroup'} aria-label={called}>
          {block.choices.map((choice) => {
            const on = chosen.includes(choice);
            // Of several, each press is an answer of those pressed now; the last pressed is not taken off.
            const last = many && on && chosen.length === 1;
            return (
              <button
                type="button"
                key={choice}
                role={many ? 'checkbox' : 'radio'}
                aria-checked={on}
                disabled={!can || last}
                title={last ? 'Choose another before taking this one off.' : undefined}
                onClick={() => {
                  if (!many) {
                    if (!on) void send({ choice });
                    return;
                  }
                  const now = on ? chosen.filter((one) => one !== choice) : block.choices.filter((one) => one === choice || chosen.includes(one));
                  if (now.length) void send({ choice: now });
                }}
              >
                {choice}
              </button>
            );
          })}
        </div>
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
