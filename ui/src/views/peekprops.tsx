// A document's properties over its text where it is peeked at in the drawer (card 872, `docpeek.tsx`): there it has no
// drawer of its own whose Details would hold them, so they stand over its text, its title the first (its path being in
// the drawer's head), at the label and value columns Details lays them out at, each changed in place as there.

import type { Collection } from '../api.ts';
import { DocProps } from './docprops.tsx';
import { NamedLines } from './namedhere.tsx';
import { TitleLine } from './titleline.tsx';

export function PeekProps({ project, library, record, title, setTitle }: { project: string; library: Collection; record: string; title: string; setTitle?: (title: string) => Promise<unknown> }) {
  return (
    <section class="doc-peek-props topic-details" aria-label="Properties">
      <dl class="topic-details-list">
        {/* Its title the first of them (the owner, 2026-12-07), its path being up in the drawer's head. */}
        <TitleLine title={title} set={setTitle} />
        <DocProps project={project} library={library} record={record} dirty={false} />
        <NamedLines project={project} record={record} inList />
      </dl>
    </section>
  );
}
