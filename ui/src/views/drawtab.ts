// What draws a tab's page, and says what a tab is called: the workbench's
// (`workbench.tsx`), handed here as it is read. The Tools panel beside a
// channel draws a page pinned to it as that page's tab would, and calls it
// what its tab is called, without what draws the panel reading the
// workbench, which reads the channel, which reads the panel.

import type { ComponentChildren } from 'preact';
import type { Tab } from '../tab.ts';

type Drawn = (tab: Tab) => ComponentChildren;
type Called = (tab: Tab) => { glyph: ComponentChildren; title: string };

let drawn: Drawn = () => null;
let called: Called = (tab) => ({ glyph: '', title: tab.kind });

/** Says what draws a tab's page and what says what a tab is called. */
export function drawsTabs(page: Drawn, title: Called): void {
  drawn = page;
  called = title;
}

/** A tab's page, as its tab draws it. */
export const pageOf: Drawn = (tab) => drawn(tab);
/** What a tab is called, and its mark. */
export const titleOfTab: Called = (tab) => called(tab);
