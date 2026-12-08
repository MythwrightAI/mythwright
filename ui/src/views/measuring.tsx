// A project's ready-made Builds, Test runs and Deploys (cards 949 and 1100), each a table filled by a pipeline from
// what `measure` says of the project, with its charts. They are rows of the Pipelines page as any pipeline is: the
// table's New switches them on where they are not (`pipelinenew.tsx`), and a row's details take them away, paused with
// their rows kept (`pipelinedetails.tsx`); the page's head holds no switch (the owner, 2026-12-07: "we should just see
// a table with actions"). What is on is read once and again as the project's pipelines change (`record.*` of its
// `fills`), never by asking again on a timer.

import { useCallback, useEffect, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { useEvents } from '../ui.tsx';

/** What the daemon says of a project's measuring: each insight's pipeline by its name, and whether it is on. */
export interface Measuring {
  insights: { insight: string; name: string; table: string; on: boolean; set?: boolean }[];
  key: boolean;
}

const at = (project: string) => `/projects/${encodeURIComponent(project)}/insights`;

/** Switches every one of them on, or off (paused, their rows kept, the measuring key withdrawn). */
export const switchMeasuring = (project: string, on: boolean) => call<Measuring>('PUT', at(project), { on });

/** What the words of its offer say of all three. */
export const MEASURING = 'Builds, tests and deploys';

/** Whether every one of them is on. */
export const measuringOn = (said: Measuring | null): boolean => said !== null && said.insights.length > 0 && said.insights.every((one) => one.on);

/** The project's measuring, read as the page is drawn and again as a row of its pipelines changes; `null` until read. */
export function useMeasuring(project: string): Measuring | null {
  const [said, setSaid] = useState<Measuring | null>(null);
  // Read again at each of the three rows switched, the answers may come in another order: the last asked is what stands.
  const asked = useRef(0);
  const read = useCallback(() => {
    const mine = (asked.current += 1);
    void call<Measuring>('GET', at(project)).then(
      (now) => mine === asked.current && setSaid(now),
      () => mine === asked.current && setSaid(null),
    );
  }, [project]);
  useEffect(read, [read]);
  useEvents(['record.created', 'record.updated'], (event) => event.data?.project === project && event.data?.collection === 'fills' && read(), [read, project], read);
  return said;
}
