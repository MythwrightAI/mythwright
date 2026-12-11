// A document's properties over its text where it is peeked at in the drawer (card 872, `docpeek.tsx`): there it has no
// drawer of its own whose Details would hold them, so they stand over its text, its title the first (its path being in
// the drawer's head), at the label and value columns Details lays them out at, each changed in place as there.
//
// A table's row has its properties so too, in its drawer and its tab (card 1131), over its page: every field of it
// (its title among them, as its table's first column), each changed in place and kept at once, with no Save.

import type { Collection } from '../api.ts';
import { DocProps } from './docprops.tsx';
import type { RowOf } from './docprops.tsx';
import { NamedLines } from './namedhere.tsx';
import { TitleLine } from './titleline.tsx';

export function PeekProps({ project, library, record, title, setTitle, row }: { project: string; library: Collection; record: string; title?: string; setTitle?: (title: string) => Promise<unknown>; row?: RowOf }) {
  return (
    <section class={row ? 'doc-peek-props row-props topic-details' : 'doc-peek-props topic-details'} aria-label="Properties">
      <dl class="topic-details-list">
        {/* Its title the first of them (the owner, 2026-12-07), its path being up in the drawer's head. */}
        {title !== undefined && <TitleLine title={title} set={setTitle} />}
        <DocProps project={project} library={library} record={record} dirty={false} row={row ? 'row' : 'document'} of={row} />
        <NamedLines project={project} record={record} />
      </dl>
    </section>
  );
}
