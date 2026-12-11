// A page's tabs block drawn as a row of tabs with one tab's words shown
// (`tabsblock.ts`, card 1275): the first, or the one this reader chose last
// on the page (`tabchosen.ts`). The row is a tablist as the WAI-ARIA tabs
// pattern has it: Tab reaches the tab chosen, the arrows, Home and End move
// along the row, and Enter or Space (or a press) chooses the tab the
// keyboard is on. Every tab's words are drawn, the others hidden, so that a
// printed page has them all one after another, each under its heading
// (`tabsblock.css`), and a heading in a hidden tab can be taken to: its tab
// is chosen first (`revealTab`). Beside the row, where the page is an article
// read, is the open tab's link mark, as its other headings have one: the link
// it copies opens that tab.

import { useId, useRef, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';
import type { TabDrawn } from '../prosedrawn.ts';
import { chooseTab, tabChosen } from '../tabchosen.ts';
import { openTab, tabMoved, tabsKey } from '../tabsblock.ts';
import { classes } from '../util.ts';

export function TabsBlock({ tabs, page, same = 0 }: { tabs: TabDrawn<ComponentChildren>[]; page: string | null; same?: number }) {
  const titles = tabs.map((tab) => tab.title);
  const key = page ? tabsKey(page, titles, same) : null;
  // Where the page is kept by nothing (words drawn apart from any page), the choice lasts while it is drawn.
  const [here, setHere] = useState<string | null>(null);
  const open = openTab(titles, key ? tabChosen(key) : here);
  const id = useId();
  const row = useRef<HTMLDivElement>(null);
  const choose = (nth: number) => {
    const title = titles[nth] ?? '';
    if (key) chooseTab(key, title, nth === 0);
    else setHere(title);
  };
  const onKey = (event: KeyboardEvent, nth: number) => {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      choose(nth);
      return;
    }
    const to = tabMoved(event.key, nth, tabs.length);
    if (to === null) return;
    event.preventDefault();
    row.current?.querySelectorAll<HTMLElement>(':scope > [role="tab"]')[to]?.focus();
  };
  return (
    <div class="tabs-block">
      <div class="tabs-top">
      <div class="tabs-row" role="tablist" aria-label="Tabs" ref={row}>
        {tabs.map((tab, nth) => (
          <button
            key={nth}
            type="button"
            role="tab"
            id={`${id}-tab-${nth}`}
            class={classes('tabs-tab', nth === open && 'on')}
            aria-selected={nth === open}
            aria-controls={`${id}-panel-${nth}`}
            tabIndex={nth === open ? 0 : -1}
            data-section={tab.slug ?? undefined}
            data-tab={tab.title}
            onClick={() => choose(nth)}
            onKeyDown={(event) => onKey(event, nth)}
          >
            {tab.words}
          </button>
        ))}
      </div>
      {/* The open tab's heading has what the page's other headings have beside them: its link mark (`headingMarks`). */}
      {tabs[open]?.beside ?? null}
      </div>
      {tabs.map((tab, nth) => (
        <section key={nth} class="tabs-panel" role="tabpanel" id={`${id}-panel-${nth}`} aria-labelledby={`${id}-tab-${nth}`} hidden={nth !== open}>
          <div class="tabs-printed">{tab.heading}</div>
          {tab.panel}
        </section>
      ))}
    </div>
  );
}

/**
 * Chooses the tab that `at` is, or the tabs that hold it where it is in a tab
 * not shown, outermost first: whether any was chosen, so that whoever takes
 * the reader there waits for it to be drawn before bringing it into view.
 */
export function revealTab(at: HTMLElement): boolean {
  if (at.matches('[role="tab"]')) {
    const was = at.getAttribute('aria-selected') === 'true';
    at.click();
    return !was;
  }
  const hidden: HTMLElement[] = [];
  for (let panel = at.closest<HTMLElement>('.tabs-panel'); panel; panel = panel.parentElement?.closest<HTMLElement>('.tabs-panel') ?? null) {
    if (panel.hidden) hidden.unshift(panel);
  }
  for (const panel of hidden) document.getElementById(panel.getAttribute('aria-labelledby') ?? '')?.click();
  return hidden.length > 0;
}
