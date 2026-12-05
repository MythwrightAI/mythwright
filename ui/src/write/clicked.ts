// A link on a page opens as it is clicked, as Notion has it (card 963), and Ctrl or Cmd with a click never chooses
// a whole paragraph (card 964).
//
// - A link to somewhere outside opens where the reader said (card 966, `linksopen.ts`): its article read in the
//   drawer, or a new tab (the system's browser from the desktop window, which opens every outside address there);
//   Ctrl or Cmd with a click opens it the other way. The caret is put in a link from the keyboard, or by a click on a link the caret is
//   in already: a click there places it, as in Notion. A link to a page opens it (`linked.ts`).
// - Ctrl (Cmd on macOS) with a click is how the editor chooses the block clicked as a whole, which drew a box round
//   a paragraph nobody asked for. On a link it opens the link; anywhere else it places the caret, as a click does.
// - Before each outside link, its site's small icon, as the factory fetched it once the link was written
//   (`siteicons.ts`), or a plain mark where it has none or does not fetch them.

import type { Mark } from 'prosemirror-model';
import { Plugin, PluginKey, TextSelection } from 'prosemirror-state';
import type { EditorState } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';
import type { EditorView } from 'prosemirror-view';
import { shown as asPage } from '../api.ts';
import { iconsFetched, openOutside, readIcons, siteOf, without } from '../siteicons.ts';
import { openLink } from '../linksopen.ts';
import { schema } from './markdown.ts';

/** Where the link of `href` the caret was in when the press began runs: a click inside it places the caret. */
interface Held {
  href: string | null;
}

/** The outside link at `pos`, by its address, where there is one. */
function linkAt(state: EditorState, pos: number): Mark | null {
  const $pos = state.doc.resolve(Math.max(0, Math.min(pos, state.doc.content.size)));
  const marks = [...$pos.marks(), ...($pos.nodeAfter?.marks ?? [])];
  return marks.find((mark) => mark.type === schema.marks.link) ?? null;
}

/** Whether the caret, as it is now, is in a link of `href`. */
function caretIn(state: EditorState): string | null {
  const { selection } = state;
  if (!selection.empty) return null;
  return (linkAt(state, selection.from)?.attrs.href as string | undefined) ?? null;
}

export { openOutside };

const key = new PluginKey<DecorationSet>('links clicked');

/** A site's icon, or the plain mark, before the outside link from `from` (`site` named, `shown` whether to ask). */
function iconBefore(site: string, shown: boolean): HTMLElement {
  const mark = document.createElement('span');
  mark.className = 'link-site';
  mark.setAttribute('aria-hidden', 'true');
  mark.contentEditable = 'false';
  if (shown && !without.has(site)) {
    const icon = document.createElement('img');
    icon.src = asPage(`/api/icons/${encodeURIComponent(site)}`);
    icon.alt = '';
    icon.width = 14;
    icon.height = 14;
    icon.decoding = 'async';
    // None kept for the site: the plain mark, and not asked again on this page.
    icon.addEventListener('error', () => {
      without.add(site);
      icon.remove();
    });
    mark.append(icon);
  }
  return mark;
}

/** The marks before every outside link of `doc`. */
function iconsOf(doc: EditorState['doc'], shown: boolean): DecorationSet {
  const found: Decoration[] = [];
  doc.descendants((node, pos) => {
    if (!node.isText) return true;
    const link = node.marks.find((mark) => mark.type === schema.marks.link);
    const site = link ? siteOf(String(link.attrs.href ?? '')) : null;
    // Only where the link begins: the same link's later pieces (a word in bold) follow on from the first.
    const before = pos > 0 ? doc.resolve(pos).nodeBefore : null;
    const going = before?.marks.some((mark) => mark.type === schema.marks.link && mark.attrs.href === link?.attrs.href);
    if (site && !going) found.push(Decoration.widget(pos, () => iconBefore(site, shown), { side: -1, key: `${site} ${shown}`, ignoreSelection: true }));
    return false;
  });
  return DecorationSet.create(doc, found);
}

/** The links of the document being written, which is the page `page`'s where it is one's (its outside links read in the drawer). */
export function linksClicked(page: string | null = null): Plugin {
  void readIcons();
  const held: Held = { href: null };
  let shown = iconsFetched.peek();
  return new Plugin<DecorationSet>({
    key,
    state: {
      init: (_config, state) => iconsOf(state.doc, iconsFetched.peek()),
      apply: (tr, set, _was, state) => {
        const now = iconsFetched.peek();
        if (tr.docChanged || now !== shown || tr.getMeta(key)) {
          shown = now;
          return iconsOf(state.doc, now);
        }
        return set.map(tr.mapping, tr.doc);
      },
    },
    view(view) {
      // The setting turned while the page is open: the marks drawn again.
      const stop = iconsFetched.subscribe((now) => {
        if (now !== shown) view.dispatch(view.state.tr.setMeta(key, true));
      });
      return { destroy: stop };
    },
    props: {
      decorations: (state) => key.getState(state),
      handleDOMEvents: {
        // Which link the caret was in as the press began, before the press moves it.
        mousedown(view) {
          held.href = caretIn(view.state);
          return false;
        },
      },
      handleClick(view: EditorView, pos: number, event: MouseEvent) {
        if (event.button !== 0) return false;
        const link = linkAt(view.state, pos);
        const href = (link?.attrs.href as string | undefined) ?? null;
        const chosenWhole = event.ctrlKey || event.metaKey;
        // An outside link opens, unless the caret was already in it and this click is to place it there.
        if (href && siteOf(href) && (chosenWhole || held.href !== href)) {
          event.preventDefault();
          // Where the reader said, the other way with Ctrl or Cmd (card 966).
          return openLink(href, page, chosenWhole);
        }
        // Ctrl or Cmd anywhere else: the caret where it was clicked, never a block chosen whole. A link to a page opens
        // all the same, from the click that follows (`linked.ts`).
        if (chosenWhole) {
          const at = view.state.doc.resolve(Math.max(0, Math.min(pos, view.state.doc.content.size)));
          view.dispatch(view.state.tr.setSelection(TextSelection.near(at)).setMeta('pointer', true));
          return true;
        }
        return false;
      },
    },
  });
}
