// Which block of the document being written is a bookmark (card 967, `bookmarked.ts`), read from the editor's nodes
// with nothing of the editor's code, so that what draws a page's blocks may ask before that code is fetched.

import type { Node as Doc } from 'prosemirror-model';
import type { Bookmark } from '../bookmarks.ts';
import { siteOf } from '../siteof.ts';

/** The bookmark a block is: a paragraph of words all under one link outside, with nothing before them on its line. */
export function bookmarkOfNode(node: Doc): Bookmark | null {
  if (node.type.name !== 'paragraph' || node.childCount === 0) return null;
  let href: string | null = null;
  let title: string | null = null;
  let alone = true;
  let words = '';
  let ended = false;
  node.forEach((child, _offset, at) => {
    const link = child.marks.find((mark) => mark.type.name === 'link');
    const text = child.isText ? (child.text ?? '') : null;
    // Space after the link is no part of what the line says; anything else, or anything before it, is.
    if (text !== null && !link && !text.trim() && at > 0) {
      ended = true;
      return;
    }
    const to = link ? String(link.attrs.href ?? '') : null;
    if (ended || text === null || to === null || (href !== null && to !== href)) {
      alone = false;
      return;
    }
    href = to;
    words += text;
    if (typeof link?.attrs.title === 'string' && link.attrs.title.trim()) title = link.attrs.title.trim();
  });
  const url: string | null = href;
  if (!alone || url === null || !words.trim() || !/^https?:\/\//i.test(url) || !siteOf(url)) return null;
  return { url, words, summary: title };
}

/** Whether a block of the document drawn is a bookmark, where it stands at the top of the document or of a part of a layout block (`drawn.ts`, `holdsWords`). */
export const isBookmark = (node: Doc, top: boolean): boolean => top && bookmarkOfNode(node) !== null;
