// A relation shown on the rows it names as a small chart (card 886,
// `shownchart.ts`): in a row's drawer and among a page's properties, the
// rows that name it drawn as a view's chart is (`Panels`), a panel for each
// number so that each has its own y axis, a point pressed opening its row;
// and, in the relation's column menu, Shown as, where it is chosen: listed
// or a chart, its kind, what it goes along and what goes up. Each choice is
// said to the daemon (`shown_chart` of the field), which keeps it with the
// column for everybody.

import type { ComponentChildren } from 'preact';
import { useMemo } from 'preact/hooks';
import { changedChart, chartColumns, choiceFor, heldFor } from '../chartviews.ts';
import { plotted } from '../charts.ts';
import { showChart } from '../shaped.ts';
import { apart, SHOWN_KINDS, shownGuess, shownOffers } from '../shownchart.ts';
import { collections } from '../store.ts';
import { heading } from '../table.ts';
import type { ChartSaid, Field, Row } from '../table.ts';
import { Legend, Panels } from './charted.tsx';
import type { Choosing } from './iconpicker.tsx';
import { asked, ShapeMark } from './shaping.tsx';

/** How tall each panel of a small chart is. */
const SMALL = 150;

/** The rows that name a row, drawn as the relation's chart says; `onOpen` opens one pressed. */
export function NamedChart({ fields, said, rows, label, onOpen }: { fields: Field[]; said: ChartSaid; rows: Row[]; label: string; onOpen: (row: Row) => void }) {
  const columns = useMemo(() => chartColumns(fields, rows, said), [rows, fields, JSON.stringify(said)]);
  const choice = choiceFor(said, columns);
  const plot = useMemo(() => apart(plotted(columns, choice)), [columns, JSON.stringify(choice)]);
  if (plot.panels.length === 0 || plot.labels.length === 0) return <span class="doc-prop-empty">{rows.length === 0 ? 'Empty' : 'Nothing of these rows is a number to draw'}</span>;
  return (
    <div class="named-chart" role="group" aria-label={`${label} as a chart`} data-kind={choice.kind}>
      {/* Each panel is one column, named by its title: a legend is for the values of a column it is coloured by. */}
      {plot.colour && <Legend plot={plot} kind={choice.kind} />}
      <Panels plot={plot} kind={choice.kind} log={choice.log} tall={false} small={SMALL} onPick={(at) => rows[at] && onOpen(rows[at])} held={heldFor(said)} />
    </div>
  );
}

/** One line of the menu that is chosen or not: a tick where it is. */
function Pick({ on, words, role, says, onPick }: { on: boolean; words: string; role: 'menuitemradio' | 'menuitemcheckbox'; says?: string; onPick: () => void }) {
  return (
    <button type="button" class="headmenu-line headmenu-shown-pick" role={role} aria-checked={on} title={says} onClick={onPick}>
      <span class="headmenu-tick">{on && <ShapeMark of="on" />}</span>
      <span class="grow truncate">{words}</span>
    </button>
  );
}

/**
 * Shown as, of a relation shown on the rows it names (the column menu's, `headmenu.tsx`): as a list of them, or as a
 * chart, and of the chart its kind, the column it goes along and those that go up, each a line of the menu.
 */
export function ShownAs({ of, field, back }: { of: Choosing; field: Field; back: (words: string) => ComponentChildren }) {
  const fields = (collections.value[of.project] ?? []).find((one) => one.name === of.name)?.fields ?? [];
  const said = field.shown_chart ?? null;
  const { along, up } = shownOffers(fields, field.name);
  const guess = shownGuess(fields, field.name);
  const set = (chart: ChartSaid | null) => void asked(of, () => showChart(of.project, of.name, field.name, chart));
  const change = (part: Partial<ChartSaid>) => set(changedChart(said, fields, part));
  const y = said?.y ?? [];
  return (
    <>
      {back('Shown as')}
      <p class="headmenu-note faint">How each row it names shows the rows that name it, for everybody</p>
      <Pick on={!said} words="A list" role="menuitemradio" says="A chip for each row that names it, pressed to open it" onPick={() => said && set(null)} />
      <Pick on={!!said} words="A chart" role="menuitemradio" says={guess ? 'The rows that name it drawn as a small chart' : 'No column of this table is a number to draw'} onPick={() => !said && guess && set(guess)} />
      {said && (
        <>
          <div class="headmenu-rule" role="separator" />
          <div class="headmenu-heading faint">Kind</div>
          {SHOWN_KINDS.map((one) => (
            <Pick key={one.id} on={(said.kind ?? 'lines') === one.id} words={one.name} role="menuitemradio" onPick={() => change({ kind: one.id })} />
          ))}
          <div class="headmenu-heading faint">Along</div>
          {along.map((one) => (
            <Pick key={one.name} on={said.x === one.name} words={heading(one)} role="menuitemradio" onPick={() => change({ x: one.name, y: y.filter((name) => name !== one.name) })} />
          ))}
          <div class="headmenu-heading faint">Up</div>
          {up
            .filter((one) => one.name !== said.x)
            .map((one) => {
              const on = y.includes(one.name);
              return <Pick key={one.name} on={on} words={heading(one)} role="menuitemcheckbox" says={on && y.length === 1 ? 'A chart draws one number at least' : undefined} onPick={() => (on ? y.length > 1 && change({ y: y.filter((name) => name !== one.name) }) : change({ y: [...y, one.name] }))} />;
            })}
        </>
      )}
    </>
  );
}
