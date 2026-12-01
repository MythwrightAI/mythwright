// A visual being made, as its page watches it: what the agent's turn has
// said so far, read into where it is (reading the passage, planning what to
// show, drawing, checking it plays), its plan in a few sentences, and a
// sketch of the page as far as it is written. All of it comes from the
// turn's own events (`agent.turn.*` and `agent.output`, what its program
// printed as it worked), which the page knows by the conversation the turn
// is of, said by each of them but its end (`std/visualise` names one for each asking: `threadOf`). This is the
// pure part, with its cases (`making.test.ts`); the drawer draws it
// (`views/visualmaking.tsx`).

/** Where a visual being made is, in the order it goes. */
export const STAGES = ['reading', 'planning', 'drawing', 'checking'] as const;
export type Stage = (typeof STAGES)[number];

/** Each stage as the drawer says it. */
export const STAGE_SAID: Record<Stage, string> = {
  reading: 'Reading the passage',
  planning: 'Planning what to show',
  drawing: 'Drawing',
  checking: 'Checking it plays',
};

/** The conversation the turn that makes a visual is of: the page, the visual and when it was asked for. */
export function threadOf(topic: string, visual: string, asked: number): string {
  return `visual:${topic}:${visual}:${asked}`;
}

/** What has been seen of the turn. */
export interface Watched {
  turn: string | null;
  /** Everything its program printed, in order. */
  said: string;
  /** Whether it has ended, and what it cost where its program said. */
  ended: boolean;
  cost: number | null;
}

export const UNWATCHED: Watched = { turn: null, said: '', ended: false, cost: null };

/** Where the page's code begins in what was said: a block of code marked `html`, or else its `<!doctype` or `<html`. */
function codeAt(said: string): { from: number; body: number } | null {
  const fenced = /```html[^\n]*\n/i.exec(said);
  if (fenced) return { from: fenced.index, body: fenced.index + fenced[0].length };
  const bare = said.search(/<!doctype html|<html[\s>]/i);
  return bare < 0 ? null : { from: bare, body: bare };
}

/** The page as far as it is written: what is after the code begins, to its end where it has ended. */
export function partialOf(said: string): string | null {
  const at = codeAt(said);
  if (!at) return null;
  const rest = said.slice(at.body);
  const end = rest.indexOf('```');
  return end < 0 ? rest : rest.slice(0, end);
}

/** The plan: what was said before the page began, without its `Plan:` and the names of tools reached for, at most three sentences. */
export function planOf(said: string): string {
  const at = codeAt(said);
  const before = (at ? said.slice(0, at.from) : said)
    .replace(/^\s*\[[^\]\n]*\]\s*$/gm, '')
    .replace(/\bplan:\s*/i, '')
    .replace(/\s+/g, ' ')
    .trim();
  const sentences = before.match(/[^.!?]+[.!?]+(\s|$)|[^.!?]+$/g) ?? [];
  return sentences
    .slice(0, 3)
    .map((one) => one.trim())
    .join(' ');
}

/** Where it is: nothing said yet, reading; said, but no page begun, planning; the page begun, drawing; its turn ended, checking it plays. */
export function stageOf(watched: Watched): Stage {
  if (watched.ended) return 'checking';
  if (!watched.said.trim()) return 'reading';
  return codeAt(watched.said) ? 'drawing' : 'planning';
}

/**
 * A sketch of a page as far as it is written, to be drawn with no script: its tag cut where it is cut, a style begun
 * closed, a script begun or whole taken out; nothing where nothing of it would show yet (no element past its head).
 */
export function sketchOf(partial: string | null): string | null {
  if (partial === null) return null;
  let page = partial;
  const open = page.lastIndexOf('<');
  if (open > page.lastIndexOf('>')) page = page.slice(0, open);
  const script = page.search(/<script\b(?![^]*<\/script>)/i);
  if (script >= 0) page = page.slice(0, script);
  page = page.replace(/<script\b[^]*?<\/script>/gi, '');
  if (/<style\b(?![^]*<\/style>)/i.test(page)) page += '</style>';
  const shown = page
    .replace(/<style\b[^]*?<\/style>/gi, '')
    .replace(/<!doctype[^>]*>|<\/?(html|head|body|meta|title|link)\b[^>]*>/gi, '')
    .replace(/<title>[^<]*/gi, '');
  return /<[a-z]/i.test(shown) ? page : null;
}

/** How long it has been, as a clock says it: `0:42`, `12:05`. */
export function elapsedSaid(ms: number): string {
  const seconds = Math.max(0, Math.floor(ms / 1000));
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
}

/** What an event of the turn adds to what was seen: its turn known by the conversation, what it printed, and its end. */
export function heard(watched: Watched, thread: string, event: { topic: string; data: Record<string, unknown> }): Watched {
  const { topic, data } = event;
  if (topic === 'agent.turn.queued' || topic === 'agent.turn.started') {
    if (data.thread !== thread) return watched;
    return watched.turn === data.turn ? watched : { ...UNWATCHED, turn: String(data.turn) };
  }
  if (topic === 'agent.output') {
    // What it printed says its conversation too: a page that came to it after it began knows it from there.
    const mine = data.turn === watched.turn || data.thread === thread;
    if (!mine) return watched;
    const was = data.turn === watched.turn ? watched : { ...UNWATCHED, turn: String(data.turn) };
    const text = String(data.text ?? '');
    return { ...was, said: was.said ? `${was.said}\n${text}` : text };
  }
  if (!watched.turn || data.turn !== watched.turn) return watched;
  if (topic === 'agent.turn.finished') {
    return { ...watched, ended: true, cost: typeof data.cost_usd === 'number' ? data.cost_usd : null };
  }
  return watched;
}
