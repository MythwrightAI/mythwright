// What the Pipelines page makes (card 1100): its table's New, and the same lines in its gear's panel. A pipeline that
// fills a table, Smart connect, and the ready-made ones where they are not on: Builds, tests and deploys (filled from
// what `measure` says, `measuring.tsx`) and Telemetry (Spans, Metrics and Logs from what an application sends over
// OpenTelemetry, `telemetry.tsx`). Once on, each is rows of the table like any other pipeline, with its row's actions;
// no switch stands in the page's head (the owner, 2026-12-07: "we should just see a table with actions").

import type { ComponentChildren } from 'preact';
import { attempt, toast } from '../store.ts';
import { smartConnect } from './connect.tsx';
import { editContract } from './fills.tsx';
import { MEASURING, measuringOn, switchMeasuring } from './measuring.tsx';
import type { Measuring } from './measuring.tsx';
import { offer } from './rowmenu.tsx';
import type { Offered } from './rowmenu.tsx';
import { signs } from './signs.tsx';
import type { Telemetry } from '../telemetry.ts';

/** What the page knows of its ready-made pipelines, and opens the Telemetry dialog with. */
export interface Ready {
  measuring: Measuring | null;
  telemetry: Telemetry | null;
  openTelemetry: () => void;
}

/** One thing the page makes: its words, a few words under them, its mark, and what it does. */
export interface Made {
  label: string;
  under?: string;
  mark: ComponentChildren;
  act: () => void;
}

/** Switches the ready-made Builds, Test runs and Deploys on, saying what was made. */
async function measure(project: string): Promise<void> {
  const now = await attempt(() => switchMeasuring(project, true));
  if (now) toast('Builds, Test runs and Deploys are on: each is filled from what measure says of the project.');
}

/** What the page makes, in order: the ready-made ones only where they are not on. */
export function madeHere(project: string, ready: Ready): Made[] {
  const made: Made[] = [
    { label: 'New pipeline that fills a table', mark: signs.plus(), act: () => editContract(project, null) },
    { label: 'Smart connect…', mark: signs.pipeline(), act: () => smartConnect(project) },
  ];
  if (ready.measuring && !measuringOn(ready.measuring)) {
    made.push({ label: MEASURING, under: 'Builds, Test runs and Deploys, filled from what measure says, each with its charts', mark: signs.pipeline(), act: () => void measure(project) });
  }
  if (ready.telemetry && !ready.telemetry.on) {
    made.push({ label: 'Telemetry…', under: 'Spans, Metrics and Logs, from what an application sends over OpenTelemetry', mark: signs.pipeline(), act: ready.openTelemetry });
  }
  return made;
}

/** The table's New: a menu of what the page makes, under the button pressed. */
export function newMenu(from: HTMLElement, project: string, ready: Ready): void {
  const box = from.getBoundingClientRect();
  const items: Offered[] = madeHere(project, ready).map((one, at) => ({ label: one.label, under: one.under, mark: one.mark, act: one.act, apart: at === 2 }));
  offer({ x: Math.max(8, Math.min(box.left, innerWidth - 300)), y: box.bottom + 4 }, items, { from, label: 'New pipeline', wide: 280 });
}
