// A private note on a member, as the client keeps it (`views/privatenote.tsx`): what is sent for what was typed,
// and what is said beside the field. The daemon holds every rule (`people::noted`); nothing here decides who reads it.

import { covers } from './holds.ts';

/** A note as the daemon answers it: nothing in `note` where none is kept. */
export interface Note {
  member: string;
  note: string | null;
  nth: number;
  changed: number | null;
}

/** What typing `text` comes to: kept as it was written, or cleared where it is nothing but spaces, as the daemon does. */
export function sendingOf(text: string): 'keep' | 'clear' {
  return text.trim() === '' ? 'clear' : 'keep';
}

/** Whether whoever holds `scopes` keeps notes of their own: reading them takes `notes:read`. */
export function keepsNotes(scopes: string[] | undefined): boolean {
  return !!scopes && covers(scopes, 'notes:read') && covers(scopes, 'notes:write');
}

/** The most letters a note has (`people::noted::LONGEST`). */
export const LONGEST = 4000;
