// Smart connect in the client (cards 808 and 821, `connect.ts`): a file of a
// project made a table, once or kept in sync, and a round of one kept in
// sync where it waits for whoever began it. Opened from a project's New… › Table from a file…, a
// project's Pipelines page, and the line in the inbox that says a proposal
// waits (`connect:<instance>`), in the drawer:
//
//   choose    a file of the project that can be connected, or one from this
//             computer (put in the project's `imports/` first); Once, or Keep
//             in sync (read again by a key each time somebody asks); what the
//             agent is sent (the names and 20 rows, or the names alone); Connect
//   follow    where it stands, read once and again as its run says something
//             of it (its steps, its run ending, what smart connect says),
//             never on a timer
//   review    while it waits: the file in a line, each column with the kind
//             guessed, who proposed what and what they changed of the guess,
//             the contract as text to change; Approve (a change that does not
//             check is refused in its sentence, nothing made) or Decline
//   report    what it came to: rows added, what was left out and why, the
//             table to open
//   a round   where its file changed shape, the next version reviewed as a
//             proposal is, with what changed of the file; where it approves
//             every round, or would take more of the table away than its guard
//             lets, what it is to write, approved or declined; what it wrote
//
// Whoever may not decide it is shown it and no buttons: the daemon says why.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { ApiError, api, bringFile } from '../api.ts';
import { IMPORTS, ask, decide, offeredFiles, kindWords, planWords, proposedBy, readConnect, readWords, stageWords, syncedWords } from '../connect.ts';
import type { Connect } from '../connect.ts';
import { worn } from '../clock.ts';
import { coalesce } from '../events.ts';
import { whenGoesOn, whenOf, whenText } from '../fills.ts';
import type { When } from '../fills.ts';
import { drawer, me, openTab } from '../store.ts';
import type { Drawer } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { classes } from '../util.ts';
import { WhenPicker, whenChosen, whenWrong } from './syncwhen.tsx';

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
  const [sync, setSync] = useState(false);
  const [when, setWhenChosen] = useState<When>(whenChosen('asked', whenOf('asked')));
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  // The folder's files as read, with what was brought from this computer meanwhile: a read begun before a file was
  // brought, and answered after it, would leave the file chosen with no line of the list, and so not chosen.
  useEffect(() => {
    void api.tree(project).then(
      (entries) => setFiles((was) => offeredFiles(entries, was)),
      () => setFiles((was) => was ?? []),
    );
  }, [project]);
  const go = async (chosen: string) => {
    const unsaid = sync ? whenWrong(when) : '';
    if (unsaid) return setWrong(unsaid);
    setBusy(true);
    setWrong('');
    try {
      const asked = await ask(project, chosen, namesOnly, '', sync, whenText(when));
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
        A file becomes a table. An agent of the project proposes how; you see what it proposes before anything is made.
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
      <fieldset class="connect-kept">
        <legend>How the table is kept</legend>
        <label>
          <input type="radio" name="connect-kept" checked={!sync} onChange={() => setSync(false)} />
          Once: the table is yours to change afterwards
        </label>
        <label>
          <input type="radio" name="connect-kept" checked={sync} onChange={() => setSync(true)} />
          Keep in sync: Sync now reads it again, each row known by a key, and its rows are what it says
        </label>
        {sync && <WhenPicker value={when} onChange={setWhenChosen} />}
      </fieldset>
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
      {one.stage === 'waiting' ? (
        one.asks === 'contract' || !one.asks ? (
          <Review one={one} again={read} />
        ) : (
          <PlanReview one={one} again={read} />
        )
      ) : one.stage === 'loaded' || one.stage === 'synced' ? (
        <Report one={one} />
      ) : null}
    </div>
  );
}

function Review({ one, again }: { one: Connect; again: () => void }) {
  const [text, setText] = useState(one.text ?? '');
  const [why, setWhy] = useState('');
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  const mine = me.value?.principal ? `user:${me.value.principal.id}` === one.by : false;
  const round = one.round === true;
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
      {round && (
        <section class="connect-reshaped">
          <h3>What changed of the file</h3>
          <ul>
            {(one.reshaped ?? []).map((line) => (
              <li key={line}>{line.replaceAll('`', '')}</li>
            ))}
          </ul>
          <p class="faint">Nothing is synced until you approve the contract's next version. A field the table has keeps what its rows say.</p>
        </section>
      )}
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
        {(round || !one.floor) && (one.changed ?? []).length > 0 && (
          <>
            <h4>{round ? 'What it changes of the version in force' : 'What the agent changed'}</h4>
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

/** A round that waits for whoever began it: what it is to write (or take away, past its guard), approved or declined. */
function PlanReview({ one, again }: { one: Connect; again: () => void }) {
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  const mine = me.value?.principal ? `user:${me.value.principal.id}` === one.by : false;
  const plan = one.plan;
  const removals = one.asks === 'removals';
  const send = async (approve: boolean) => {
    setBusy(true);
    setWrong('');
    try {
      await decide(one.instance, approve, '');
      again();
    } catch (refused) {
      setWrong(sentence(refused));
    }
    setBusy(false);
  };
  return (
    <div class="connect-plan stack">
      {plan && <p class="connect-plan-words">{removals ? `${plan.why.replaceAll('`', '')}: the file has not got them.` : `${planWords(plan)}.`}</p>}
      {plan && plan.removing.length > 0 && (
        <section class="connect-removing">
          <h4>{removals ? 'Rows to take away, into the Trash' : 'Among the rows to take away'}</h4>
          <ul>
            {plan.removing.map((row) => (
              <li key={row.id}>
                {row.id}
                {row.key !== null && row.key !== undefined ? <span class="faint"> · {String(row.key)}</span> : null}
              </li>
            ))}
          </ul>
        </section>
      )}
      {plan && plan.overwritten.length > 0 && <p class="faint">Written here since the last sync, and made what the file says: {plan.overwritten.join(', ')}.</p>}
      {wrong && (
        <p class="pipeline-step-why" role="alert">
          {wrong}
        </p>
      )}
      {mine ? (
        <div class="row connect-decide">
          <button type="button" class="primary" disabled={busy} onClick={() => void send(true)}>
            {busy ? 'Approving' : removals ? 'Take them away' : 'Approve'}
          </button>
          <button type="button" class="ghost" disabled={busy} onClick={() => void send(false)}>
            {removals ? 'Keep them' : 'Decline'}
          </button>
        </div>
      ) : (
        <p class="faint">It waits for whoever began it to decide.</p>
      )}
    </div>
  );
}

/** How a file kept in sync is read again, as a sentence goes on: Sync now, and by itself where it says so. */
function keptWords(when: string | null | undefined): string {
  const kind = whenOf(when ?? 'asked').kind;
  if (kind === 'asked' || kind === 'once') return 'Sync now reads it again';
  return `it is read again ${whenGoesOn(when ?? '', worn.value.zone)}, and each Sync now`;
}

function Report({ one }: { one: Connect }) {
  const left = one.came?.refused ?? [];
  return (
    <div class="connect-report stack">
      <p>
        {one.round
          ? `${one.pipeline} is synced from ${one.path}: ${syncedWords(one.came)}.`
          : one.sync
            ? `${one.pipeline} is kept in sync with ${one.path}: ${keptWords(one.when)}, and its rows are the file's.`
            : `${one.pipeline} came from ${one.path}, connected once: it does not sync, and the table is yours to change.`}
      </p>
      {(one.came?.overwritten ?? []).length > 0 && <p class="faint">Written here since the last sync, and made what the file says: {(one.came?.overwritten ?? []).join(', ')}.</p>}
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
