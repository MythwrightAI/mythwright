// The frames a page's visuals and simulations play in, as the keys reach
// them (`simproto.ts` is the protocol, and its pure part). A frame is held
// by an element of the page: the drawer's stage (`.visual-stage`) or a page
// drawn among a page's words (`.live-among`). What each frame last said of
// itself is kept by its holder, which is marked with the tongue it speaks
// (`data-sim`), so that a page that follows neither is left alone: no key
// tells it anything, and every key goes on to whatever else hears it.
//
// The stops `]v` and `[v` go between are those holders, and the play marks
// beside passages that have a visual, in the order they stand on the page.

import { signal } from '@preact/signals';
import { heardFrom, helloOf, scrubbed, SCRUB, speedFor, stopAfter, toldAs } from './simproto.ts';
import type { Heard, SimDo } from './simproto.ts';
import { meta } from './store.ts';
import { SHOWN_VIEW } from './away.ts';

/** The word the protocol's messages are known by: the product's id, as the daemon says it. */
const key = (): string => meta.value?.id ?? '';

/** What holds a frame that is played by keys. */
export const HOLDERS = '.visual-stage, .live-among';
/** What `]v` and `[v` stop at. */
const STOPS = '.live-among, .visual-mark';

const heard = new WeakMap<Element, Heard>();
/** Counted up whenever a frame says anything, so that what draws a state draws it again. */
export const simHeard = signal(0);

/** What the frame `holder` holds last said of itself; nothing where it said nothing it follows. */
export function heardAt(holder: Element | null): Heard | null {
  return holder ? (heard.get(holder) ?? null) : null;
}

function frameOf(holder: Element): HTMLIFrameElement | null {
  return holder.querySelector('iframe');
}

function listen(): void {
  window.addEventListener('message', (event) => {
    const said = heardFrom(event.data, key());
    if (!said || !event.source) return;
    for (const frame of document.querySelectorAll<HTMLIFrameElement>('iframe')) {
      if (frame.contentWindow !== event.source) continue;
      const holder = frame.closest(HOLDERS);
      if (!holder) return;
      heard.set(holder, said);
      holder.setAttribute('data-sim', said.dialect);
      simHeard.value++;
      return;
    }
  });
}
if (typeof window !== 'undefined') listen();

/** Asks a frame just drawn whether it follows the protocol: one that does answers with its state. */
export function hello(frame: HTMLIFrameElement): void {
  if (key()) frame.contentWindow?.postMessage(helloOf(key()), '*');
}

/** Tells the frame `holder` holds to do `what`, in the tongue it speaks: whether it could be told. */
export function tellSim(holder: Element | null, what: SimDo, value?: number): boolean {
  const said = heardAt(holder);
  const frame = holder && frameOf(holder);
  if (!said || !frame?.contentWindow) return false;
  const message = toldAs(key(), said.dialect, what, said.state, value);
  if (!message) return false;
  frame.contentWindow.postMessage(message, '*');
  return true;
}

/** Scrubs the frame `holder` holds by `by` of the whole: whether it says how far through it is, and could be told. */
export function scrubSim(holder: Element | null, by: number): boolean {
  const said = heardAt(holder);
  const to = said && scrubbed(said.state, by);
  if (to === null || to === undefined || !tellSim(holder, 'seek', to)) return false;
  // Where it was told to go is where the next press goes on from, before it says so: a key held scrubs on.
  heard.set(holder!, { ...said!, state: { ...said!.state, at: to } });
  return true;
}

/** Tells the frame `holder` holds to play at its slowest, middle or fastest speed (1, 2 or 3). */
export function speedSim(holder: Element | null, level: number): boolean {
  const said = heardAt(holder);
  return Boolean(said) && tellSim(holder, 'speed', speedFor(said!.state, level));
}

export { SCRUB };

/** The holder a command acts on: the one the keyboard is in, or else the drawer's stage where it shows. */
export function holderAt(element: Element | null): Element | null {
  return element?.closest(HOLDERS) ?? document.querySelector('.visual-pane .visual-stage');
}

/** The stop the keyboard left for the drawer's stage, which Escape gives it back to. */
let cameFrom: WeakRef<HTMLElement> | null = null;
/**
 * The visual whose stage in the drawer is to take the keyboard as it is drawn: one opened by keys. By its id, since
 * the drawer may first draw the visual it showed before (or the page's last), and that stage is not the one asked for.
 */
let stageWanted: string | null = null;

/** The stops of the page in the pane that has the keyboard, in the order they stand, none in the drawer. */
function stopsOf(element: Element | null): HTMLElement[] {
  const pane = element?.closest('.view') ?? document.querySelector('.view[data-focused="true"]') ?? document.querySelector(SHOWN_VIEW);
  return pane ? [...pane.querySelectorAll<HTMLElement>(STOPS)].filter((one) => !one.closest('.drawer')) : [];
}

/** The keyboard to the next stop of the page (`step` 1) or the one before: whether there was one. */
export function goStop(element: Element | null, step: 1 | -1): boolean {
  const stops = stopsOf(element);
  const here = element?.closest(STOPS) ?? cameFrom?.deref() ?? null;
  const at = here ? stops.indexOf(here as HTMLElement) : -1;
  // From where the page is read, where none has the keyboard: the first that stands below the top of what is shown.
  const top = stops[0]?.closest('.view')?.getBoundingClientRect().top ?? 0;
  const below = stops.findIndex((one) => one.getBoundingClientRect().bottom > top);
  const next = stopAfter(stops.length, at < 0 ? null : at, step, below < 0 ? stops.length : below);
  const stop = next === null ? null : stops[next]!;
  if (!stop) return false;
  // Gone on before the drawer showed what was opened: its stage, drawn later, does not take the keyboard back.
  stageWanted = null;
  stop.focus({ preventScroll: true });
  stop.scrollIntoView({ block: 'center' });
  cameFrom = new WeakRef(stop);
  return true;
}

/** What a stop opens: told by its event, which the page whose visual it is hears (`topicvisual.tsx`). */
export const OPEN_VISUAL = 'visual-open';

/**
 * Opens the stop the keyboard is on: one of the page's visuals in the drawer's Visual, its stage given the keyboard;
 * else a page drawn among its words gives its frame the keyboard, to answer its own keys. Whether it did.
 */
export function openStop(element: Element | null): boolean {
  const stop = element?.closest<HTMLElement>(STOPS);
  if (!stop) return false;
  // `shown` is said by the page that has the visual: its id, which the drawer's pane is marked with.
  const detail = { page: stop.getAttribute('data-page') ?? '', visual: stop.getAttribute('data-visual') ?? '', shown: '' };
  // A mark is in the editor's words: let go of first, so that the page drawn again beside the drawer gives the
  // keyboard back to no editor in place of the stage.
  if (stop.matches('.visual-mark')) stop.blur();
  window.dispatchEvent(new CustomEvent(OPEN_VISUAL, { detail }));
  if (detail.shown) {
    const asked = detail.shown;
    cameFrom = new WeakRef(stop);
    // Taken by its stage as it is drawn; where it showed already, it is given the keyboard once the drawer is drawn.
    // Never another visual's stage: the drawer is drawn from what its page said last, which may be the one before,
    // and that stage, given the keyboard, is taken away as the page's word comes, and the keyboard with it.
    stageWanted = asked;
    requestAnimationFrame(() =>
      requestAnimationFrame(() => {
        const stage = document.querySelector<HTMLElement>(`.visual-pane[data-visual="${CSS.escape(asked)}"] .visual-stage`);
        if (stageWanted !== asked || !stage) return;
        stage.focus();
        stageWanted = null;
      }),
    );
    return true;
  }
  const frame = frameOf(stop);
  if (!frame) return false;
  frame.focus();
  return true;
}

/** Whether the drawer's stage of the visual `id` is to take the keyboard as it is drawn, once. */
export function takeStageWanted(id: string): boolean {
  if (stageWanted !== id) return false;
  stageWanted = null;
  return true;
}

/** Back to the page from the drawer's stage: the keyboard to the stop it came from. Whether there was one. */
export function leaveStage(element: Element | null): boolean {
  if (!element?.closest('.visual-stage')) return false;
  const back = cameFrom?.deref();
  if (!back?.isConnected) return false;
  back.focus({ preventScroll: true });
  back.scrollIntoView({ block: 'center' });
  return true;
}

/** The holder full screen, or back from it. */
export function fullSim(holder: Element | null): boolean {
  if (!holder) return false;
  if (document.fullscreenElement) void document.exitFullscreen().catch(() => {});
  else void (holder as HTMLElement).requestFullscreen?.()?.catch(() => {});
  return true;
}
