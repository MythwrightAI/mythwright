// What you sent through a form (card 1028, F9), as the form's own tab keeps it: what was read once, with each send
// told to the reader since (`form.sent`, which is told to the sender alone) put in its place, and each answer in words.

import type { SentOne } from './formsapi.ts';

/** `sent` with `more` put among them, newest first, each send once (a send is told by its place and when). */
export function withSent(sent: SentOne[], more: SentOne[]): SentOne[] {
  const seen = new Set(sent.map((one) => `${one.seq}:${one.at}`));
  const added = more.filter((one) => {
    const key = `${one.seq}:${one.at}`;
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
  return added.length ? [...sent, ...added].sort((a, b) => b.at - a.at || b.seq - a.seq) : sent;
}

/** A send told as an event (`form.sent`), where it is of `project`'s form `form`: what the list keeps of it. */
export function sentOf(event: { seq: number; data: any }, project: string, form: string): SentOne | null {
  const data = event.data ?? {};
  if (data.project !== project || data.form !== form || typeof data.at !== 'number') return null;
  return { seq: event.seq, at: data.at, answers: data.answers && typeof data.answers === 'object' ? data.answers : {} };
}

/** An answer as it is read back: a list as its words between commas, a flag as Yes or No, nothing as a dash. */
export function answerSaid(value: unknown): string {
  if (value === null || value === undefined || value === '') return '—';
  if (Array.isArray(value)) return value.map((one) => String(one)).join(', ');
  if (typeof value === 'boolean') return value ? 'Yes' : 'No';
  if (typeof value === 'object') return JSON.stringify(value);
  return String(value);
}

/** A send's answers in the order the form asks them, each by what it asks, and after them any it no longer asks, by their field. */
export function answersAsked(answers: Record<string, unknown>, questions: { field: string; ask?: string }[]): [string, unknown][] {
  const asked = questions.filter((question) => question.field in answers).map((question): [string, unknown] => [question.ask || question.field, answers[question.field]]);
  const others = Object.keys(answers)
    .filter((field) => !questions.some((question) => question.field === field))
    .map((field): [string, unknown] => [field, answers[field]]);
  return [...asked, ...others];
}
