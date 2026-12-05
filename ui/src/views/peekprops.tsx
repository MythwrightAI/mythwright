// A document's properties over its text where it is peeked at in the drawer (card 872, `docpeek.tsx`): there it has no
// drawer of its own whose Details would hold them, so they stand under its title, at the label and value columns
// Details lays them out at, each changed in place as there.

import type { Collection } from '../api.ts';
import { DocProps } from './docprops.tsx';
import { NamedLines } from './namedhere.tsx';

export function PeekProps({ project, library, record }: { project: string; library: Collection; record: string }) {
  return (
    <section class="doc-peek-props topic-details" aria-label="Properties">
      <dl class="topic-details-list">
        <DocProps project={project} library={library} record={record} dirty={false} />
        <NamedLines project={project} record={record} inList />
      </dl>
    </section>
  );
}
