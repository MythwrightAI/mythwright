// Which items a table filled from telemetry keeps, drawn with the client's filter builder (card 1227, `filtergroup.tsx`):
// its `[source] where`, beside which services and which log level, as rules joined by and or by or, in groups. A rule is
// three boxes, as before: the item's field (`status`, `route`, `attributes.customer.tier`), how it is held (is, is not,
// starts with, is one of, is at least, is at most) and what it is given. A rule whose boxes say nothing a condition can be
// yet is kept as its field alone, with why under it, and the table's Save and New table's Create wait for it
// (`unfinished`). Drawn in a table's Telemetry (`tabletelemetry.tsx`) and in New table from telemetry (`telemetrynew.tsx`).

import { useState } from 'preact/hooks';
import { boxesOf, conditionOf, conditionSaid, valueHint, WORDS } from '../telemetrytables.ts';
import type { Condition, Part, Signal } from '../telemetrytables.ts';
import type { Join } from '../filtergroups.ts';
import { GroupEditor } from './filtergroup.tsx';

/** One rule: the three boxes, what they come to given as they are typed, and why not where they come to no condition. */
export function TelemetryRule({ rule, signal, onChange, at }: { rule: Condition; signal: Signal | null; onChange: (next: Condition) => void; at: string }) {
  // What was typed, and the rule it gave: a rule given otherwise from outside (Undo, a line removed above it) is shown as
  // it is. Worked out as it is drawn, never in an effect, which may run after the next key and undo it.
  const [typedOf, setTyped] = useState<{ boxes: { field: string; word: string; value: string }; wrong: string | null; gave: string } | null>(null);
  const now = JSON.stringify(rule);
  const mine = typedOf !== null && typedOf.gave === now;
  const boxes = mine ? typedOf.boxes : boxesOf(rule);
  const wrong = mine ? typedOf.wrong : null;
  const typed = (next: { field: string; word: string; value: string }) => {
    const made = conditionOf(next.field, next.word, next.value, signal);
    const given: Condition = 'wrong' in made ? { field: next.field.trim() } : made;
    setTyped({ boxes: next, wrong: 'wrong' in made ? made.wrong : null, gave: JSON.stringify(given) });
    onChange(given);
  };
  return (
    <div class="telemetry-rule" data-rule={at}>
      <div class="row telemetry-rule-boxes">
        <input name="filter-field" aria-label={`Field of rule ${at}`} placeholder="status, route, attributes.customer.tier" value={boxes.field} onInput={(event) => typed({ ...boxes, field: event.currentTarget.value })} />
        <select name="filter-word" aria-label={`How rule ${at} holds`} value={boxes.word} onChange={(event) => typed({ ...boxes, word: event.currentTarget.value })}>
          {WORDS.map((one) => (
            <option key={one.word} value={one.word}>
              {one.says}
            </option>
          ))}
        </select>
        <input name="filter-value" aria-label={`Value of rule ${at}`} placeholder={valueHint(boxes.word)} value={boxes.value} onInput={(event) => typed({ ...boxes, value: event.currentTarget.value })} />
      </div>
      {wrong && <p class="error telemetry-rule-wrong">{wrong}</p>}
    </div>
  );
}

/** The builder of which items a table keeps: its lines, how they are joined, each a rule of three boxes or a group. */
export function TelemetryFilter({ join, parts, signal, disabled = false, onChange }: { join: Join; parts: Part[]; signal: Signal | null; disabled?: boolean; onChange: (join: Join, parts: Part[]) => void }) {
  return (
    <div class="telemetry-filter">
      <GroupEditor<Condition>
        join={join}
        parts={parts}
        disabled={disabled}
        none="Every item that comes"
        fresh={() => ({ field: '' })}
        leaf={(rule, change, at) => (disabled ? <span class="telemetry-rule-said">{conditionSaid(rule)}</span> : <TelemetryRule rule={rule} signal={signal} onChange={change} at={at} />)}
        onChange={onChange}
      />
    </div>
  );
}
