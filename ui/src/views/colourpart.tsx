// A view's Conditional colour, as Notion's is: opened from its line of the
// Tools panel's Details (`viewparts.tsx`), a line for each rule in order
// (its colour, its condition, whether it colours the row or a cell), each
// moved up or down by its arrows, opened to be changed and taken away by its
// ×, and a line to add another. A rule opened is its condition, drawn by the
// view filter's own editor (`FilterEditor`), what it colours (the whole row
// or one column's cell) and its colour, one of the theme's quiet set.
//
// The rules are held as the view's filter is (`useTuned`): what is chosen
// stands at once, and is a change to the view as any is, the reader's draft
// of a view everybody sees until saved for everybody (`drafted.tsx`). What
// a row comes to is worked out once a row, as rows are read (`useTint`).

import { useMemo } from 'preact/hooks';
import { begun, readerNow } from '../filtering.ts';
import { heading } from '../table.ts';
import type { Field, Row } from '../table.ts';
import { nextTint, ruleMoved, ruleSaid, TINT_NAMES, TINTS, tinter, whereSaid } from '../tinting.ts';
import type { Colouring, Tinted } from '../tinting.ts';
import { ColumnPick, FilterEditor } from './filtermenu.tsx';
import { signs } from './signs.tsx';
import type { Tuned } from './viewtune.tsx';

/**
 * What colours each row of a view, for a table with these fields: a function of a row, the same from one drawing to
 * the next while the rules and the columns are, so that a table drawn a window at a time works each row out once as
 * it is read and never at a frame; nothing where no rule colours anything.
 */
export function useTint(rules: Colouring[] | null | undefined, fields: Field[], say: (field: string, thing: string) => string): ((row: Row) => Tinted) | null {
  const key = JSON.stringify([rules ?? [], fields.map((field) => [field.name, field.kind, field.label_chosen ?? null])]);
  return useMemo(() => tinter(rules, fields, readerNow(), say), [key]);
}

/** A colour drawn small, as a rule's line and its choices show it. */
function Swatch({ colour }: { colour: string }) {
  return <span class={`tint-swatch tint-${colour}`} aria-hidden="true" />;
}

/** What a view is coloured by: its rules, each a line, and one to add another; or one rule, opened; or the columns to add one by. */
export function ColoursPart({ at, tune, open }: { at: string; tune: Tuned; open: (at: string) => void }) {
  const [, which] = at.split('/');
  const rules = tune.colours ?? [];
  const change = (next: Colouring[]) => tune.onColours?.(next);
  const latest = () => tune.now().colours;
  if (which === 'add') {
    return (
      <ColumnPick
        fields={tune.fields}
        label="Colour by"
        onPick={(field) => {
          const now = latest();
          change([...now, { ...begun(field), colour: nextTint(now) }]);
          open(`colours/${now.length}`);
        }}
      />
    );
  }
  const nth = which === undefined ? -1 : Number(which);
  const editing = rules[nth];
  if (editing) return <RuleEditor rule={editing} tune={tune} onChange={(next) => change(latest().map((one, k) => (k === nth ? next : one)))} onRemove={() => (change(latest().filter((_, k) => k !== nth)), open('colours'))} />;
  const said = (rule: Colouring) => ruleSaid(rule, tune.fields, tune.say);
  return (
    <div class="tools-part-lines">
      {rules.length === 0 && <p class="faint tools-said">No rule: nothing is coloured. A rule colours a {tune.what}, or one of its cells, where it meets the rule's condition; the first rule a {tune.what} meets colours it.</p>}
      {rules.map((rule, k) => (
        <div key={`${k}.${rule.field}`} class="tools-rule">
          <button type="button" class="ghost table-detail" data-line={`colours/${k}`} title={`${said(rule)}: ${whereSaid(rule, tune.fields).toLowerCase()} in ${rule.colour}`} onClick={() => open(`colours/${k}`)}>
            <span class="table-detail-mark" aria-hidden="true">
              <Swatch colour={rule.colour} />
            </span>
            <span class="truncate">
              {said(rule)} <span class="faint">· {whereSaid(rule, tune.fields)}</span>
            </span>
            <span class="table-detail-more" aria-hidden="true">
              {signs.on()}
            </span>
          </button>
          <button type="button" class="ghost icon" aria-label={`Move the rule ${said(rule)} up`} title="Up: before the rule above" disabled={k === 0} onClick={() => change(ruleMoved(latest(), k, k - 1))}>
            {signs.raise()}
          </button>
          <button type="button" class="ghost icon" aria-label={`Move the rule ${said(rule)} down`} title="Down: after the rule below" disabled={k === rules.length - 1} onClick={() => change(ruleMoved(latest(), k, k + 1))}>
            {signs.lower()}
          </button>
          <button type="button" class="ghost icon tools-condition-out" aria-label={`Remove the rule ${said(rule)}`} title="Remove" onClick={() => change(latest().filter((_, n) => n !== k))}>
            {signs.cross()}
          </button>
        </div>
      ))}
      <button type="button" class="ghost table-detail" data-line="colours/add" onClick={() => open('colours/add')}>
        <span class="table-detail-mark" aria-hidden="true">
          {signs.plus()}
        </span>
        <span class="truncate">Add a rule</span>
      </button>
    </div>
  );
}

/** One rule opened: its condition as a filter's is changed, what it colours, and its colour. */
function RuleEditor({ rule, tune, onChange, onRemove }: { rule: Colouring; tune: Tuned; onChange: (next: Colouring) => void; onRemove: () => void }) {
  const { colour, cell } = rule;
  return (
    <div class="tools-rule-editor">
      <FilterEditor
        fields={tune.fields}
        rows={tune.rows}
        say={tune.say}
        condition={{ field: rule.field, is: rule.is, ...(rule.value === undefined ? {} : { value: rule.value }) }}
        onChange={(next) => onChange({ ...next, colour, ...(cell ? { cell } : {}) })}
        onRemove={onRemove}
        what="colour rule"
      />
      <label class="tools-rule-where">
        <span class="faint">Colours</span>
        <select value={cell ?? ''} onChange={(event) => onChange({ ...withoutCell(rule), ...(event.currentTarget.value ? { cell: event.currentTarget.value } : {}) })}>
          <option value="">The whole {tune.what}</option>
          {tune.fields.map((field) => (
            <option key={field.name} value={field.name}>
              The {heading(field)} cell
            </option>
          ))}
        </select>
      </label>
      <fieldset class="tools-rule-colours">
        <legend>Colour</legend>
        <div class="tint-choices" role="radiogroup" aria-label="Colour">
          {TINTS.map((one) => (
            <button key={one} type="button" role="radio" aria-checked={one === colour} class="ghost tint-choice" onClick={() => onChange({ ...rule, colour: one })}>
              <Swatch colour={one} />
              {TINT_NAMES[one]}
            </button>
          ))}
        </div>
      </fieldset>
    </div>
  );
}

/** A rule as it colours the whole row. */
function withoutCell(rule: Colouring): Colouring {
  const { cell: _, ...rest } = rule;
  return rest;
}
