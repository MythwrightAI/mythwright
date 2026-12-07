// A form's routes (card 926): reading one by its address or through its table's page, sending it, and saying who may
// send it, beside the rest of the API (`api.ts`, which is as long as a file may be).

import { call, pageKey } from './api.ts';
import { ApiError, sentOnce } from './sent.ts';
import type { View } from './table.ts';

const id = encodeURIComponent;

/** How often a form may be sent: `count` times over `per`, by each person or by everybody together. */
export interface FormLimit {
  count: number;
  per: 'hour' | 'day' | 'week' | 'ever';
  each: boolean;
}

/** One question of a form: the field it fills, what it asks, a line of help, and whether it must be answered. */
export interface Question {
  field: string;
  ask?: string;
  help?: string;
  required?: boolean;
}

/** A form as a view keeps it (`typed::forms::Form`): what is the daemon's (`id`, `senders`, `granted_by`) is read, never sent. */
export interface FormSaid {
  title?: string;
  lead?: string;
  questions: Question[];
  thanks?: string;
  limit?: FormLimit | null;
  id?: string | null;
  senders?: string[];
  granted_by?: string | null;
}

/** A question as a sender reads it: with its field's kind, and for a choice what can be chosen. */
export interface Asked extends Question {
  kind: string;
  of?: string[];
  /** Of a choice, each option's longer name and what it means, by the option, where its table says them (card 999). */
  labels?: Record<string, string>;
  descriptions?: Record<string, string>;
}

/** A form as whoever may send it reads it, and nothing else of its table (`GET /api/forms/…`). */
export interface FormRead {
  project: string;
  table: string;
  form: string;
  title: string;
  lead: string;
  thanks: string;
  questions: Asked[];
  limit: FormLimit | null;
  /** The sends the reader has left, where the limit is each person's. */
  left?: number;
  /** To whoever may change the table alone: why it cannot be sent. */
  broken?: string;
  /** To whoever may change the table alone: whoever let its senders in may no longer change it. */
  lapsed?: boolean;
}

/** What a send came to. */
export interface Sent {
  sent: true;
  at: number;
  answers: Record<string, unknown>;
  left?: number;
}

/** A send refused for the form's limit: its sentence, and the moment the next is taken where one ever is. */
export class Limited extends ApiError {
  nextAt: number | null;
  constructor(message: string, nextAt: number | null) {
    super(429, 'limited', message);
    this.nextAt = nextAt;
  }
}

const at = (project: string, table: string, form: string) => `/forms/${id(project)}/${id(table)}/${id(form)}`;

/** The form `form` of `project`'s `table`, by its address. */
export function readForm(project: string, table: string, form: string): Promise<FormRead> {
  return call<FormRead>('GET', at(project, table, form));
}

/** The form `form` of `project`, found among its tables by its id: what a page's form block reads, which names the table only to somebody the form lets in. */
export function readFormIn(project: string, form: string): Promise<FormRead> {
  return call<FormRead>('GET', `/forms/${id(project)}/${id(form)}`);
}

/** Sends the form with `answers` by each question's field. Past its limit, refused as [`Limited`]. */
export async function sendForm(project: string, table: string, form: string, answers: Record<string, unknown>): Promise<Sent> {
  const send = () =>
    fetch(`/api${at(project, table, form)}`, {
      method: 'POST',
      headers: { ...pageKey(), 'content-type': 'application/json' },
      body: JSON.stringify({ answers }),
      credentials: 'same-origin',
    });
  const response = await sentOnce('POST', send);
  const parsed: any = await response.json().catch(() => null);
  if (response.status === 429 && parsed?.error?.kind === 'limited') throw new Limited(String(parsed.error.message), parsed.error.next_at ?? null);
  if (!response.ok) throw new ApiError(response.status, parsed?.error?.kind ?? 'error', String(parsed?.error?.message ?? `It was not sent (${response.status}).`));
  return parsed as Sent;
}

/** Says who may send the form: `members`, `user:<id>` and `group:<id>`. The form's view as it is now. */
export function letIn(project: string, table: string, form: string, senders: string[]): Promise<{ view: View }> {
  return call<{ view: View }>('PUT', `${at(project, table, form)}/senders`, { senders });
}

/** The address a form is filled in at (F7): under no table, since its sender may read none. */
export function formAddress(project: string, table: string, form: string): string {
  return `/form/${id(project)}/${id(table)}/${id(form)}`;
}

/** The words a limit is said in: `3 a day`, `once`, `twice a week`. */
export function limitSaid(limit: FormLimit): string {
  const times = limit.count === 1 ? 'once' : limit.count === 2 ? 'twice' : `${limit.count} times`;
  const span = { hour: ' an hour', day: ' a day', week: ' a week', ever: '' }[limit.per];
  return `${times}${span}${limit.each ? ' by each person' : ' in all'}`;
}

/** When the next send is taken, in the reader's own time: `at 15:40`, or `on 6 Dec at 15:40` past today. */
export function nextSaid(nextAt: number, now: Date = new Date()): string {
  const then = new Date(nextAt);
  const time = then.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' });
  if (then.toDateString() === now.toDateString()) return `at ${time}`;
  return `on ${then.toLocaleDateString(undefined, { day: 'numeric', month: 'short' })} at ${time}`;
}

/** One send of what the reader sent through a form (F9, card 1028): its place, when, and the answers as they were sent. */
export interface SentOne {
  seq: number;
  at: number;
  answers: Record<string, unknown>;
}

/** What the reader sent through the form, newest first, from what was told to them alone and never the rows; `more` where older ones are read from `before`. */
export function readSent(project: string, table: string, form: string, before?: number): Promise<{ sent: SentOne[]; more: boolean }> {
  return call<{ sent: SentOne[]; more: boolean }>('GET', `${at(project, table, form)}/sent${before ? `?before=${before}` : ''}`);
}
