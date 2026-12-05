// A page as a relation of pages names it (`pagerelation.ts`): its icon and its
// title, as the Pages panel draws it; a page whoever looks may not read, a
// hidden page with the plain page's sheet and no title. Drawn wherever a
// relation's words are: a table's cell, a form's picker, a document's
// properties.

import { pageIconOf } from '../pageicon.ts';
import { PageIconDrawn } from './pageicon.tsx';

/** The words a relation names one by, with a page's icon before them where it is a page. */
export function NamedWords({ one, pages }: { one: { words: string; hidden?: boolean; icon?: string | null }; pages: boolean }) {
  if (!pages) return <>{one.words}</>;
  const icon = one.hidden ? null : (one.icon ?? null);
  return (
    <span class={one.hidden ? 'page-named hidden' : 'page-named'} data-hidden={one.hidden ? 'yes' : undefined}>
      <PageIconDrawn icon={pageIconOf(icon)} size={14} />
      <span class="page-named-words">{one.words}</span>
    </span>
  );
}

/** What pointing at a page named says: that it is hidden, where it is. */
export const hiddenSaid = 'A page you may not read, or one that is not there any more';
