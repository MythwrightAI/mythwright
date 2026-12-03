// The page of an instance. A blueprint has no text, so there is no graph
// to draw and no summary to say: the page says what the blueprint says of
// itself (`behaving.ts`), lists its runs, each of which opens as a page of
// its own, and says what its newest run decided, a step a decision, with
// the action each was decided as. One that runs a blueprint from before
// says so, its text shown nowhere, and lists its runs the same way.
//
// It reads as a page (card 857): its lead says what the blueprint is for,
// its version, and whether it is written in Rust (the core the program
// ships) or JavaScript (yours to change), with the way to its file where
// the factory keeps it as one (its application project, `parts.ts`); what
// it takes is a table, the settings that must be given and the first few
// at once and the rest under More settings, a box to find one where there
// are many; what it may do, what it holds and how it may end are chips,
// each with what it means as its tip.

import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Instance } from '../api.ts';
import { decidedAs, defaultSaid, saidOf, settingsShown, writtenSaid } from '../behaving.ts';
import type { Meta, Setting } from '../behaving.ts';
import { actionsSaid, writtenOf } from '../blueprintread.ts';
import { parts } from '../parts.ts';
import { openTab } from '../store.ts';
import type { Run, Step } from '../gave.ts';
import { placeFrom, placing } from './sametab.tsx';
import { Badge, Field } from '../ui.tsx';
import { duration, when } from '../util.ts';

/** Settings past this many have a box to find one by. */
const MANY = 8;

/** What a hold means, said as its chip's tip. */
const holdSaid = (scope: string) => `It holds ${scope}: what something it calls or starts may use, at the most.`;

/** What it takes, as a table: its name, kind, default and what it is. */
function Settings({ takes }: { takes: Setting[] }) {
  const [typed, setTyped] = useState('');
  const [more, setMore] = useState(false);
  const shown = settingsShown(takes, typed);
  const rows = (list: Setting[]) =>
    list.map((one) => {
      const usual = defaultSaid(one.default);
      return (
        <tr key={one.name} data-setting={one.name}>
          <td>
            <code>{one.name}</code>
          </td>
          <td class="muted">{one.kind}</td>
          <td>{usual === null ? <span class="faint">Must be given</span> : <code class="blueprint-default">{usual}</code>}</td>
          <td class="blueprint-sentence">{one.sentence ?? ''}</td>
        </tr>
      );
    });
  return (
    <div class="panel blueprint-takes">
      <div class="panel-head">
        <h2>Takes</h2>
        {takes.length > MANY && <input class="blueprint-find" type="search" aria-label="Find a setting" placeholder="Find a setting" value={typed} onInput={(event) => setTyped(event.currentTarget.value)} />}
      </div>
      <table>
        <thead>
          <tr>
            <th>Name</th>
            <th>Kind</th>
            <th>Default</th>
            <th>What it is</th>
          </tr>
        </thead>
        <tbody>
          {rows(shown.first)}
          {(more || typed) && rows(shown.more)}
          {shown.first.length + shown.more.length === 0 && (
            <tr>
              <td colSpan={4} class="faint">
                No setting says that.
              </td>
            </tr>
          )}
        </tbody>
      </table>
      {shown.more.length > 0 && !typed && (
        <button type="button" class="ghost blueprint-more" aria-expanded={more} onClick={() => setMore(!more)}>
          {more ? 'Fewer settings' : `More settings (${shown.more.length})`}
        </button>
      )}
    </div>
  );
}

/** Words a blueprint names, as chips, each with what it means as its tip. */
function Chips({ label, words, tip }: { label: string; words: string[]; tip: (word: string) => string }) {
  if (words.length === 0) return null;
  return (
    <Field label={label}>
      <span class="blueprint-chips">
        {words.map((word) => (
          <span key={word} class="tag blueprint-chip" title={tip(word)}>
            {word}
          </span>
        ))}
      </span>
    </Field>
  );
}

export function BlueprintInstance({ instance, meta, runs, children }: { instance: Instance; meta: Meta | null; runs: Run[]; children: ComponentChildren }) {
  // What it is written in, the way to its file where the factory keeps it as one, and what each action does.
  const [written, setWritten] = useState<{ written: 'rust' | 'javascript'; shipped: boolean } | null>(null);
  const [file, setFile] = useState<{ project: string; path: string } | null>(null);
  const [does, setDoes] = useState<Record<string, string>>({});
  useEffect(() => {
    if (!meta) return;
    let stale = false;
    void writtenOf(meta.name).then((now) => !stale && setWritten(now));
    void actionsSaid().then((now) => !stale && setDoes(now));
    void parts
      .list()
      .then((now) => {
        const path = `blueprints/${meta.name}.js`;
        if (!stale && now.application && now.parts.some((one) => one.path === path)) setFile({ project: now.application, path });
      })
      .catch(() => {});
    return () => {
      stale = true;
    };
  }, [meta?.name]);
  const newest = runs.reduce<Run | null>((last, run) => (!last || run.started > last.started ? run : last), null);
  const [steps, setSteps] = useState<Step[] | null>(null);
  // Read again as the newest run changes or ends, which is when what it decided does.
  useEffect(() => {
    if (!newest) return setSteps(null);
    let stale = false;
    void api
      .run(newest.id)
      .then((read) => !stale && setSteps(read.steps ?? []))
      .catch(() => {});
    return () => {
      stale = true;
    };
  }, [newest?.id, newest?.status]);
  return (
    <div class="blueprint-page" data-blueprint={meta?.name ?? instance.blueprint}>
      <div class="view-head">
        <h1 class="grow truncate">{instance.blueprint}</h1>
        {children}
      </div>
      <div class="view-body stack">
        {meta ? (
          <p class="blueprint-says">
            {meta.description ? <span class="blueprint-lead">{meta.description} </span> : null}
            <span class="muted">
              {writtenSaid(written?.written)} Version <code>{meta.version}</code>.
            </span>
            {file && written?.written === 'javascript' && (
              <>
                {' '}
                <button type="button" class="link blueprint-file" onClick={() => openTab({ kind: 'file', project: file.project, path: file.path })}>
                  Open its file
                </button>
              </>
            )}
          </p>
        ) : (
          <p class="muted blueprint-says">It runs a text from before, which is no longer shown. What each of its runs did is below.</p>
        )}
        {meta && (meta.takes ?? []).length > 0 && <Settings takes={meta.takes ?? []} />}
        {meta && (
          <div class="panel blueprint-meta">
            <Chips label="May do" words={meta.does ?? []} tip={(action) => does[action] ?? `It may do ${action}.`} />
            <Chips label="Holds" words={meta.holds ?? []} tip={holdSaid} />
            <Chips label="Ends with" words={meta.ends ?? []} tip={(end) => `One way a run of it may end: ${end}.`} />
            {saidOf(meta)
              .filter((part) => part.label === 'Begun for' || part.label === 'How it runs')
              .map((part) => (
                <Field key={part.label} label={part.label}>
                  <div class="stack" style="gap:2px">
                    {part.lines.map((line) => (
                      <span key={line}>{line}</span>
                    ))}
                  </div>
                </Field>
              ))}
          </div>
        )}
        {newest && steps && (
          <div class="panel blueprint-decided">
            <div class="panel-head">
              <h2>What its newest run decided</h2>
            </div>
            <table>
              <thead>
                <tr>
                  <th>Decision</th>
                  <th>Action</th>
                  <th>Status</th>
                  <th class="num">Took</th>
                </tr>
              </thead>
              <tbody>
                {steps.map((step) => (
                  <tr key={step.step}>
                    <td>
                      <code>{step.step}</code>
                    </td>
                    <td>
                      <code>{decidedAs(step)}</code>
                    </td>
                    <td>
                      <Badge status={step.status} />
                    </td>
                    <td class="num">{step.finished ? duration(step.finished - step.started) : ''}</td>
                  </tr>
                ))}
                {steps.length === 0 && (
                  <tr>
                    <td colSpan={4} class="faint">
                      Nothing decided yet.
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        )}
        <div class="panel blueprint-runs">
          <div class="panel-head">
            <h2>Runs</h2>
          </div>
          <table>
            <thead>
              <tr>
                <th>Started</th>
                <th>Flow</th>
                <th>Status</th>
                <th class="num">Took</th>
                <th>Result</th>
              </tr>
            </thead>
            <tbody>
              {runs.map((run) => (
                <tr key={run.id} class="clickable" data-run={run.id} title="Open this run as a page of its own" {...placing({ kind: 'run', id: run.id })} onClick={() => placeFrom({ kind: 'run', id: run.id })}>
                  <td class="muted">{when(run.started)}</td>
                  <td>{run.flow === 'main' ? 'main' : run.flow.replace('on.', 'on ')}</td>
                  <td>
                    <Badge status={run.status} />
                  </td>
                  <td class="num">{run.finished ? duration(run.finished - run.started) : ''}</td>
                  <td class="error-text truncate" style="max-width:340px">
                    {run.error}
                  </td>
                </tr>
              ))}
              {runs.length === 0 && (
                <tr>
                  <td colSpan={5} class="faint">
                    No runs yet.
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
