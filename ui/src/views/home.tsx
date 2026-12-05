// The start page: a search of everything, where things stand, and the next thing worth doing (`setupguide.tsx`). A new
// tab is one too (`blanktab.ts`), which is why the search is at its top. It closes as any tab does; with no tab open a
// window shows the start screen the factory's own file says (`startscreen.tsx`), whose Open the Start page brings it back.

import { meta } from '../store.ts';
import { SetupGuide } from './setupguide.tsx';
import { StartSearch } from './startsearch.tsx';

/** The start page that is tab `at`. */
export function Home({ at }: { at: string }) {
  return (
    <div class="view-body" style="max-width:720px;padding-top:28px">
      <div class="stack">
        <StartSearch at={at} />
        <SetupGuide />
        <p class="faint">
          Everything here can also be done from a terminal with <code>{meta.value?.cli}</code>; agents use the same command.
          Try <code>{meta.value?.cli} help</code>.
        </p>
      </div>
    </div>
  );
}
