// How many things a record's tab holds, said after its name in parentheses
// (`Comments (5)`, `History (23)`, `Members (3)`), and nothing where it holds
// none: each the count of what that tab shows, from what the form has read
// already (its history lines, its attachments, who is on a card).

import { comments, happened } from './journey.ts';
import type { HistoryLine } from './api.ts';

/** The count said after a tab's name: nothing where there is none, or where it is not known yet. */
export function countSaid(count: number | null | undefined): string {
  return count ? ` (${count})` : '';
}

/** What Comments and History show of `lines`, counted: every comment and reply, and the rest of what happened. */
export function countsOf(lines: HistoryLine[] | null): { comments: number | null; history: number | null } {
  if (!lines) return { comments: null, history: null };
  return { comments: comments(lines).length, history: happened(lines).length };
}
