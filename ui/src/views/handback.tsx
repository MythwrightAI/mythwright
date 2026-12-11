// A card's hand-backs, each one line among its things as something attached to it is, read over the window in a
// space of their own (card 1038; the owner, 2026-12-06, of a hand-back drawn whole at the top of Details: "it should
// just be an attachment ... that I can read in its own space"). The line says who handed it back, the first thing it
// says it did and when; pressed, or Enter on it, it opens over the window as an attachment opens (`carousel.tsx`,
// whose look and keys it shares): its pictures first, then each part under its name, the others a step away by the
// buttons at its sides, the arrow keys or the strip at its foot, latest first. Escape, Close or a press beside it
// closes it and gives the keyboard back to its line (`Modal`); on a phone it has the whole screen. What is worked out
// (which lines, the gist, whose pictures) is `ui/src/worked.ts`, with its cases.

import { createPortal } from 'preact';
import { useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import type { HistoryLine } from '../api.ts';
import { keyed, placeSaid, stepped } from '../carousel.ts';
import { typingIn } from '../keyed.ts';
import { shownAs } from '../recordfiles.ts';
import type { Attached } from '../recordfiles.ts';
import { still } from '../tabheld.ts';
import { Modal, Prose } from '../ui.tsx';
import { ago, when } from '../util.ts';
import { PARTS, gistOf, handedBackAll, partsOf, picturesOf } from '../worked.ts';
import { fileOf, useAttached } from './recordfiles.tsx';

/** Who handed it back, as its line and its view are named. */
const nameOf = (line: HistoryLine) => `Handed back by ${line.who}`;
const wordsOf = (line: HistoryLine) => String(line.data?.body ?? '');

/** Each of the card's hand-backs as one line, the latest first; opened, it is read over the window. Nothing where there is none. */
export function HandedBack({ card, lines }: { card: string; lines: HistoryLine[] | null }) {
  const all = useMemo(() => (lines ? handedBackAll(lines) : []), [lines]);
  const [attached] = useAttached(card);
  // Which is open, by its place in the history: it stays the one shown as others come.
  const [open, setOpen] = useState<number | null>(null);
  if (all.length === 0) return null;
  // The worker's own pictures: a screenshot of what was made, which is read before the words where the work is something seen.
  const pictures = (attached ?? []).filter((one) => shownAs(one.media) === 'picture');
  const at = all.findIndex((one) => one.seq === open);
  return (
    <section class="card-handback" aria-label="Handed back">
      {all.map((line, nth) => {
        const name = nameOf(line);
        const [first] = picturesOf(all, nth, pictures);
        const gist = gistOf(wordsOf(line));
        return (
          <div key={line.seq} class="record-file card-handback-line" data-seq={line.seq}>
            <button type="button" class="record-file-thumb" aria-label={`Open ${name}, ${ago(line.ts)}`} title={`Read what ${line.who} handed back`} onClick={() => setOpen(line.seq)}>
              {first ? (
                <img class="carousel-thumb-picture" src={fileOf(first.id)} alt="" loading="lazy" decoding="async" draggable={false} />
              ) : (
                <span class="carousel-thumb-kind" aria-hidden="true">
                  Notes
                </span>
              )}
            </button>
            <div class="record-file-text">
              <button type="button" class="link record-file-name truncate" title={`Read what ${line.who} handed back`} onClick={() => setOpen(line.seq)}>
                {name}
              </button>
              <span class="faint record-file-said card-handback-gist">
                {gist && <span class="card-handback-did">{gist}</span>}
                {gist && <span aria-hidden="true">·</span>}
                <span class="card-handback-when">{ago(line.ts)}</span>
              </span>
            </div>
          </div>
        );
      })}
      {at >= 0 && <HandBackView all={all} pictures={pictures} at={at} onAt={(nth) => setOpen(all[nth]?.seq ?? null)} onClose={() => setOpen(null)} />}
    </section>
  );
}

/** `all[at]` read over the window, the others a step away. On the page's body: the drawer it is opened from lies in a layer of its own. */
function HandBackView({ all, pictures, at, onAt, onClose }: { all: HistoryLine[]; pictures: Attached[]; at: number; onAt: (at: number) => void; onClose: () => void }) {
  const now = Math.min(Math.max(at, 0), all.length - 1);
  const one = all[now]!;
  const many = all.length > 1;
  const strip = useRef<HTMLDivElement>(null);
  const read = useRef<HTMLDivElement>(null);
  // Its keys are its own, as an attachment's viewer's are, heard as soon as it is drawn.
  useLayoutEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (typingIn(event.target)) return;
      const to = keyed(event, now, all.length);
      if (to === null) return;
      event.preventDefault();
      onAt(to);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [now, all.length, onAt]);
  // Each one is read from its top, and the one shown is in sight in the strip.
  useLayoutEffect(() => {
    read.current?.scrollTo({ top: 0 });
    strip.current?.querySelector('[aria-current="true"]')?.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: still() ? 'auto' : 'smooth' });
  }, [now]);
  const name = nameOf(one);
  const words = wordsOf(one);
  const parts = partsOf(words);
  const shown = picturesOf(all, now, pictures);
  return createPortal(
    <Modal wide class="carousel card-handback-view" label={name} onClose={onClose}>
      <div class="carousel-head">
        <strong class="truncate carousel-name" title={name}>
          {name}
        </strong>
        {many && <span class="carousel-place">{placeSaid(now, all.length)}</span>}
        <span class="faint carousel-size" title={when(one.ts)}>
          {ago(one.ts)}
        </span>
        <span class="grow" />
        <button type="button" class="ghost carousel-close" title="Close (Esc)" onClick={onClose}>
          Close
        </button>
      </div>
      <div class="carousel-stage carousel-shows-text" onClick={(event) => event.target === event.currentTarget && onClose()}>
        {/* Reached by Tab, so that the arrows up and down and the page keys scroll it. */}
        <div key={one.seq} ref={read} class="carousel-file card-handback-read" tabIndex={0} role="document" aria-label={name}>
          {shown.length > 0 && (
            <div class="card-handback-pictures">
              {shown.map((picture) => (
                <a key={picture.id} href={fileOf(picture.id)} target="_blank" rel="noopener noreferrer" title={picture.name}>
                  <img src={fileOf(picture.id)} alt={picture.name} loading="lazy" />
                </a>
              ))}
            </div>
          )}
          {parts ? (
            PARTS.map((part, nth) => (
              <section key={part} class="card-handback-part">
                <h3 class="card-handback-named">{part}</h3>
                <Prose text={parts[nth] || 'Nothing said.'} />
              </section>
            ))
          ) : (
            <Prose text={words} />
          )}
        </div>
        {many && (
          <>
            <button type="button" class="carousel-step carousel-back" aria-label="Previous" title="The one before (←)" onClick={() => onAt(stepped(now, -1, all.length))}>
              ‹
            </button>
            <button type="button" class="carousel-step carousel-on" aria-label="Next" title="The next (→)" onClick={() => onAt(stepped(now, 1, all.length))}>
              ›
            </button>
          </>
        )}
      </div>
      {many && (
        <div class="carousel-strip" ref={strip} role="group" aria-label="Every hand-back">
          {all.map((each, nth) => (
            <button
              key={each.seq}
              type="button"
              class="carousel-thumb card-handback-thumb"
              aria-current={nth === now ? 'true' : undefined}
              aria-label={`${nameOf(each)}, ${ago(each.ts)}, ${placeSaid(nth, all.length)}`}
              title={`${nameOf(each)}, ${when(each.ts)}`}
              onClick={() => onAt(nth)}
            >
              <span class="carousel-thumb-kind" aria-hidden="true">
                {ago(each.ts)}
              </span>
            </button>
          ))}
        </div>
      )}
    </Modal>,
    document.body,
  );
}
