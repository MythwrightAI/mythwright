// New table from telemetry (card 1206, T3; `docs/design/telemetry-tables.md` §2.6): a table of the project's filled by a
// pipeline of its own from one signal of its telemetry, keeping what it is told: which services, a filter, the log level
// of a logs table, which fields are its columns and for how many days. Offered in the project's Telemetry, under the
// tables that fill from it, and by New table where the project's telemetry is on (`tablemade.tsx`). Made by setting its
// pipeline's contract (`PUT /api/fills/<project>`), which makes the table; then opened, with its gear at Telemetry,
// where what it keeps is changed after. At the most tables a signal may have (`tables_per_signal`), it says so before
// anything is asked, and the daemon refuses it again.

import { useState } from 'preact/hooks';
import { call } from '../api.ts';
import { collections, openTab, toast } from '../store.ts';
import { tabKey } from '../tab.ts';
import type { Tab } from '../tab.ts';
import { askTools } from '../tabletools.ts';
import { tableNamed } from '../tablemade.ts';
import type { Telemetry } from '../telemetry.ts';
import { conditionOf, ITEM_FIELDS, keepRefused, LOG_LEVELS, madeContract, roomFor, TELEMETRY_SIGNALS, valueHint, WORDS } from '../telemetrytables.ts';
import type { Condition, Signal } from '../telemetrytables.ts';
import { Modal, useFocus } from '../ui.tsx';

/** What the daemon said, without the marks a terminal reads commands by. */
const said = (refused: unknown) => (refused instanceof Error ? refused.message : String(refused)).replaceAll('`', '');

/** Why `signal` may have no table more, where it may not. */
export function fullSaid(said: Telemetry, signal: string): string | null {
  const most = said.tables_per_signal ?? 5;
  const set = said.tables.filter((one) => one.set);
  if (roomFor(set, signal, most).room) return null;
  const called = TELEMETRY_SIGNALS.find((one) => one.signal === signal)?.called ?? signal;
  return `${most} tables fill from ${called} already, the most this project's telemetry lets fill from one signal: each is a round of every batch it sends. Take one away, or raise the most here, in the project's Telemetry.`;
}

/** Opens the table `name` of `project` with its gear at Telemetry. */
export function openTelemetered(project: string, name: string): void {
  const tab: Tab = { kind: 'table', project, name };
  askTools(tabKey(tab), 'telemetry');
  openTab(tab);
}

/** The dialog that makes a table from `signal` (or one chosen in it) of `project`, whose telemetry `said` says. */
export function NewTelemetryTable({ project, called, said: telemetry, signal: given, made: placed, onClose }: { project: string; called: string; said: Telemetry; signal?: Signal; made?: (name: string) => Promise<void>; onClose: () => void }) {
  const [typed, setTyped] = useState('');
  const [signal, setSignal] = useState<Signal>(given ?? 'spans');
  const [services, setServices] = useState('');
  const [field, setField] = useState('');
  const [word, setWord] = useState('is');
  const [value, setValue] = useState('');
  const [level, setLevel] = useState('');
  const [days, setDays] = useState('7');
  const [columns, setColumns] = useState<string[]>([]);
  const [wrong, setWrong] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const input = useFocus<HTMLInputElement>();
  const names = (collections.value[project] ?? []).map((one) => one.name);
  const named = tableNamed(typed, names, called);
  const full = fullSaid(telemetry, signal);
  const offered = ITEM_FIELDS[signal];
  const chosen = columns.length ? columns : offered.map((one) => one.from);
  const filter: Condition | { wrong: string } | null = field.trim() === '' && value.trim() === '' ? null : conditionOf(field, word, value, signal);
  const why = typed.trim() === '' ? null : 'wrong' in named ? named.wrong : full ?? keepRefused(days) ?? (filter && 'wrong' in filter ? filter.wrong : null);
  const closed = typed.trim() === '' || why !== null || busy;
  const make = async (event: Event) => {
    event.preventDefault();
    if (closed || 'wrong' in named) return;
    setBusy(true);
    setWrong(null);
    const contract = madeContract(
      {
        name: typed,
        signal,
        project,
        services: services.split(','),
        conditions: filter && !('wrong' in filter) ? [filter] : [],
        columns: chosen,
        days: Number(days.trim()),
        level: signal === 'logs' ? level || null : null,
      },
      named.name,
    );
    try {
      const made = await call<{ said?: string[] }>('PUT', `/fills/${encodeURIComponent(project)}`, { contract });
      // What making it did beside: another logs table that keeps more from now.
      for (const one of made.said ?? []) toast(one.replaceAll('`', ''));
      // Made from a folder's New, it is put in that folder.
      await placed?.(named.name);
      onClose();
      openTelemetered(project, named.name);
    } catch (refused) {
      setBusy(false);
      setWrong(said(refused));
    }
  };
  const toggle = (from: string, on: boolean) => setColumns(on ? [...new Set([...chosen, from])] : chosen.filter((one) => one !== from));
  return (
    <Modal onClose={onClose} label="New table from telemetry">
      <h2>New table from telemetry</h2>
      <form class="stack rename-form telemetry-new" onSubmit={make}>
        <label>
          Table name
          <input ref={input} name="table-name" value={typed} onInput={(event) => (setTyped(event.currentTarget.value), setWrong(null))} />
        </label>
        <label>
          Fills from
          <select name="signal" value={signal} onChange={(event) => setSignal(event.currentTarget.value as Signal)}>
            {TELEMETRY_SIGNALS.map((one) => (
              <option key={one.signal} value={one.signal}>
                {one.called}
              </option>
            ))}
          </select>
        </label>
        <label>
          Services
          <input name="services" placeholder="Every service" value={services} onInput={(event) => setServices(event.currentTarget.value)} />
        </label>
        <fieldset class="telemetry-new-filter">
          <legend>Keeps only</legend>
          <input name="filter-field" aria-label="Field" placeholder="status" value={field} onInput={(event) => setField(event.currentTarget.value)} />
          <select name="filter-word" aria-label="How" value={word} onChange={(event) => setWord(event.currentTarget.value)}>
            {WORDS.map((one) => (
              <option key={one.word} value={one.word}>
                {one.says}
              </option>
            ))}
          </select>
          <input name="filter-value" aria-label="Value" placeholder={valueHint(word)} value={value} onInput={(event) => setValue(event.currentTarget.value)} />
        </fieldset>
        {signal === 'logs' && (
          <label>
            Log levels
            <select name="level" value={level} onChange={(event) => setLevel(event.currentTarget.value)}>
              <option value="">Every log the project keeps</option>
              {LOG_LEVELS.map((one) => (
                <option key={one} value={one}>
                  {one.toUpperCase()} and up
                </option>
              ))}
            </select>
          </label>
        )}
        <fieldset class="telemetry-new-columns">
          <legend>Columns</legend>
          {offered.map((one) => (
            <label key={one.from} class="telemetry-check">
              <input type="checkbox" name={`column-${one.from}`} checked={chosen.includes(one.from) || one.from === 'id'} disabled={one.from === 'id'} onChange={(event) => toggle(one.from, event.currentTarget.checked)} />
              {one.from}
            </label>
          ))}
        </fieldset>
        <label>
          Keep rows, in days
          <input name="keep" inputMode="numeric" value={days} onInput={(event) => setDays(event.currentTarget.value)} />
        </label>
        <p class="faint" style="margin:0;font-size:calc(12px * var(--size))">
          {why ?? 'Its own pipeline: a round of every batch the signal sends. Attributes, masking and more filters are added in its gear, at Telemetry.'}
        </p>
        {wrong && (
          <p role="alert" class="kept-wrong telemetry-new-wrong">
            {wrong}
          </p>
        )}
        <div class="row" style="justify-content:flex-end">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button class="primary" type="submit" disabled={closed}>
            {busy ? 'Making it…' : 'Make it'}
          </button>
        </div>
      </form>
    </Modal>
  );
}
