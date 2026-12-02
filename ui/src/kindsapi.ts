// What the daemon is asked of a board's kinds: its kinds and what it is offered of those that ship
// (`GET /board/<project>/kinds`), a kind added, those offered taken or turned down (`POST`). The kinds are
// rows of the table beside the board, changed and taken away as any rows are (`api.changeRecord`,
// `api.removeRecord`). `api.ts` is at its ceiling, so this is a file of its own.

import { call } from './api.ts';
import type { Offered } from './kinds.ts';
import type { Row } from './table.ts';

/** A board's kinds, and what it is offered. */
export interface Kinds {
  kinds: Row[];
  offered: Offered;
}

const at = (project: string) => `/board/${encodeURIComponent(project)}/kinds`;

/** A board's kinds and what it is offered of those that ship. */
export const kindsOf = (project: string) => call<Kinds>('GET', at(project));

/** A kind added by its name (one that ships, as it ships), with the colour it is drawn in and what it is for. */
export const kindAdded = (project: string, name: string, colour?: string, description?: string) => call<Kinds & { added: Row[] }>('POST', at(project), { add: name, colour, description });

/** Kinds that ship taken, by the words they ship as. */
export const kindsTaken = (project: string, take: string[]) => call<Kinds>('POST', at(project), { take });

/** Kinds that ship turned down: not offered again. */
export const kindsDeclined = (project: string, decline: string[]) => call<Kinds>('POST', at(project), { decline });
