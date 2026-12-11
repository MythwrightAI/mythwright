// A page's visuals, as the client reads them (`kernel::topics::visual`):
// what its topic holds of them, which is shown for words chosen or for a
// section, what the strip of details says of one, and what a visual and
// the page around it say to each other while it plays. Holds nothing of the
// page, so that its cases can read it.
//
// A visual plays as a motion graphic, told what to do and saying how it
// stands by the protocol a page in a frame is played by keys in
// (`simproto.ts`), as the words its agent was asked in say
// (`std/prompts/visualise.md`).

import { keyOf } from './anchored.ts';
import type { Anchor } from './anchors.ts';
import { pageOfLink } from './livepage.ts';
import type { Named } from './livepage.ts';

export interface Visual {
  id: string;
  /** `pick`: no visual, but why none were picked as the page was written, said once (`kernel::topics::visual::unpicked`); never made again. */
  kind: 'passage' | 'simulation' | 'pick';
  on: Anchor | null;
  heading: string;
  passage: string;
  file: string;
  /** The project it is a file of; empty for a page of no project, which keeps it as an attachment (`attached`). */
  project: string;
  /** The attachment of its page it is kept as, where the page is of no project; empty otherwise. */
  attached: string;
  agent: string;
  by: string;
  at: number;
  status: 'making' | 'made' | 'failed';
  why: string;
  madeBy: string;
  cost: number | null;
  asked: string;
  /** What it is to show and why that helps, where the page's writer named its passage. */
  shows: string;
}

const text = (value: unknown): string => (typeof value === 'string' ? value : '');

/** A visual a record keeps as JSON text, read; what is not JSON is nothing. */
const parsed = (one: unknown): unknown => {
  if (typeof one !== 'string') return one;
  try {
    return JSON.parse(one) as unknown;
  } catch {
    return null;
  }
};

/** The visuals a topic's `visuals` holds (each as JSON text, as a record keeps a list), in the order they were asked for; what is no visual is passed over. */
export function visualsOf(held: unknown): Visual[] {
  if (!Array.isArray(held)) return [];
  return held.map(parsed).flatMap((one): Visual[] => {
    if (!one || typeof one !== 'object') return [];
    const said = one as Record<string, unknown>;
    const id = text(said.id);
    if (!id) return [];
    const on = said.on && typeof said.on === 'object' && typeof (said.on as Anchor).quote === 'string' ? (said.on as Anchor) : null;
    const status = said.status === 'made' || said.status === 'failed' ? said.status : 'making';
    return [
      {
        id,
        kind: said.kind === 'simulation' || said.kind === 'pick' ? said.kind : 'passage',
        on,
        heading: text(said.heading),
        passage: text(said.passage),
        file: text(said.file),
        project: text(said.project),
        attached: text(said.attached),
        agent: text(said.agent),
        by: text(said.by),
        at: Number(said.at) || 0,
        status,
        why: text(said.why),
        madeBy: text(said.made_by),
        cost: typeof said.cost === 'number' ? said.cost : null,
        asked: text(said.asked),
        shows: text(said.shows),
      },
    ];
  });
}

/** The newest visual of these words, where one was asked for them: chosen again, they open it rather than ask again. */
export function ofWords(visuals: Visual[], anchor: Anchor): Visual | null {
  const key = keyOf(anchor);
  return [...visuals].reverse().find((one) => one.on !== null && keyOf(one.on) === key) ?? null;
}

/** The newest visual of a section, by its heading: a simulation first, then any of its words; what See it in action opens. */
export function ofSection(visuals: Visual[], heading: string): Visual | null {
  const wanted = heading.trim().toLowerCase();
  if (!wanted) return null;
  const of = [...visuals].reverse().filter((one) => one.status !== 'failed' && one.heading.trim().toLowerCase() === wanted);
  return of.find((one) => one.kind === 'simulation') ?? of[0] ?? null;
}

/** A line of what a visual is of, for its strip: its first words, at most `most` letters; a simulation's section, by its heading. */
export function lineOf(visual: Visual, most = 90): string {
  const of = visual.kind === 'simulation' ? visual.heading || visual.passage : visual.passage || visual.heading;
  const said = of.replace(/\s+/g, ' ').trim();
  return said.length > most ? `${said.slice(0, most - 1).trimEnd()}…` : said;
}

/** What a turn cost, said: dollars to the cent, and under a cent where it cost less; nothing where its program said none (0 is what one that says nothing of it reports). */
export function costSaid(cost: number | null): string {
  if (cost === null || cost <= 0) return '';
  return cost < 0.01 ? 'under a cent' : `$${cost.toFixed(2)}`;
}

/** Who makes or made it: the agent that did, the one asked, or the project's tutor. */
export function makerOf(visual: Visual): string {
  return visual.madeBy || visual.agent || 'the tutor';
}

/** What the drawer says while a visual is made, or why it was not. */
export function standing(visual: Visual): string {
  const what = visual.kind === 'simulation' ? 'a simulation' : 'a visual';
  if (visual.status === 'making') return `${makerOf(visual)} is making ${what} of “${lineOf(visual, 60)}”.`;
  if (visual.status === 'failed') return visual.why || `${what[0]!.toUpperCase()}${what.slice(1)} was not made.`;
  return '';
}

/** The line a visual is put in its page by: a link to its file, alone on its line, which a page draws running (`livepage.ts`). */
export function lineIn(visual: Visual): string {
  const what = visual.kind === 'simulation' ? 'Simulation' : 'Visual';
  const named = lineOf(visual, 50).replace(/[[\]]/g, '');
  return `[${what}: ${named}](/${encodeURIComponent(visual.project)}/repo/${visual.file.split('/').map(encodeURIComponent).join('/')})`;
}

/** The words of a section of a page's Markdown, by its heading: from under it to the next heading as great; nothing where there is no such heading. */
export function sectionOf(body: string, heading: string): string {
  const lines = body.split('\n');
  const wanted = heading.trim().toLowerCase();
  const at = lines.findIndex((line) => /^#{1,6}\s/.test(line) && line.replace(/^#+\s+/, '').trim().toLowerCase() === wanted);
  if (at < 0 || !wanted) return '';
  const level = /^#+/.exec(lines[at]!)![0].length;
  const end = lines.findIndex((line, nth) => nth > at && /^#{1,6}\s/.test(line) && /^#+/.exec(line)![0].length <= level);
  return lines.slice(at + 1, end < 0 ? undefined : end).join('\n');
}

/** The pages of a project a section links to, which See it in action opens where no visual was made for it: a simulator beside the ideas it puts to work. */
export function pagesOfSection(body: string, heading: string, project: string | null, origin: string): Named[] {
  const section = sectionOf(body, heading);
  return [...section.matchAll(/\]\(([^)\s]+)\)/g)].flatMap((link) => {
    const page = pageOfLink(link[1]!, { project, document: null }, origin);
    return page ? [page] : [];
  });
}

/** The play marks a page's passages have: one beside the words of each visual of a passage that was made. */
export function marksOf(visuals: Visual[]): { id: string; anchor: Anchor; line: string }[] {
  return visuals.flatMap((one) => (one.status === 'made' && one.on ? [{ id: one.id, anchor: one.on, line: lineOf(one, 60) }] : []));
}

/**
 * What a visual of a page whose project has the environments `names` is asked with, of the environment it is made
 * under: nothing where the daemon takes it itself (none, or the project's only one), the one `chosen` where it is one of
 * them, else `null`: the project has several, and somebody chooses first.
 */
export function underOf(names: string[], chosen: string | undefined): { environment?: string } | null {
  if (names.length < 2) return {};
  return chosen && names.includes(chosen) ? { environment: chosen } : null;
}
