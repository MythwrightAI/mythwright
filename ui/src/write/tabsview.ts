// A page's tabs block typed in place in the editor (card 1486): its row of
// tabs drawn as the page draws it (`views/tabsblock.tsx`, the same classes and
// roles), and under it each tab's words, written there as the page's are, the
// tabs not chosen hidden. The row chooses which tab is written; the tab chosen
// is kept for the reader as the page read keeps it (`tabchosen.ts`, by the
// page, its tabs' names and how many blocks of the same names stand before
// it), so the editor and the page read open at the same tab. The caret taken
// into a tab not shown (by the arrows, undo, a heading of Contents) shows it.
//
// Its tabs' names are their headings as written, kept on each part (`tab`):
// renamed, added, moved and removed where they stand (`tabsrow.ts`). Nothing
// else of the row is written: choosing a tab changes nothing of the page.

import { effect } from '@preact/signals';
import type { Node } from 'prosemirror-model';
import { Plugin, PluginKey } from 'prosemirror-state';
import type { EditorView } from 'prosemirror-view';
import { read, saidOf } from '../prose.ts';
import { chooseTab, tabChosen } from '../tabchosen.ts';
import { openTab, sameBefore, tabMoved, tabsKey, tabsTextOf } from '../tabsblock.ts';
import { tabsActing } from './tabsrow.ts';

/** How many rows were drawn, so that each tab's id and its panel's are its own on the page. */
let drawn = 0;

/** A tab's name, as its row shows it: the words of its heading line, without their marks. */
export function tabTitle(head: string): string {
  const block = read(head)[0];
  return block && block.is === 'heading' ? saidOf(block.spans).trim() : head.replace(/^#+\s*/, '').trim();
}

/** The names of a tabs block's tabs, from the headings its parts keep. */
const titlesOf = (node: Node): string[] => {
  const titles: string[] = [];
  node.forEach((part) => titles.push(tabTitle(String(part.attrs.tab ?? ''))));
  return titles;
};

/** What a drawn row offers its block's view, and the plugin that shows the tab the caret is taken into. */
export interface TabsDrawn {
  /** The block: the row over the tabs. */
  block: HTMLElement;
  /** Where the row is, with what stands beside it (the + that adds a tab). */
  top: HTMLElement;
  /** Where the tabs' words are drawn: the block's content. */
  panels: HTMLElement;
  /** Drawn again for the block as it now is. */
  draw: (node: Node) => void;
  /** The tab `nth` shown, where it is not. */
  reveal: (nth: number) => void;
  destroy: () => void;
}

/** Each row drawn, by its block's element, for the caret to find (`tabsFollowed`). */
const rows = new WeakMap<Element, TabsDrawn>();

/** The row of a tabs block at `getPos` of `view`, kept by `page` where it is a page's. */
export function tabsDrawn(first: Node, view: EditorView, getPos: () => number | undefined, page: string | null): TabsDrawn {
  const id = `writer-tabs-${++drawn}`;
  let node = first;
  // Where the page is kept by nothing, the choice lasts while it is drawn.
  let here: string | null = null;
  const block = document.createElement('div');
  block.className = 'tabs-block writer-tabs-block';
  const top = document.createElement('div');
  top.className = 'tabs-top';
  top.contentEditable = 'false';
  const row = document.createElement('div');
  row.className = 'tabs-row';
  row.setAttribute('role', 'tablist');
  row.setAttribute('aria-label', 'Tabs');
  top.append(row);
  const panels = document.createElement('div');
  panels.className = 'writer-tabs-panels';
  block.append(top, panels);

  const keyNow = (titles: string[]): string | null => {
    if (!page) return null;
    const at = getPos();
    const same = at === undefined ? 0 : sameBefore(view.state.doc, at, tabsTextOf(node) ?? '');
    return tabsKey(page, titles, same);
  };
  const openNow = (titles: string[]): number => {
    const key = keyNow(titles);
    return openTab(titles, key ? tabChosen(key) : here);
  };
  const choose = (nth: number) => {
    const titles = titlesOf(node);
    const key = keyNow(titles);
    if (key) chooseTab(key, titles[nth] ?? '', nth === 0);
    else here = titles[nth] ?? '';
    show();
  };

  const acts = tabsActing({ view, getPos, node: () => node, titles: () => titlesOf(node), open: () => openNow(titlesOf(node)), choose, top, row });

  /** The row's buttons as the block's tabs are, the chosen marked, and each tab's words shown or hidden. */
  const show = () => {
    const titles = titlesOf(node);
    const open = openNow(titles);
    acts.draw();
    while (row.children.length > titles.length) row.lastElementChild!.remove();
    titles.forEach((title, nth) => {
      let button = row.children[nth] as HTMLButtonElement | undefined;
      if (!button) {
        button = document.createElement('button');
        button.type = 'button';
        button.className = 'tabs-tab';
        button.setAttribute('role', 'tab');
        button.id = `${id}-tab-${nth}`;
        button.setAttribute('aria-controls', `${id}-panel-${nth}`);
        button.addEventListener('mousedown', (event) => event.preventDefault());
        acts.tab(button, nth);
        button.addEventListener('click', () => choose(nth));
        button.addEventListener('keydown', (event) => {
          if (event.key === 'Enter' || event.key === ' ') {
            event.preventDefault();
            choose(nth);
            return;
          }
          const to = tabMoved(event.key, nth, row.children.length);
          if (to === null) return;
          event.preventDefault();
          (row.children[to] as HTMLElement | undefined)?.focus();
        });
        row.append(button);
      }
      if (button.textContent !== title) button.textContent = title;
      button.dataset.tab = title;
      button.classList.toggle('on', nth === open);
      button.setAttribute('aria-selected', String(nth === open));
      button.tabIndex = nth === open ? 0 : -1;
    });
    [...panels.children].forEach((panel, nth) => {
      panel.id = `${id}-panel-${nth}`;
      panel.setAttribute('aria-labelledby', `${id}-tab-${nth}`);
      panel.toggleAttribute('hidden', nth !== open);
    });
  };

  // Drawn again as the tab chosen is chosen elsewhere (another of the page's tabs, or the page read beside it).
  const stop = effect(() => {
    const titles = titlesOf(node);
    const key = keyNow(titles);
    if (key) tabChosen(key);
    show();
  });
  // The tabs' panels are drawn by the editor after the block: shown or hidden once they are there.
  queueMicrotask(show);

  const drawnRow: TabsDrawn = {
    block,
    top,
    panels,
    draw: (next) => {
      node = next;
      show();
      queueMicrotask(show);
    },
    reveal: (nth) => {
      if (openNow(titlesOf(node)) !== nth) choose(nth);
    },
    destroy: () => stop(),
  };
  rows.set(block, drawnRow);
  return drawnRow;
}

/**
 * A tab of a tabs block typed in place: a panel of its row (`tabsDrawn` shows or hides it), its words written in it,
 * and its heading over them shown only in print, as the page read prints every tab under its heading.
 */
export function tabPanel(first: Node): { dom: HTMLElement; contentDOM: HTMLElement; update: (node: Node) => boolean; ignoreMutation: (mutation: MutationRecord | { type: 'selection'; target: globalThis.Node }) => boolean } {
  const dom = document.createElement('section');
  dom.className = 'tabs-panel';
  dom.setAttribute('role', 'tabpanel');
  const printed = document.createElement('div');
  printed.className = 'tabs-printed';
  printed.contentEditable = 'false';
  const words = document.createElement('div');
  words.className = 'writer-tab-words';
  dom.append(printed, words);
  const named = (node: Node) => {
    const title = tabTitle(String(node.attrs.tab ?? ''));
    if (printed.textContent !== title) printed.textContent = title;
  };
  named(first);
  return {
    dom,
    contentDOM: words,
    update: (node) => {
      if (node.type !== first.type) return false;
      named(node);
      return true;
    },
    // Shown, hidden and named by its row, which is nothing written.
    ignoreMutation: (mutation) => (mutation.type === 'attributes' && mutation.target === dom) || printed.contains(mutation.target),
  };
}

/** Whether a block is a tabs block typed in place. */
const isTabs = (node: Node): boolean => node.type.name === 'layout_block' && /^\s*tabs\b/i.test(String(node.attrs.params ?? ''));

/** What says a change is another writer's, as the live layer marks those it takes in (`collab.ts`). */
const THEIRS = 'live:theirs';

const followed = new PluginKey<boolean>('tabs-followed');

/**
 * The tab the caret is taken into shown, where its tabs block shows another: by this page's own change (the arrows, a
 * press, undo, typing), never by another writer's, which leaves the tab chosen in the row where it was.
 */
export function tabsFollowed(): Plugin<boolean> {
  return new Plugin<boolean>({
    key: followed,
    state: {
      init: () => false,
      apply: (tr) => (tr.selectionSet || tr.docChanged) && !tr.getMeta(THEIRS),
    },
    view: () => ({
      update(view, before) {
        if (!followed.getState(view.state) || (before.selection.eq(view.state.selection) && before.doc.eq(view.state.doc))) return;
        const $head = view.state.selection.$head;
        for (let depth = $head.depth; depth > 0; depth -= 1) {
          if (!isTabs($head.node(depth))) continue;
          const dom = view.nodeDOM($head.before(depth));
          const drawnRow = dom instanceof Element ? rows.get(dom.querySelector(':scope > .writer-tabs-block') ?? dom) : undefined;
          drawnRow?.reveal($head.index(depth));
          return;
        }
      },
    }),
  });
}
