// Smart connect in the client (card 808, `connect.ts`): a file of a project
// made a table once. Opened from a project's New… › Table from a file…, a
// project's Pipelines page, and the line in the inbox that says a proposal
// waits (`connect:<instance>`), in the drawer:
//
//   choose    a file of the project that can be connected, or one from this
//             computer (put in the project's `imports/` first); what the agent
//             is sent (the names and 20 rows, or the names alone); Connect
//   follow    where it stands, read once and again as its run says something
//             of it (its steps, its run ending, what smart connect says),
//             never on a timer
//   review    while it waits: the file in a line, each column with the kind
//             guessed, who proposed what and what they changed of the guess,
//             the contract as text to change; Approve (a change that does not
//             check is refused in its sentence, nothing made) or Decline
//   report    what it came to: rows added, what was left out and why, the
//             table to open
//
// Whoever may not decide it is shown it and no buttons: the daemon says why.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { ApiError, api, bringFile } from '../api.ts';
import { IMPORTS, ask, connectable, decide, kindWords, proposedBy, readConnect, readWords, stageWords } from '../connect.ts';
import type { Connect } from '../connect.ts';
import { coalesce } from '../events.ts';
import { drawer, me, openTab } from '../store.ts';
import type { Drawer } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { classes } from '../util.ts';

const sentence = (wrong: unknown) => (wrong instanceof ApiError || wrong instanceof Error ? wrong.message : String(wrong)).replaceAll('`', '');

function open(title: string, body: Drawer['body']): void {
  drawer.value = { title, body };
}

/** Opens the drawer to choose a file of `project` to make a table of. */
export function smartConnect(project: string): void {
  open('Smart connect', () => <Choose project={project} />);
}

/** Opens the drawer at one file being connected. */
export function showConnect(instance: string): void {
  open('Smart connect', () => <Following key={instance} instance={instance} />);
}

function Choose({ project }: { project: string }) {
  const [files, setFiles] = useState<string[] | null>(null);
  const [path, setPath] = useState('');
  const [namesOnly, setNamesOnly] = useState(false);
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    void api.tree(project).then(
      (entries) => setFiles(entries.filter((one) => !one.dir && connectable(one.path)).map((one) => one.path).sort()),
      () => setFiles([]),
    );
  }, [project]);
  const go = async (chosen: string) => {
    setBusy(true);
    setWrong('');
    try {
      const asked = await ask(project, chosen, namesOnly);
      showConnect(asked.instance);
    } catch (refused) {
      setWrong(sentence(refused));
      setBusy(false);
    }
  };
  const picked = async (input: HTMLInputElement) => {
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    setBusy(true);
    setWrong('');
    try {
      const brought = await bringFile(project, IMPORTS, file, () => {});
      setPath(brought.path);
      setFiles((was) => [...new Set([...(was ?? []), brought.path])].sort());
    } catch (refused) {
      setWrong(sentence(refused));
    }
    setBusy(false);
  };
  return (
    <div class="connect-form stack">
      <p class="faint">
        A file becomes a table, once. An agent of the project proposes how; you see what it proposes before anything is made, and the table is yours to change afterwards.
      </p>
      <label>
        File
        <select value={path} aria-label="File" onChange={(event) => setPath(event.currentTarget.value)}>
          <option value="">{files === null ? 'Reading its files' : files.length ? 'Choose a file' : 'No CSV or JSON file in this project'}</option>
          {(files ?? []).map((one) => (
            <option key={one} value={one}>
              {one}
            </option>
          ))}
        </select>
      </label>
      <label class="ghost connect-upload">
        Or choose one from this computer
        <input type="file" accept=".csv,.tsv,.json,.jsonl,.ndjson,.txt" disabled={busy} onChange={(event) => void picked(event.currentTarget)} />
      </label>
      <fieldset class="connect-sent">
        <legend>What the agent is sent</legend>
        <label>
          <input type="radio" name="connect-sent" checked={!namesOnly} onChange={() => setNamesOnly(false)} />
          The column names and the first 20 rows
        </label>
        <label>
          <input type="radio" name="connect-sent" checked={namesOnly} onChange={() => setNamesOnly(true)} />
          The column names only
        </label>
      </fieldset>
      {wrong && (
        <p class="pipeline-step-why" role="alert">
          {wrong}
        </p>
      )}
      <div class="row">
        <button type="button" class="primary" disabled={busy || path === ''} onClick={() => void go(path)}>
          {busy ? 'Connecting' : 'Connect'}
        </button>
      </div>
    </div>
  );
}

/** One file being connected, read as the drawer opens and again as anything of it is said. */
function Following({ instance }: { instance: string }) {
  const [one, setOne] = useState<Connect | null>(null);
  const [failed, setFailed] = useState('');
  const read = useMemo(() => coalesce(() => void readConnect(instance).then(setOne, (wrong) => setFailed(sentence(wrong))), 100), [instance]);
  useEffect(read, [read]);
  const ours = (event: { source?: { instance?: string | null }; data?: Record<string, unknown> }) =>
    event.source?.instance === instance || event.data?.instance === instance;
  useEvents(['step.started', 'step.finished', 'run.finished'], (event) => ours(event) && read(), [read], read);
  useEvents(['project.connect.*'], (event) => ours(event) && read(), [read]);
  if (!one) return <p class="faint">{failed || 'Reading it'}</p>;
  return (
    <div class="connect-view stack" data-connect={one.instance} data-stage={one.stage}>
      <div class="connect-head">
        <span class="connect-path">{one.path}</span>
        <span class={classes('connect-stage', one.stage === 'failed' && 'failed')} role="status">
          {stageWords(one)}
        </span>
      </div>
      {one.read && <p class="faint connect-read">{readWords(one.read)}</p>}
      {one.stage === 'waiting' ? <Review one={one} again={read} /> : one.stage === 'loaded' ? <Report one={one} /> : null}
    </div>
  );
}

function Review({ one, again }: { one: Connect; again: () => void }) {
  const [text, setText] = useState(one.text ?? '');
  const [why, setWhy] = useState('');
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  const mine = me.value?.principal ? `user:${me.value.principal.id}` === one.by : false;
  const send = async (approve: boolean) => {
    setBusy(true);
    setWrong('');
    try {
      await decide(one.instance, approve, approve && text !== (one.text ?? '') ? text : '', why);
      again();
    } catch (refused) {
      setWrong(sentence(refused));
    }
    setBusy(false);
  };
  return (
    <div class="connect-review stack">
      <section>
        <h3>The file's columns</h3>
        <ul class="connect-columns">
          {(one.read?.columns ?? []).map((column) => (
            <li key={column.name}>
              <code>{column.name}</code> <span class="faint">{kindWords(column)} · {column.filled.toLocaleString()} filled</span>
            </li>
          ))}
        </ul>
      </section>
      <section>
        <h3>The proposal</h3>
        <p class="connect-by">{proposedBy(one)}</p>
        {!one.floor && (one.changed ?? []).length > 0 && (
          <>
            <h4>What the agent changed</h4>
            <ul class="connect-changed">
              {(one.changed ?? []).map((line) => (
                <li key={line}>{line.replaceAll('`', '')}</li>
              ))}
            </ul>
          </>
        )}
        {one.floor && (one.wrong ?? []).length > 0 && <p class="faint connect-unused">The agent's answer was not used: {(one.wrong ?? []).join('; ').replaceAll('`', '')}</p>}
      </section>
      <label>
        Contract
        <textarea class="contract-text" aria-label="Contract" spellcheck={false} rows={18} value={text} disabled={!mine} onInput={(event) => setText(event.currentTarget.value)} />
      </label>
      <p class="faint">Change it where you like: it is checked as it is approved. `mw help pipeline` says every part.</p>
      {wrong && (
        <p class="pipeline-step-why" role="alert">
          {wrong}
        </p>
      )}
      {mine ? (
        <div class="row connect-decide">
          <button type="button" class="primary" disabled={busy} onClick={() => void send(true)}>
            {busy ? 'Approving' : 'Approve'}
          </button>
          <input class="connect-why" aria-label="Why, if you decline" placeholder="Why, if you decline" value={why} onInput={(event) => setWhy(event.currentTarget.value)} />
          <button type="button" class="ghost" disabled={busy} onClick={() => void send(false)}>
            Decline
          </button>
        </div>
      ) : (
        <p class="faint">It waits for whoever asked for it to decide.</p>
      )}
    </div>
  );
}

function Report({ one }: { one: Connect }) {
  const left = one.came?.refused ?? [];
  return (
    <div class="connect-report stack">
      <p>
        {one.pipeline} came from {one.path}, connected once: it does not sync, and the table is yours to change.
      </p>
      {left.length > 0 && (
        <section class="connect-left">
          <h4>Left out</h4>
          <ul>
            {left.map((what, at) => (
              <li key={at}>
                Row {what.row}
                {what.field ? `, ${what.field}` : ''}: {(what.why ?? '').replaceAll('`', '')}
              </li>
            ))}
          </ul>
        </section>
      )}
      {one.table && (
        <div class="row">
          <button type="button" class="primary" onClick={() => openTab({ kind: 'table', project: one.project, name: one.table! })}>
            Open {one.table}
          </button>
        </div>
      )}
    </div>
  );
}
