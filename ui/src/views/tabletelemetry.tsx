// A table's Telemetry (card 1206, T2; `docs/design/telemetry-tables.md` §2.2; the owner, 2026-12-09: "I imagined it being
// a table setting"): the part of a table's gear, for a table its pipeline fills from what an application sends over
// OpenTelemetry, that says and changes what the table keeps: which signal it fills from, which services, which other
// items (its filter), the lowest log level for a logs table, which fields and attributes are its columns and which of
// them it keeps masked or hashed, how many days it keeps a row, and what it costs. Each is a line of its pipeline's
// contract, sent whole as it is saved (`PUT /api/fills/<project>`), which holds from the next event. Who may send, the
// key and the project's redaction stay the project's (`views/telemetry.tsx`), linked from here.
//
// Read once and again as its pipeline's row or the project's telemetry setting changes; never on a timer.

import { useCallback, useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { Fill } from '../fills.ts';
import { covers } from '../holds.ts';
import { attempt, me, toast } from '../store.ts';
import type { Telemetry, TelemetryTable } from '../telemetry.ts';
import { readTelemetry } from '../telemetrycalls.ts';
import {
  ATTRIBUTES,
  columnOf,
  conditionOf,
  filtersOf,
  keepRefused,
  LOG_LEVELS,
  maskingOf,
  roundsADay,
  servicesOf,
  signalOf,
  TELEMETRY_SIGNALS,
  levelOfTable,
  valueHint,
  withColumn,
  withCondition,
  withKeep,
  withLevel,
  withMasking,
  withoutColumn,
  withoutCondition,
  withServices,
  WORDS,
} from '../telemetrytables.ts';
import type { Masking, TelemetryContract } from '../telemetrytables.ts';
import { Field, useEvents } from '../ui.tsx';
import { openTelemetrySettings } from './telemetry.tsx';

/** What makes a table's telemetry read again: a pipeline set, switched or taken away, or the project's setting changed. */
const HEARD = ['record.created', 'record.updated', 'record.removed', 'otlp.set'];

/** The project's tables that fill from its telemetry, read where `kept` (the table is kept by what fills it) and again as they change. */
export function useTelemetryTables(project: string, kept: boolean): Telemetry | null {
  const [said, setSaid] = useState<Telemetry | null>(null);
  const read = useCallback(() => {
    if (kept) void readTelemetry(project).then(setSaid, () => setSaid(null));
  }, [project, kept]);
  useEffect(read, [read]);
  useEvents(
    HEARD,
    (event) => event.data?.project === project && (event.topic === 'otlp.set' || event.data?.collection === 'fills') && read(),
    [read, project],
    read,
  );
  return said;
}

/** The line of a table's telemetry in the list of its gear: which signal, and what it keeps, in a few words. */
export function telemetryHint(table: TelemetryTable): string {
  const signal = TELEMETRY_SIGNALS.find((one) => one.signal === table.signal)?.called ?? table.signal;
  const keeps = table.keeps?.length ? `${table.keeps.length} ${table.keeps.length === 1 ? 'filter' : 'filters'}` : 'all';
  return [signal, keeps, table.days ? `${table.days} days` : null].filter(Boolean).join(' · ');
}

/** A count and its thing, one or many: `1 round`, `2 rows`. */
const counted = (count: number, thing: string) => `${count.toLocaleString('en')} ${thing}${count === 1 ? '' : 's'}`;

/** Whether whoever reads the page may change what a table keeps: set its pipeline, as the daemon asks. */
const mayChange = () => {
  const held = me.value?.principal.scopes ?? [];
  return covers(held, 'blueprints:run') && covers(held, 'records:write');
};

/** The Telemetry part of the gear of a table its pipeline `table.pipeline` fills from telemetry. */
export function TableTelemetry({ project, table }: { project: string; table: TelemetryTable }) {
  const [fill, setFill] = useState<Fill | null>(null);
  const [draft, setDraft] = useState<TelemetryContract | null>(null);
  const [events, setEvents] = useState(60);
  // The attribute keys the last request of each signal carried, offered as columns: keys, never values.
  const [keys, setKeys] = useState<Record<string, string[]>>({});
  const [busy, setBusy] = useState(false);
  const [wrong, setWrong] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const at = `/fills/${encodeURIComponent(project)}/${encodeURIComponent(table.pipeline)}`;
  const read = useCallback(() => {
    void call<Fill>('GET', at).then(
      (now) => {
        // What is being changed is let go of only once the contract itself is another version: a batch written beside
        // it reads its costs and the keys that came again, and leaves it.
        setFill((was) => {
          if (was?.version !== now.version) setDraft(null);
          return now;
        });
      },
      () => setFill(null),
    );
    void call<{ setting: { events_per_minute: number }; redacted: Record<string, { keys?: string[] } | null> }>('GET', `/otlp/${encodeURIComponent(project)}`).then(
      (said) => {
        setEvents(said.setting.events_per_minute);
        setKeys(Object.fromEntries(Object.entries(said.redacted ?? {}).map(([signal, last]) => [signal, last?.keys ?? []])));
      },
      () => {},
    );
  }, [at, project]);
  useEffect(read, [read]);
  // Its contract set again, the project's setting changed, or a batch written into it (its costs, the keys that came).
  useEvents(
    ['record.updated', 'otlp.set', 'project.fill.items'],
    (event) => event.data?.project === project && (event.topic !== 'project.fill.items' || event.data?.table === table.table) && read(),
    [read, project, table.table],
    read,
  );
  const kept = fill?.contract as TelemetryContract | null | undefined;
  if (!fill || !kept) return <p class="faint table-telemetry">Reading what {table.pipeline} keeps</p>;
  const now = draft ?? kept;
  const changed = draft !== null && JSON.stringify(draft) !== JSON.stringify(kept);
  const may = mayChange();
  const change = (next: TelemetryContract) => {
    setDraft(next);
    setWrong(null);
    setSaved(false);
  };
  const save = async () => {
    setBusy(true);
    const done = await attempt(() => call<{ said: string[] }>('PUT', `/fills/${encodeURIComponent(project)}`, { contract: now }));
    setBusy(false);
    // What setting it did beside: a column given, another logs table that keeps more from now.
    for (const one of done?.said ?? []) toast(one.replaceAll('`', ''));
    if (done) {
      setSaved(true);
      read();
    }
  };
  const signal = signalOf(now);
  const called = TELEMETRY_SIGNALS.find((one) => one.signal === signal)?.called ?? signal ?? 'telemetry';
  return (
    <section class="table-telemetry stack" aria-label="Telemetry">
      <p class="faint">
        {table.pipeline} is filled from what an application sends over OpenTelemetry. What it keeps is set here, and holds from the next batch. Who may send, the key and
        what is always masked first are the project's.{' '}
        <button type="button" class="ghost link table-telemetry-project" onClick={() => openTelemetrySettings(project)}>
          Telemetry in the project's Settings ›
        </button>
      </p>
      <Field label="Fills from">
        <p class="table-telemetry-signal">
          {called}, as they come to <code>/api/otlp/{project}</code>
        </p>
      </Field>
      <ServicesLine contract={now} may={may} onChange={change} />
      <FiltersLine contract={now} may={may} onChange={change} />
      {signal === 'logs' && <LevelLine contract={now} may={may} onChange={change} />}
      <ColumnsLine contract={now} may={may} onChange={change} onWrong={setWrong} seen={signal ? (keys[signal] ?? []) : []} />
      <KeepLine contract={now} may={may} onChange={change} />
      <Field label="Costs">
        <p class="table-telemetry-costs">
          A round of each batch {called.toLowerCase()} send, whatever it keeps: {roundsADay(events).toLocaleString('en')} a day at most at {events} a minute.{' '}
          Today: {counted(fill.steps.source.today, 'round')}, {counted(fill.steps.writes.added, 'row')} added and {fill.steps.writes.changed.toLocaleString('en')} changed.
        </p>
      </Field>
      {wrong && (
        <p class="error table-telemetry-wrong" role="alert">
          {wrong}
        </p>
      )}
      {may && (
        <div class="row table-telemetry-acts">
          <button type="button" class="primary table-telemetry-save" disabled={!changed || busy} onClick={() => void save()}>
            {busy ? 'Saving…' : 'Save'}
          </button>
          {changed && (
            <button type="button" class="ghost" onClick={() => setDraft(null)}>
              Undo changes
            </button>
          )}
          {saved && !changed && <span class="faint table-telemetry-saved">Saved: it holds from the next batch.</span>}
        </div>
      )}
    </section>
  );
}

interface LineProps {
  contract: TelemetryContract;
  may: boolean;
  onChange: (next: TelemetryContract) => void;
}

/** Which services it keeps: every one, or those listed. */
function ServicesLine({ contract, may, onChange }: LineProps) {
  const services = servicesOf(contract);
  const [typed, setTyped] = useState<string | null>(null);
  const shown = typed ?? services.join(', ');
  return (
    <Field label="Services">
      {may ? (
        <input
          class="table-telemetry-services"
          name="services"
          placeholder="Every service"
          value={shown}
          onInput={(event) => setTyped(event.currentTarget.value)}
          onChange={(event) => {
            onChange(withServices(contract, event.currentTarget.value.split(',')));
            setTyped(null);
          }}
        />
      ) : (
        <p>{services.length ? services.join(', ') : 'Every service'}</p>
      )}
      <span class="faint">Each service by its name, a comma between; none for every one.</span>
    </Field>
  );
}

/** Which other items it keeps: each condition, taken away by its ×; a new one made of three boxes. */
function FiltersLine({ contract, may, onChange }: LineProps) {
  const filters = filtersOf(contract);
  const [adding, setAdding] = useState(false);
  const [field, setField] = useState('');
  const [word, setWord] = useState('is');
  const [value, setValue] = useState('');
  const [wrong, setWrong] = useState<string | null>(null);
  const add = () => {
    const made = conditionOf(field, word, value, signalOf(contract));
    if ('wrong' in made) return setWrong(made.wrong);
    onChange(withCondition(contract, made));
    setAdding(false);
    setField('');
    setValue('');
    setWrong(null);
  };
  return (
    <Field label="Keeps only">
      <ul class="table-telemetry-filters">
        {filters.length === 0 && <li class="faint">Every item that comes</li>}
        {filters.map((one) => (
          <li key={one.at}>
            <span>{one.said}</span>
            {may && (
              <button type="button" class="ghost icon table-telemetry-unfilter" aria-label={`Take away ${one.said}`} title="Take it away" onClick={() => onChange(withoutCondition(contract, one.at))}>
                ×
              </button>
            )}
          </li>
        ))}
      </ul>
      {may && !adding && (
        <button type="button" class="ghost table-telemetry-filter" onClick={() => setAdding(true)}>
          + Filter
        </button>
      )}
      {adding && (
        <div class="table-telemetry-adding stack">
          <input name="filter-field" aria-label="Field" placeholder="status, route, attributes.customer.tier" value={field} onInput={(event) => setField(event.currentTarget.value)} />
          <select name="filter-word" aria-label="How" value={word} onChange={(event) => setWord(event.currentTarget.value)}>
            {WORDS.map((one) => (
              <option key={one.word} value={one.word}>
                {one.says}
              </option>
            ))}
          </select>
          <input name="filter-value" aria-label="Value" placeholder={valueHint(word)} value={value} onInput={(event) => setValue(event.currentTarget.value)} />
          {wrong && <p class="error">{wrong}</p>}
          <div class="row">
            <button type="button" class="table-telemetry-filter-add" onClick={add}>
              Add filter
            </button>
            <button type="button" class="ghost" onClick={() => setAdding(false)}>
              Cancel
            </button>
          </div>
        </div>
      )}
    </Field>
  );
}

/** The least severe log a logs table keeps. */
function LevelLine({ contract, may, onChange }: LineProps) {
  const level = levelOfTable(contract) ?? '';
  return (
    <Field label="Log levels">
      <select name="level" class="table-telemetry-level" disabled={!may} value={level} onChange={(event) => onChange(withLevel(contract, event.currentTarget.value || null))}>
        <option value="">Every log the project keeps</option>
        {LOG_LEVELS.map((one) => (
          <option key={one} value={one}>
            {one.toUpperCase()} and up
          </option>
        ))}
      </select>
      <span class="faint">The project keeps what its least severe table asks for, so a table at INFO has the others keep only what they say.</span>
    </Field>
  );
}

/** Its columns, each with what it is read from and whether it is kept masked or hashed; an attribute added by its key. */
function ColumnsLine({ contract, may, onChange, onWrong, seen }: LineProps & { onWrong: (wrong: string | null) => void; seen: string[] }) {
  const [key, setKey] = useState('');
  const kept = new Set(contract.fields.map((one) => one.from));
  const offered = seen.filter((one) => !kept.has(`${ATTRIBUTES}.${one}`));
  const key_ = contract.sync.key;
  const attribute = () => {
    const named = key.trim();
    if (named === '') return;
    const made = withColumn(contract, `${ATTRIBUTES}.${named}`, columnOf(named));
    if ('wrong' in made) return onWrong(made.wrong);
    onChange(made);
    setKey('');
  };
  return (
    <Field label="Columns">
      <ul class="table-telemetry-columns">
        {contract.fields.map((one) => (
          <li key={one.to}>
            <span class="grow">
              {one.to}
              {one.from !== one.to && <span class="faint"> ({one.from.replace(`${ATTRIBUTES}.`, '')})</span>}
            </span>
            {one.kind === 'text' && one.to !== key_ && (
              <select
                aria-label={`How ${one.to} is kept`}
                class="table-telemetry-masking"
                disabled={!may}
                value={maskingOf(contract, one.to)}
                onChange={(event) => onChange(withMasking(contract, one.to, event.currentTarget.value as Masking))}
              >
                <option value="">As it comes</option>
                <option value="mask">Masked</option>
                <option value="hash">Hashed</option>
              </select>
            )}
            {may && one.to !== key_ && contract.fields.length > 2 && (
              <button type="button" class="ghost icon" aria-label={`Stop writing ${one.to}`} title="Stop writing it: what was written stays" onClick={() => onChange(withoutColumn(contract, one.to))}>
                ×
              </button>
            )}
          </li>
        ))}
      </ul>
      {may && (
        <div class="row table-telemetry-attribute">
          <input name="attribute" aria-label="Attribute" placeholder="customer.tier" list="table-telemetry-keys" value={key} onInput={(event) => setKey(event.currentTarget.value)} onKeyDown={(event) => event.key === 'Enter' && attribute()} />
          <button type="button" class="ghost table-telemetry-attribute-add" disabled={key.trim() === ''} onClick={attribute}>
            + Attribute
          </button>
          <datalist id="table-telemetry-keys">
            {offered.map((one) => (
              <option key={one} value={one} />
            ))}
          </datalist>
        </div>
      )}
      {may && offered.length > 0 && <span class="faint table-telemetry-seen">Came in the last batch: {offered.join(', ')}</span>}
      <span class="faint">An attribute is kept as the project's redaction left it: what it masks is never a column's value. Masked or hashed here, a column is hidden further in this table alone.</span>
    </Field>
  );
}

/** How many days a row not written since is kept. */
function KeepLine({ contract, may, onChange }: LineProps) {
  const days = contract.keep?.days;
  const [typed, setTyped] = useState<string | null>(null);
  const shown = typed ?? (days === undefined ? '' : String(days));
  const wrong = typed !== null ? keepRefused(typed) : null;
  return (
    <Field label="Keep rows, in days">
      {may ? (
        <input
          class="table-telemetry-keep"
          name="keep"
          inputMode="numeric"
          placeholder="For ever"
          value={shown}
          onInput={(event) => {
            const now = event.currentTarget.value;
            setTyped(now);
            if (keepRefused(now) === null) onChange(withKeep(contract, Number(now.trim())));
          }}
        />
      ) : (
        <p>{days === undefined ? 'For ever' : `${days} days`}</p>
      )}
      {wrong && <span class="error">{wrong}</span>}
      <span class="faint">A row not written for so long goes to the Trash on the project's night, and from there after a day.</span>
    </Field>
  );
}
