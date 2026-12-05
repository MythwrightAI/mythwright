// What Activity's Processes reads of the projects' pipelines, to say each
// on the process that runs it as the project's Pipelines page says it
// (card 901, `withPipelines`): the same reads the page makes, of those
// projects whose keepers are among the processes listed (`std/fills`,
// what keeps the pipelines that fill, and `std/pipeline`, what runs its
// triggers'): a project with neither has no pipeline. Read as the list of
// those projects changes, and again as a row of a project's `fills` or
// `triggers` changes, never on a timer.

import { useEffect, useMemo, useState } from 'preact/hooks';
import type { Instance } from '../api.ts';
import { tableCalled } from '../called.ts';
import { worn } from '../clock.ts';
import { unversioned } from '../conductors.ts';
import { coalesce } from '../events.ts';
import { FILLS_TABLE, readFills } from '../fills.ts';
import type { PipelinesRead } from '../pipelineprocesses.ts';
import { pipelineRows, rowIdOf, runningOf } from '../pipelinerows.ts';
import { FILLS, TRIGGERS, pipelinesOf } from '../pipelines.ts';
import { TRIGGERS_TABLE, pipelineNames } from '../pipelinesheld.ts';
import { collections } from '../store.ts';
import { useEvents } from '../ui.tsx';

/** Of each project among `processes` whose pipelines are kept, which keepers: what fills, what runs its triggers. */
export function keptOf(processes: readonly Pick<Instance, 'blueprint' | 'project'>[]): Record<string, { fills: boolean; runs: boolean }> {
  const kept: Record<string, { fills: boolean; runs: boolean }> = {};
  for (const one of processes) {
    const blueprint = unversioned(one.blueprint);
    if (!one.project || (blueprint !== FILLS && blueprint !== TRIGGERS)) continue;
    const was = kept[one.project] ?? { fills: false, runs: false };
    kept[one.project] = { fills: was.fills || blueprint === FILLS, runs: was.runs || blueprint === TRIGGERS };
  }
  return kept;
}

/** One project's pipelines, read as its page reads them, made the page's rows. */
async function readOne(project: string, kept: { fills: boolean; runs: boolean }): Promise<PipelinesRead> {
  const [fills, names] = await Promise.all([
    kept.fills ? readFills(project).catch(() => []) : Promise.resolve([]),
    kept.runs ? pipelineNames(project).catch(() => null) : Promise.resolve(null),
  ]);
  const running = names ? runningOf(pipelinesOf(names.ran, names.own).map((one) => one.name), names.starts, names.paused) : [];
  const called = (table: string) => tableCalled((collections.value[project] ?? []).find((one) => one.name === table) ?? { name: table });
  const { rows } = pipelineRows(fills, running, {}, called, [], worn.value.zone);
  return { rows, by: { fills: Object.fromEntries(fills.map((fill) => [rowIdOf('fill', fill.name), fill.instance])) } };
}

/** The pipelines of the projects whose keepers are among `processes`, by project: nothing until they are read. */
export function usePipelinesRead(processes: readonly Instance[] | null): Record<string, PipelinesRead> {
  const [read, setRead] = useState<Record<string, PipelinesRead>>({});
  const kept = keptOf(processes ?? []);
  const which = JSON.stringify(kept);
  const again = useMemo(
    () =>
      coalesce(() => {
        const asked = Object.entries(kept);
        void Promise.all(asked.map(async ([project, one]) => [project, await readOne(project, one)] as const)).then((all) => setRead(Object.fromEntries(all)));
      }, 150),
    [which],
  );
  useEffect(again, [again]);
  useEvents(['record.created', 'record.updated', 'record.removed'], (event) => {
    const of = event.data?.project;
    const table = event.data?.collection;
    if (typeof of === 'string' && of in kept && (table === FILLS_TABLE || table === TRIGGERS_TABLE)) again();
  }, [again, which]);
  return read;
}
