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
// page (its question and id, `decide.ts`), and with its words alone (a message)
// it is its choices and nothing to press.

import { useEffect, useRef, useState } from 'preact/hooks';
import { drawnOf } from '../decide.ts';
import type { Decide } from '../decide.ts';
import { byAgent, decide, didOf, mayNotReply, notTheirs, pageDecided, readDecided } from '../decided.ts';
import type { Decided } from '../decided.ts';
import { ago } from '../util.ts';

export function DecideBlock({ text, record }: { text: string; record: string | null }) {
  const { block, placed } = drawnOf(text);
  const page = placed ? record : null;
  useEffect(() => {
    if (page) void readDecided(page);
  }, [page]);
  const kept = page ? (pageDecided.value[page] ?? []).find((one) => one.block === block.id) : undefined;
  return <Drawn block={block} page={page} kept={kept ?? null} />;
}

function Drawn({ block, page, kept }: { block: Decide; page: string | null; kept: Decided | null }) {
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
  const why = page ? notTheirs(block.who) : null;
  const can = page !== null && !block.wrong && !why && !busy;
  // A comment with no choice is no answer: an agent a block for people asks replies under it (card 1290).
  const replies = page !== null && !block.wrong && !mayNotReply();
  const chosen = kept?.answer?.choice ?? null;
  const send = async (asked: { choice?: string; comment?: string }) => {
    if (!page) return;
    setBusy(true);
    setFailed(null);
    try {
      await decide(page, block.id, asked);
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
    <div class="decide" data-block={block.id} data-chosen={chosen ?? ''} role="group" aria-label={called}>
      <div class="decide-row">
        <div class="pills decide-choices" role="radiogroup" aria-label={called}>
          {block.choices.map((choice) => (
            <button
              type="button"
              key={choice}
              role="radio"
              aria-checked={choice === chosen}
              disabled={!can}
              onClick={() => {
                if (choice !== chosen) void send({ choice });
              }}
            >
              {choice}
            </button>
          ))}
        </div>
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
      {why && page ? <p class="faint decide-why">{why}</p> : null}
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
