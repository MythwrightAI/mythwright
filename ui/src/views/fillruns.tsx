// A pipeline's Runs in its drawer (card 1099): one table of what each round wrote, laid out, filtered, sorted and kept
// under names by the one table view as any table is (`fillruns.ts` makes its rows and columns). The rounds are read a
// window at a time from `GET /fills/{project}/{name}/rounds`, the rows drawn as the first window comes and the rest
// read after it; read again as the Pipelines page reads the pipeline again (`pipelinesNow`, which follows the rounds'
// runs as each begins and ends, and its rows as they change), never on a timer. A round's Diff opens what it wrote, its
// Run its run; a round's rows folded past a few are opened from the line that says how many more.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { shown } from '../fills.ts';
import type { Fill } from '../fills.ts';
import { actOf, beforeOf, FAILED, heldIn, folded, KEPT, NOTHING, ownFields, roundOf, runFields, runRows, runsList, runWidths, titleOf, underRound, WINDOW_READ, WROTE } from '../fillruns.ts';
import type { RoundRead, Window } from '../fillruns.ts';
import { KEPT_HERE, listTable } from '../listviews.ts';
import { collections } from '../store.ts';
import type { Row } from '../table.ts';
import { showDiff } from './fills.tsx';
import { Laid, ViewsHead, useViews } from './laid.tsx';
import { listPressed } from './pressed.tsx';
import { placeFrom } from './sametab.tsx';
import { pipelinesNow } from './pipelinedrawer.tsx';
import { Shown } from './table.tsx';

/** The most windows of a pipeline's rounds read: as many as the daemon reads of its runs. */
const WINDOWS = 10;

/** Opens the Runs of `name` in the drawer, following the pipeline as the Pipelines page reads it again. */
export function RunsOf({ project, name, within }: { project: string; name: string; within: string | null | undefined }) {
  const fill = pipelinesNow.value?.project === project ? pipelinesNow.value.fills.find((one) => one.name === name) : undefined;
  if (!fill) return <p class="faint">This pipeline is no longer here.</p>;
  return <RunsTable project={project} fill={fill} within={within} />;
}

function RunsTable({ project, fill, within }: { project: string; fill: Fill; within: string | null | undefined }) {
  const [read, setRead] = useState<Window | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [opened, setOpened] = useState<ReadonlySet<string>>(new Set());
  const asked = useRef(0);
  // What says a round began or ended, or its rows changed: the latest round as the page read it, and how many.
  const latest = fill.rounds[0];
  const moved = `${latest?.run ?? ''} ${latest?.status ?? ''} ${fill.rounds.length} ${fill.version}`;
  useEffect(() => {
    const mine = (asked.current += 1);
    const at = (after: string | null) => `/fills/${encodeURIComponent(project)}/${encodeURIComponent(fill.name)}/rounds?limit=${WINDOW_READ}${after === null ? '' : `&after=${encodeURIComponent(after)}`}`;
    void (async () => {
      let got: Window | null = null;
      for (let n = 0; n < WINDOWS && (!got || got.more); n += 1) {
        const next: Window = await call<Window>('GET', at(got?.rounds.at(-1)?.run ?? null));
        if (mine !== asked.current) return;
        got = got ? { ...next, rounds: [...got.rounds, ...next.rounds] } : next;
        setRead(got);
        if (next.rounds.length === 0) break;
      }
    })().catch((error: unknown) => mine === asked.current && setFailed(error instanceof Error ? error.message : String(error)));
  }, [project, fill.name, moved]);
  const table = (collections.value[project] ?? []).find((one) => one.name === (read?.fills ?? fill.contract?.fills));
  const rounds: readonly RoundRead[] = read?.rounds ?? [];
  // The columns that stand first are those the rounds wrote values in, as they are read.
  const held = useMemo(() => heldIn(rounds), [rounds]);
  const heldSaid = [...held].sort().join('\n');
  const fields = useMemo(() => runFields(table?.fields ?? null, held), [table, heldSaid]);
  const called = titleOf(table?.fields ?? null);
  const rows = useMemo(() => runRows(rounds, opened, called), [rounds, opened, called]);
  const list = runsList(fill.name);
  const of = useMemo(() => listTable(project, list, fields, { name: 'Runs', kind: 'table', widths: runWidths(table?.fields ?? null, held) }), [project, list, fields]);
  const views = useViews(project, of, list, 'table', KEPT_HERE);
  // A changed row's cell says what it was before to whoever points at it.
  const drawnBy = useMemo(() => {
    const drawn: Record<string, (row: Row) => preact.ComponentChildren> = {};
    for (const one of ownFields(table?.fields ?? null, held)) {
      drawn[one.name] = (row) => {
        const value = row.data[one.name];
        const before = beforeOf(rounds, row);
        // A round's quiet line (nothing written, failed, not the reader's) and the line of its rows folded say so plainly.
        const wrote = row.data[WROTE];
        if (one.name === called && (wrote === NOTHING || wrote === KEPT || folded(row))) return <span class="faint run-quiet">{String(value ?? '')}</span>;
        if (one.name === called && wrote === FAILED) return <span class="pipeline-step-why">{String(value ?? '')}</span>;
        const cell = <Shown field={one} value={value} people={[]} />;
        if (!before || !(one.name in before)) return cell;
        return (
          <span class="run-changed" title={`Was ${shown(before[one.name])}`}>
            {cell}
          </span>
        );
      };
    }
    return drawn;
  }, [table, rounds, called, heldSaid]);
  // Diff and Run, of the round a row is of.
  useEffect(() => {
    const at = `${project}/${list}`;
    listPressed.set(at, async (_field, row, which) => {
      const round = rounds.find((one) => one.run === roundOf(row));
      if (!round) return;
      if (actOf(which) === 'diff') return showDiff(fill.name, round);
      placeFrom({ kind: 'run', id: round.run }, within);
    });
    return () => void listPressed.delete(at);
  }, [project, list, rounds, within]);
  if (failed) return <p class="faint">{failed}</p>;
  if (!read) return <p class="faint">Reading its runs</p>;
  if (rounds.length === 0) return <p class="faint">No rounds yet: nothing it hears has been said since it was set.</p>;
  return (
    <div class="pipeline-runs">
      <div class="view-head">
        <ViewsHead views={views} rows={rows} what="row" />
      </div>
      <div class="table-body">
        <Laid
          views={views}
          fields={fields}
          rows={rows}
          people={[]}
          what="row"
          byHand={false}
          under={underRound}
          drawnBy={drawnBy}
          onOpen={(row) => {
            if (folded(row)) return setOpened(new Set([...opened, roundOf(row)]));
            const round = rounds.find((one) => one.run === roundOf(row));
            if (round) showDiff(fill.name, round);
          }}
        />
      </div>
      {read.more && <p class="faint pipeline-runs-more">The latest {rounds.length.toLocaleString()} rounds.</p>}
    </div>
  );
}
