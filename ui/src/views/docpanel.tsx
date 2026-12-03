// A document's properties in a panel floating at its page's right (card
// 840), as a label and its value each, changed there as they were under its
// title (`docprops.tsx`). The toggle in the page's head and the command
// `page.properties` show or hide it; whether it is shown is the person's
// own, kept with their account (`properties` of `people::appearance`), so
// it follows them to every document and every browser. Hidden, the text
// starts under the title with nothing between.
//
// Where the page has no room for it beside the text (`BESIDE_FROM`), it is
// not shown as the page opens, whatever is kept: the toggle opens it over
// the text, and Escape, the toggle or its own close put it away, which
// changes nothing kept. The same for any record opened as a document: it is
// drawn wherever a page has properties (a library's document).

import type { RefObject } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { Collection } from '../api.ts';
import { changed } from '../appearance.ts';
import { appearance, keepAppearance } from '../appearancekept.ts';
import { propsOf } from '../docprops.ts';
import { classes } from '../util.ts';
import { DocProps } from './docprops.tsx';
import { boundTo, keysSaid } from './keycaps.tsx';
import { signs } from './signs.tsx';

/** Narrower than this, a page has no room for the panel beside its text: it opens over the text when asked. */
export const BESIDE_FROM = 860;

/** The command that shows or hides it, and the class of the toggle that command presses. */
export const PROPERTIES_COMMAND = 'page.properties';
export const TOGGLE = 'doc-props-toggle';

/** Whether a page's properties are shown, and where: what the toggle and the panel share. */
export interface PropsPanel {
  /** The page has properties to show. */
  has: boolean;
  /** No room beside the text: shown over it, and only when asked. */
  over: boolean;
  shown: boolean;
  toggle: () => void;
  close: () => void;
}

/** The panel of the page `page`, which has properties where `library` declares any. */
export function usePropsPanel(page: RefObject<HTMLElement | null>, library: Collection | null): PropsPanel {
  const has = library !== null && propsOf(library.fields).length > 0;
  const [over, setOver] = useState(false);
  const [opened, setOpened] = useState(false);
  useLayoutEffect(() => {
    const at = page.current;
    if (!has || !at || typeof ResizeObserver === 'undefined') return;
    const measure = () => setOver(at.clientWidth < BESIDE_FROM);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(at);
    return () => observer.disconnect();
  }, [has, page.current]);
  // Opened over the text is for then: the page made wide enough, or narrow again, begins from what is kept.
  useEffect(() => setOpened(false), [over]);
  const kept = appearance.value.properties !== 'hidden';
  const keep = (shown: boolean) => void keepAppearance(changed(appearance.peek(), 'properties', shown ? 'shown' : 'hidden'));
  const shown = has && (over ? opened : kept);
  return {
    has,
    over,
    shown,
    toggle: () => (over ? setOpened(!opened) : keep(!kept)),
    close: () => (over ? setOpened(false) : keep(false)),
  };
}

/** What a command's keys are said as, after what a button does: ` (Alt Shift R)`, or nothing where none are bound. */
function keysAfter(id: string): string {
  const keys = boundTo(id)[0];
  return keys ? ` (${keysSaid(keys.keys)})` : '';
}

/** The toggle in the page's head, pressed while the panel is shown. */
export function PropsToggle({ panel }: { panel: PropsPanel }) {
  if (!panel.has) return null;
  return (
    <button
      type="button"
      class={`ghost icon ${TOGGLE}`}
      aria-pressed={panel.shown}
      aria-label="Properties"
      title={`${panel.shown ? 'Hide' : 'Show'} properties${keysAfter(PROPERTIES_COMMAND)}`}
      onClick={panel.toggle}
    >
      {signs.panelRight()}
    </button>
  );
}

/**
 * The panel, where it is shown: held at the right of the page from the title's line down as the page scrolls (a dock
 * of no height in the page's flow, `docpanel.css`), beside the text, or over it where there is no room.
 */
export function PropsPanelOf({ panel, project, library, record }: { panel: PropsPanel; project: string; library: Collection; record: string }) {
  const own = useRef<HTMLElement>(null);
  // Put away with the keyboard in it, the keyboard goes to the toggle first, before the panel is gone from the page.
  const putAway = () => {
    const at = own.current;
    if (at?.contains(document.activeElement)) at.closest('.topic-page')?.querySelector<HTMLElement>(`.${TOGGLE}`)?.focus({ preventScroll: true });
    panel.close();
  };
  // Over the text: it has the keyboard as it opens, and Escape puts it away.
  useEffect(() => {
    if (!panel.shown || !panel.over) return;
    own.current?.focus({ preventScroll: true });
    const away = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.defaultPrevented) return;
      // A value being changed in it is left first, by its own Escape.
      if (event.target instanceof Element && event.target.closest('.doc-prop-pick')) return;
      event.preventDefault();
      event.stopPropagation();
      putAway();
    };
    document.addEventListener('keydown', away, true);
    return () => document.removeEventListener('keydown', away, true);
  }, [panel.shown, panel.over]);
  if (!panel.shown) return null;
  return (
    <div class={classes('doc-props-dock', panel.over ? 'over' : 'beside')}>
      <aside ref={own} class="doc-props-panel" aria-label="Properties" tabIndex={-1}>
        <div class="doc-props-panel-head">
          <h2 class="doc-props-panel-title">Properties</h2>
          <button type="button" class="ghost icon doc-props-panel-close" aria-label="Hide properties" title={`Hide properties${keysAfter(PROPERTIES_COMMAND)}`} onClick={putAway}>
            {signs.cross()}
          </button>
        </div>
        <DocProps project={project} library={library} record={record} dirty={false} />
      </aside>
    </div>
  );
}
