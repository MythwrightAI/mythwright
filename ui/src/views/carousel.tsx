// Files looked at one at a time over the window, and stepped through (card 994; the owner, 2026-12-06: "see
// attachments in a modal with carousel features to swipe through the images"): what is attached to a card or a row,
// opened from its Attachments tab, and the pictures of a comment or a page. The one shown is as large as the window
// lets it be, with its name, where it is among them ("2 of 5") and Save over it; the one before and the next are a
// button at either side, the arrow keys, a swipe on a touch screen or a trackpad, or a strip of small ones at the foot. Escape, Close or a press beside it
// closes it, and the keyboard goes back to what opened it (`Modal`). A file that is no picture is shown as a file
// attached to a message is peeked at (`PeekBody`): a log or a text read in place, only as far as `TEXT_MOST`; a Markdown
// file Formatted or as its Source, chosen in the head (`MdWays`, card 1207), a link in it to another of them showing that one.
// What is worked out (kinds, steps, keys) is `ui/src/carousel.ts`, with its cases.

import { createPortal } from 'preact';
import { useLayoutEffect, useRef } from 'preact/hooks';
import { api } from '../api.ts';
import { keyed, placeSaid, STILL, stepped, swiped, viewedAs, wheeled } from '../carousel.ts';
import type { Scrolled, Viewed } from '../carousel.ts';
import { kindOf } from '../filekind.ts';
import { sizeSaid } from '../recordfiles.ts';
import { typingIn } from '../keyed.ts';
import { still } from '../tabheld.ts';
import { Modal } from '../ui.tsx';
import { classes } from '../util.ts';
import { MdWays, PeekBody } from './peek.tsx';

/** A small likeness of `one`: the picture drawn small, or the word for its kind. */
export function Thumb({ one }: { one: Viewed }) {
  return viewedAs(one) === 'picture' ? (
    <img class="carousel-thumb-picture" src={api.attachmentUrl(one.id)} alt="" loading="lazy" decoding="async" draggable={false} />
  ) : (
    <span class="carousel-thumb-kind" aria-hidden="true">
      {kindOf(one.name, one.media)}
    </span>
  );
}

/**
 * `items[at]` over the window, the others a step away. `onAt` is told which to show next; `onClose`, that it is
 * closed. On the page's body: what opens it may lie in a layer of its own (the drawer), under the panels.
 */
export function Carousel({ items, at, onAt, onClose }: { items: Viewed[]; at: number; onAt: (at: number) => void; onClose: () => void }) {
  const now = Math.min(Math.max(at, 0), items.length - 1);
  const one = items[now];
  const many = items.length > 1;
  const strip = useRef<HTMLDivElement>(null);
  const stage = useRef<HTMLDivElement>(null);
  // Where a finger (or a pen) came down, until it is lifted; and what a trackpad has scrolled sideways of late.
  const down = useRef<{ id: number; x: number; y: number } | null>(null);
  const scrolled = useRef<Scrolled>(STILL);
  // Heard from as soon as it is drawn: a key pressed the moment it shows is its own. What lies over the page answers
  // its own keys (`keyed.ts`), so the page under it hears none of these.
  useLayoutEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (typingIn(event.target)) return;
      const to = keyed(event, now, items.length);
      if (to === null) return;
      event.preventDefault();
      onAt(to);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [now, items.length, onAt]);
  // The one shown is in sight in the strip, however long it is.
  useLayoutEffect(() => {
    strip.current?.querySelector('[aria-current="true"]')?.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: still() ? 'auto' : 'smooth' });
  }, [now]);
  // What had the keyboard may have gone with the one shown before (a Markdown file's Formatted and Source): the keyboard
  // stays in the viewer, where Escape closes the viewer and nothing under it (`drawer.close`).
  useLayoutEffect(() => {
    const at = document.activeElement;
    if (!at || at === document.body) stage.current?.focus({ preventScroll: true });
  }, [one?.id]);
  if (!one) return null;
  const as = viewedAs(one);
  const step = (by: 1 | -1) => onAt(stepped(now, by, items.length));
  // A text scrolls both ways under a finger and a trackpad: there they are its, and the buttons and keys step.
  const swipes = many && as !== 'text' && as !== 'table' && as !== 'pdf';
  return createPortal(
    <Modal wide class="carousel" onClose={onClose}>
      <div class="carousel-head">
        <strong class="truncate carousel-name" title={one.name}>
          {one.name}
        </strong>
        {many && <span class="carousel-place">{placeSaid(now, items.length)}</span>}
        <span class="faint carousel-size">
          {kindOf(one.name, one.media)} · {sizeSaid(one.size)}
        </span>
        <MdWays one={one} />
        <span class="grow" />
        <a class="carousel-save" href={api.attachmentUrl(one.id)} download={one.name} title={`Save ${one.name}`}>
          Save
        </a>
        <button type="button" class="ghost carousel-close" title="Close (Esc)" onClick={onClose}>
          Close
        </button>
      </div>
      <div
        ref={stage}
        tabIndex={-1}
        class={classes('carousel-stage', `carousel-shows-${as}`)}
        // A press beside what is shown is a press outside it.
        onClick={(event) => event.target === event.currentTarget && onClose()}
        onPointerDown={(event) => {
          if (swipes && event.pointerType !== 'mouse' && event.isPrimary) down.current = { id: event.pointerId, x: event.clientX, y: event.clientY };
        }}
        onPointerUp={(event) => {
          const from = down.current;
          down.current = null;
          if (!from || from.id !== event.pointerId) return;
          const by = swiped(event.clientX - from.x, event.clientY - from.y);
          if (by) step(by);
        }}
        onPointerCancel={() => (down.current = null)}
        onWheel={(event) => {
          // Pinched (a wheel with Ctrl held) is the browser's zoom.
          if (!swipes || event.ctrlKey) return;
          const heard = wheeled(scrolled.current, event.deltaX, event.deltaY, event.timeStamp);
          scrolled.current = heard.now;
          if (Math.abs(event.deltaX) > Math.abs(event.deltaY)) event.preventDefault();
          if (heard.step) step(heard.step);
        }}
      >
        {as === 'picture' ? (
          <img key={one.id} class="carousel-picture" src={api.attachmentUrl(one.id)} alt={one.name} draggable={false} />
        ) : as === 'video' ? (
          <video key={one.id} class="carousel-video" src={api.attachmentUrl(one.id)} controls preload="metadata" />
        ) : as === 'sound' ? (
          <audio key={one.id} class="carousel-sound" src={api.attachmentUrl(one.id)} controls preload="metadata" />
        ) : (
          <div key={one.id} class="carousel-file">
            <PeekBody
              one={one}
              beside={items}
              onOpen={(id) => {
                const to = items.findIndex((each) => each.id === id);
                if (to >= 0) onAt(to);
              }}
            />
          </div>
        )}
        {many && (
          <>
            <button type="button" class="carousel-step carousel-back" aria-label="Previous" title="The one before (←)" onClick={() => step(-1)}>
              ‹
            </button>
            <button type="button" class="carousel-step carousel-on" aria-label="Next" title="The next (→)" onClick={() => step(1)}>
              ›
            </button>
          </>
        )}
      </div>
      {many && (
        <div class="carousel-strip" ref={strip} role="group" aria-label="All of them">
          {items.map((each, nth) => (
            <button
              key={each.id}
              type="button"
              class="carousel-thumb"
              aria-current={nth === now ? 'true' : undefined}
              aria-label={`${each.name}, ${placeSaid(nth, items.length)}`}
              title={each.name}
              onClick={() => onAt(nth)}
            >
              <Thumb one={each} />
            </button>
          ))}
        </div>
      )}
    </Modal>,
    document.body,
  );
}
