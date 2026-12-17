// A heading of the second level written in a tab of a tabs block typed in place is a new tab at once (card 1486): in
// the page's text a tabs block's each `##` heading begins a tab (`tabsblock.ts`), so a `## Ideas` typed under Notes
// could only be a tab, and was drawn as one only once the page was read again. Once its words are written and the caret
// has left it (Enter at its end, a click elsewhere, a paste that brought it), the tab is split there: what stands under
// the heading goes to a new tab after it, named by the heading as written, and the heading itself is the new tab's name
// in the row. The caret goes with what it was in, so the new tab is the one shown (`tabsFollowed`). While its words are
// being typed nothing moves; an empty heading is left as it is. One undo takes the split back with what made it.
// Another writer's change splits nothing here: their own editor splits it, and the split comes as their change.

import type { Node } from 'prosemirror-model';
import { Plugin, PluginKey } from 'prosemirror-state';
import type { EditorState, Transaction } from 'prosemirror-state';
import { isTabsBlock } from './laidwrite.ts';
import { schema, serializer } from './markdown.ts';

/** What says a change is another writer's, as the live layer marks those it takes in (`collab.ts`). */
const THEIRS = 'live:theirs';

/** A heading that begins a tab, in a tab: of the second level, with words. */
const beginsTab = (node: Node): boolean => node.type === schema.nodes.heading && node.attrs.level === 2 && node.textContent.trim() !== '';

/** The heading's line as the page's text says it (`## Ideas`, its marks kept): what the new tab keeps as its name. */
const lineOf = (heading: Node): string => serializer.serialize(schema.node('doc', null, [heading])).trim();

/** Where the first heading of `tabs` (at `at`) that is to begin a tab stands, and its part: none where none is, or the caret is in it. */
function headingIn(tabs: Node, at: number, caret: number): { part: number; heading: number; nth: number } | null {
  let found: { part: number; heading: number; nth: number } | null = null;
  tabs.forEach((part, offset) => {
    if (found) return;
    const partAt = at + 1 + offset;
    part.forEach((child, inner, nth) => {
      const childAt = partAt + 1 + inner;
      if (found || !beginsTab(child) || (caret > childAt && caret < childAt + child.nodeSize)) return;
      found = { part: partAt, heading: childAt, nth };
    });
  });
  return found;
}

/** The split that makes each heading of a tab the caret is in a tab of its own, as one change; nothing where none is to be made. */
export function tabsSplit(state: EditorState): Transaction | null {
  const $head = state.selection.$head;
  let depth = $head.depth;
  while (depth > 0 && !($head.node(depth).type === schema.nodes.layout_block && isTabsBlock($head.node(depth)))) depth -= 1;
  if (depth === 0) return null;
  const tr = state.tr;
  // Each split is looked for again in what the one before left, a paste having brought several.
  for (let times = 0; times < 50; times += 1) {
    const at = tr.mapping.map($head.before(depth));
    const tabs = tr.doc.nodeAt(at);
    if (!tabs) break;
    const found = headingIn(tabs, at, tr.selection.head);
    if (!found) break;
    const heading = tr.doc.nodeAt(found.heading)!;
    const named = { tab: lineOf(heading) };
    // At the top of its tab, the tab before is left a line to write in.
    if (found.nth === 0) tr.insert(found.heading, schema.nodes.paragraph.create());
    const before = found.nth === 0 ? found.heading + 2 : found.heading;
    tr.split(before, 1, [{ type: schema.nodes.layout_part, attrs: named }]);
    // The heading is the new tab's name: taken out of its words, a line to write in where nothing stood under it.
    const headingAt = before + 2;
    const left = tr.doc.nodeAt(headingAt)!;
    const part = tr.doc.resolve(headingAt).parent;
    if (part.childCount === 1) tr.replaceWith(headingAt, headingAt + left.nodeSize, schema.nodes.paragraph.create());
    else tr.delete(headingAt, headingAt + left.nodeSize);
  }
  return tr.docChanged ? tr : null;
}

const key = new PluginKey('tabs-split');

/** Makes a heading written in a tab a tab of its own as the caret leaves it, by this page's own change alone. */
export function tabsSplitting(): Plugin {
  return new Plugin({
    key,
    appendTransaction: (trs, _old, state) => {
      if (!trs.some((tr) => tr.docChanged || tr.selectionSet) || trs.some((tr) => tr.getMeta(THEIRS) || tr.getMeta(key))) return null;
      const split = tabsSplit(state);
      return split ? split.setMeta(key, true) : null;
    },
  });
}
