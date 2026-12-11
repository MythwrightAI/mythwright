// The kinds of notice, and which of them reach the inbox of whoever is
// signed in: what System's What you are told lists and switches
// (`views/noticespanel.tsx`), for them, of one project, or for everybody of
// a project they manage. A notice itself is a line of the inbox, read, put
// away and saved as any (`inboxed.ts`): card 1307 took away the bell that
// listed them apart. What a notice opens, and how the kinds are listed, is
// worked out with no page in `noticeof.ts`.

import { call } from './api.ts';
import type { Kind } from './noticeof.ts';

export { choiceSaid, kindsListed, opensNotice } from './noticeof.ts';
export type { Kind, Opened } from './noticeof.ts';

const at = (id: string) => encodeURIComponent(id);

export const kindsApi = {
  kinds: (project?: string) => call<{ kinds: Kind[] }>('GET', `/inbox/kinds${project ? `?project=${at(project)}` : ''}`),
  /** Whether `kind` is told: whoever asks, of `project` where one is said, or with `whole` everybody of it; null takes the choice back. */
  choose: (kind: string, told: boolean | null, project?: string, whole = false) => call<{ told: boolean | null }>('PUT', `/inbox/chosen/${at(kind)}`, { told, project, whole }),
};
