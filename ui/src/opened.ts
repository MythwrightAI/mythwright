// Beginning with no registration: a page opened at a link that signs
// somebody in once (`mw open`), and the command that makes one.
//
// The link carries its secret after `#once=`, which a browser never sends
// anywhere: the page takes it off the address as it reads it, before
// anything else reads the address, so that it is in no history the page
// keeps, and trades it for its session once. What the daemon refuses
// (spent already, or more than a minute old) is said on the page that
// says how to be signed in.

import { signal } from '@preact/signals';
import { api, call } from './api.ts';
import type { Account } from './api.ts';

/**
 * A statement an issuer signed, in what is after an address's `#issued=`, where it is one: an issuer's site sends a
 * browser to the factory's own address so (decision 0038), and a browser sends what is after `#` nowhere.
 */
export function issuedIn(hash: string): string | null {
  const found = /^#issued=(st1\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+)$/.exec(hash);
  return found?.[1] ?? null;
}

/** The secret of a link in what is after an address's `#`, where it is one. */
export function onceIn(hash: string): string | null {
  const found = /^#once=([A-Za-z0-9_]+)$/.exec(hash);
  return found?.[1] ?? null;
}

/**
 * What opens the client signed in, for whoever reads the page with no session: the factory's own command. Read on
 * this machine, it is told this factory by its address (`--url`): the daemon tells a command on this machine which
 * data folder it is proved by, so it is so whatever home or profile the command is run with, and of a copy served
 * with a home of its own (the nightly's staging, card 936) as of any other. By its profile, the usual home's would
 * name another factory or none. Read from elsewhere, by its profile, as it was.
 */
export function opensWith(cli: string, profile?: string | null, at?: { hostname: string; port: string; protocol: string }): string {
  const here = at && ['127.0.0.1', 'localhost', '[::1]', '::1'].includes(at.hostname);
  // What the daemon says it is served at is a number, never `localhost`: the command finds the folder that says so.
  if (here) return `${cli} open --url ${at.protocol}//${at.hostname === 'localhost' ? '127.0.0.1' : at.hostname}${at.port ? `:${at.port}` : ''}`;
  return profile ? `${cli} --profile ${profile} open` : `${cli} open`;
}

/** Why the link or the issuer's statement this page was opened with signed nobody in, in the daemon's sentence; nothing where it was not opened with one. */
export const onceRefused = signal('');

/**
 * Trades the link the page was opened at for its session, where it was opened at one, or the statement an issuer
 * sent it with: whether it was. Either is taken off the address before anything else reads it.
 */
export async function spendOnce(): Promise<boolean> {
  const once = onceIn(location.hash);
  const issued = once ? null : issuedIn(location.hash);
  if (!once && !issued) return false;
  history.replaceState(history.state, '', `${location.pathname}${location.search}`);
  onceRefused.value = '';
  try {
    if (once) await api.link(once);
    else if (issued) await api.issued(issued);
    return true;
  } catch (err) {
    onceRefused.value = err instanceof Error ? err.message : String(err);
    return false;
  }
}

/** Gives the account a password to sign in with another way, with an email where it has none. */
export function setPassword(password: string, email?: string): Promise<{ account: Account }> {
  return call('PUT', '/me/password', { password, email: email || undefined });
}

/** Calls whoever is signed in something else. */
export function rename(name: string): Promise<{ account: Account }> {
  return call('PUT', '/me/name', { name });
}
