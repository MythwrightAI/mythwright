// Reads asked in the same moment, sent as one request (card 1296). The page reads four things of every project as it
// starts (its files, its tables, its outline, its environments) and each workspace's tree: a hundred requests and more
// for twenty-five projects, which a browser sends six at a time, each waiting a link's time there and back. Asked here,
// each is put with whatever else is asked before the page next turns (`setTimeout`), and they go as one
// `GET /api/together`, which the daemon answers by asking each of its own routes as whoever asked them all, so each is
// answered and refused as it would be alone. One asked alone goes alone.
//
// Each comes back as `call` would have handed it: its body, or an `ApiError` with its status and the daemon's words.
// A daemon from before `together` (it says it has no such route) is asked each alone.

import { call, session } from './api.ts';
import { ApiError } from './sent.ts';

/** The most asked in one request: the daemon's own limit (`routes::together::MOST`). */
export const MOST = 200;
/** The most of an address the paths of one request come to, kept well within what anything between takes. */
export const LONGEST = 6000;

/** One of the answers `together` hands back. */
export interface Answer {
  get: string;
  status: number;
  body: unknown;
}

/** `paths` in as few requests as hold each to `MOST` paths and `LONGEST` of an address, in the order asked. */
export function chunks(paths: string[]): string[][] {
  const out: string[][] = [];
  let now: string[] = [];
  let long = 0;
  for (const path of paths) {
    const said = `get=${encodeURIComponent(path)}&`.length;
    if (now.length > 0 && (now.length >= MOST || long + said > LONGEST)) {
      out.push(now);
      now = [];
      long = 0;
    }
    now.push(path);
    long += said;
  }
  if (now.length > 0) out.push(now);
  return out;
}

/** What one answer comes to: its body where it was answered, the error `call` would have thrown where it was not. */
export function answered(answer: Answer | undefined): { body: unknown } | { error: ApiError } {
  if (!answer) return { error: new ApiError(0, 'unavailable', 'The daemon answered fewer than were asked.') };
  if (answer.status >= 200 && answer.status < 300) return { body: answer.body };
  const said = (answer.body ?? {}) as { error?: { kind?: string; message?: string } | string; message?: string; kind?: string };
  const error = typeof said.error === 'object' ? said.error : undefined;
  const message = error?.message ?? (typeof said.error === 'string' ? said.error : undefined) ?? said.message ?? `The request failed (${answer.status}).`;
  return { error: new ApiError(answer.status, error?.kind ?? said.kind ?? 'error', String(message)) };
}

interface Waiting {
  path: string;
  done: (body: unknown) => void;
  failed: (err: unknown) => void;
}

let waiting: Waiting[] = [];
let soon: ReturnType<typeof setTimeout> | null = null;

/** `GET /api<path>`, sent with whatever else is asked before the page next turns. */
export function gathered<T>(path: string): Promise<T> {
  return new Promise<T>((done, failed) => {
    waiting.push({ path, done: done as (body: unknown) => void, failed });
    soon ??= setTimeout(sendAll, 0);
  });
}

function sendAll(): void {
  const asked = waiting;
  waiting = [];
  soon = null;
  const by = new Map<string, Waiting[]>();
  // The same read asked twice in the moment is asked once.
  for (const one of asked) by.set(one.path, [...(by.get(one.path) ?? []), one]);
  for (const some of chunks([...by.keys()])) void send(some, by);
}

async function alone(path: string, waiters: Waiting[]): Promise<void> {
  await call<unknown>('GET', path).then(
    (body) => waiters.forEach((one) => one.done(body)),
    (err) => waiters.forEach((one) => one.failed(err)),
  );
}

async function send(paths: string[], by: Map<string, Waiting[]>): Promise<void> {
  if (paths.length === 1) return alone(paths[0]!, by.get(paths[0]!)!);
  let answers: Answer[];
  try {
    answers = (await call<{ answers: Answer[] }>('GET', `/together?${paths.map((path) => `get=${encodeURIComponent(path)}`).join('&')}`)).answers;
  } catch (err) {
    if (err instanceof ApiError && err.kind === 'no_such_route') {
      await Promise.all(paths.map((path) => alone(path, by.get(path)!)));
      return;
    }
    for (const path of paths) for (const one of by.get(path)!) one.failed(err);
    return;
  }
  paths.forEach((path, at) => {
    const came = answered(answers[at]);
    if ('error' in came) {
      if (came.error.status === 401) session.onExpired();
      if (came.error.kind === 'no_such_route') session.onBehind();
    }
    for (const one of by.get(path)!) {
      if ('error' in came) one.failed(came.error);
      else one.done(came.body);
    }
  });
}
