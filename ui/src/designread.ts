// What the canvas asks of the daemon to design together (D8,
// `topics::designs`): saying where it is, pinning a comment, and the
// design's history and versions.

import { call } from './api.ts';

const at = (id: string) => encodeURIComponent(id);

/** Where a page is on a canvas, as it says it and hears it said. */
export interface CanvasPlace {
  page?: string;
  /** In the board's own coordinates, over the frame it names where it is over one. */
  pointer?: { x: number; y: number; frame?: string } | null;
  selection?: { screen: string; nodes: string[] } | null;
  /** The middle of what it sees, on the board, and its zoom. */
  view?: { x: number; y: number; zoom: number };
  following?: string | null;
}

/** A change of the design's history. */
export interface Change {
  nth: number;
  path: string;
  removed: boolean;
  who: string;
  at: number;
  card?: string | null;
  agent?: string | null;
}

/** A named version of the design. */
export interface Version {
  name: string;
  by: string | null;
  at: number;
  restored: string | null;
  paths: string[];
}

const base = (project: string) => `/projects/${at(project)}/design`;

export const designApi = {
  here: (project: string, client: string, canvas: CanvasPlace | null, keepalive = false) =>
    call<{ here: unknown[] }>('POST', `${base(project)}/live/here`, canvas ? { client, canvas } : { client, gone: true }, { keepalive }),
  pin: (project: string, pin: { frame: string; node: string; x: number; y: number; px: number; py: number; body: string }) =>
    call<{ id: string; number: number }>('POST', `${base(project)}/pins`, pin),
  /** A pin resolved or opened again, or seen elsewhere on its frame: its table is written by the page's own door alone. */
  pinChanged: (project: string, pin: string, change: { resolved?: boolean; px?: number; py?: number }) =>
    call<{ id: string; number: number }>('POST', `${base(project)}/pins`, { pin, ...change }),
  history: (project: string) => call<{ changes: Change[] }>('GET', `${base(project)}/history`).then((said) => said.changes),
  versions: (project: string) => call<{ versions: Version[] }>('GET', `${base(project)}/versions`).then((said) => said.versions),
  version: (project: string, name: string) => call<{ name: string; files: Record<string, string> }>('GET', `${base(project)}/versions/${at(name)}`),
  name: (project: string, name: string) => call<{ name: string; files: number }>('POST', `${base(project)}/versions`, { name }),
  restore: (project: string, name: string) => call<{ before: string; version: string; written: string[]; removed: string[] }>('POST', `${base(project)}/versions/${at(name)}/restore`, {}),
};
