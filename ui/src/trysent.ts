// Sending a request tried from the page, and the tokens of keys it may be
// sent as.
//
// A request goes to the page's own origin and nowhere else: a path is
// read against the page's address, and one that would leave it is
// refused before anything is sent. As whoever is signed in it is sent as
// everything the client asks is (the session's cookie with the page's
// key); as a key, with that key's token alone and no cookie, so that what
// is answered is what that key is answered.
//
// A key's token is never kept by the daemon and so never read back: the
// page holds one only where it was handed it this time it was opened (a
// key made in Settings, a token pasted into the Try panel), in memory and
// nowhere else, and never draws it.

import { signal } from '@preact/signals';
import { api, pageKey } from './api.ts';
import type { Route, Tried } from './tryroute.ts';

/** A key whose token the page holds, by the key's id. */
export interface HeldKey {
  id: string;
  name: string;
  scopes: string[];
}

const tokens = new Map<string, string>();
/** The keys whose tokens the page holds now: what Try offers to send as. */
export const heldKeys = signal<HeldKey[]>([]);

/** Holds a key's token for as long as the page is open. */
export function holdToken(key: HeldKey, token: string): void {
  tokens.set(key.id, token);
  heldKeys.value = [...heldKeys.value.filter((one) => one.id !== key.id), key];
}

/** Lets a key's token go: the key was withdrawn, or the token is refused. */
export function letTokenGo(id: string): void {
  tokens.delete(id);
  heldKeys.value = heldKeys.value.filter((one) => one.id !== id);
}

/** Lets every token go, and what was sent: whoever was signed in signed out, and none of it was the next one's. */
export function letTokensGo(): void {
  tokens.clear();
  heldKeys.value = [];
  triedHere.value = [];
}

/** What was sent from the page since it was opened, newest first. */
export const triedHere = signal<Tried[]>([]);

/** What came back, as it came. */
export interface Answered {
  status: number;
  /** The status's words as the browser was told them, where it was. */
  statusText: string;
  ms: number;
  headers: [string, string][];
  text: string;
  /** How many bytes the body was. */
  size: number;
}

/** A path of this page's origin, or nothing where it would leave it. */
export function ownPath(path: string, origin: string): string | null {
  if (!path.startsWith('/') || path.startsWith('//')) return null;
  try {
    const to = new URL(path, origin);
    return to.origin === origin ? `${to.pathname}${to.search}` : null;
  } catch {
    return null;
  }
}

/** Sends a request as whoever is signed in (`as` is `you`) or as a key whose token is held. */
export async function sendTried(request: { method: string; path: string; body?: string }, as: string): Promise<Answered> {
  const path = ownPath(request.path, location.origin);
  if (path === null) throw new Error('Only a path of this factory is sent from here: begin it with `/`.');
  const headers: Record<string, string> = request.body === undefined ? {} : { 'content-type': 'application/json' };
  let credentials: RequestCredentials = 'same-origin';
  if (as === 'you') Object.assign(headers, pageKey());
  else {
    const token = tokens.get(as);
    if (!token) throw new Error('This page no longer holds that key’s token: paste it again to send as it.');
    headers.authorization = `Bearer ${token}`;
    // Nothing of the session goes with it: what is answered is the key's.
    credentials = 'omit';
  }
  const began = performance.now();
  const response = await fetch(path, { method: request.method, headers, body: request.body, credentials, redirect: 'manual', cache: 'no-store' });
  const bytes = await bodyOf(response);
  const ms = Math.round(performance.now() - began);
  return {
    status: response.status,
    statusText: response.statusText,
    ms,
    headers: [...response.headers.entries()],
    text: new TextDecoder().decode(bytes),
    size: bytes.length,
  };
}

/**
 * What an answer's body is: whole, or of a stream that stays open (the
 * events, `text/event-stream`) its first frame, and the stream closed, so
 * that trying it ends.
 */
async function bodyOf(response: Response): Promise<Uint8Array> {
  if (!(response.headers.get('content-type') ?? '').includes('event-stream') || !response.body) return new Uint8Array(await response.arrayBuffer());
  const reader = response.body.getReader();
  const parts: Uint8Array[] = [];
  let length = 0;
  for (;;) {
    const { value, done } = await reader.read();
    if (done || !value) break;
    parts.push(value);
    length += value.length;
    if (new TextDecoder().decode(value).includes('\n\n')) break;
  }
  void reader.cancel();
  const whole = new Uint8Array(length);
  let at = 0;
  for (const part of parts) {
    whole.set(part, at);
    at += part.length;
  }
  return whole;
}

/**
 * Who a token pasted is, asked of the daemon with that token alone:
 * the key it is, or why it is not one. It is held only where it is one.
 */
export async function pasted(token: string): Promise<HeldKey> {
  const trimmed = token.trim();
  const response = await fetch('/api/me', { headers: { authorization: `Bearer ${trimmed}` }, credentials: 'omit', cache: 'no-store' });
  const said = (await response.json().catch(() => null)) as { principal?: { key?: string; name?: string; scopes?: string[] }; error?: { message?: string } } | null;
  if (!response.ok) throw new Error(said?.error?.message ? `That token is refused: ${said.error.message}.` : `That token is refused (${response.status}).`);
  const principal = said?.principal;
  // A key is said as its maker with the key's id beside: a session's or an agent's token says none.
  if (!principal?.key) throw new Error('That token is no key’s: paste the token a key was made with.');
  const key = { id: principal.key, name: principal.name ?? principal.key, scopes: principal.scopes ?? [] };
  holdToken(key, trimmed);
  return key;
}

/** Every route the daemon serves, once it is read: read once for the page, as what it says changes only with the daemon. */
export const routesServed = signal<Route[] | null>(null);
/** The program the API guide sends its requests with, as it says it: what a request tried is copied as, beside the command line. */
export const sender = signal('');
let reading: Promise<Route[]> | null = null;

/** The routes, read the first time they are asked for. */
export function readRoutes(): Promise<Route[]> {
  if (routesServed.value) return Promise.resolve(routesServed.value);
  reading ??= api
    .routes()
    .then((read) => {
      sender.value = read.sender ?? '';
      return (routesServed.value = read.routes);
    })
    .finally(() => (reading = null));
  return reading;
}
