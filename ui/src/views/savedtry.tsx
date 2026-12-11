// What Try has of a saved request (`saved.ts`): the project it is saved
// in and the environment it is sent under, its folder and title and Save;
// and, once it is saved, what each sending of it came back with, kept by
// the daemon, any one shown again and two compared: what changed in the
// body line by line as a code review draws a change (`linediff.tsx`), or
// the two side by side, with what differs said by its path under either.
//
// A saved request is sent by the daemon, which fills `{{name}}` from the
// environment, a secret among them: the page is never handed a secret's
// value, and what it shows of an answer has each secret as its name.

import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { environmentsOf } from '../envsheld.ts';
import { stream } from '../events.ts';
import { brief, checkCame, checksSaid, compared } from '../saved.ts';
import type { Kept } from '../saved.ts';
import { projects } from '../store.ts';
import { statusSaid } from '../tryroute.ts';
import { fileSize } from '../util.ts';
import { JsonFold } from './jsonfold.tsx';
import { laidOut } from '../linediff.ts';
import { DiffViewPills, LineDiff } from './linediff.tsx';
import type { DiffView } from './linediff.tsx';
import { useKept } from './returned.tsx';

/** Where what is tried is saved, or would be: its project, environment, folder and title. */
export interface Place {
  project: string;
  environment: string;
  folder: string;
  title: string;
  /** The saved request, by its id, once it is one. */
  saved?: string;
}

/** The project to begin from: the one chosen last, else the first listed. */
export function firstProject(chosen?: string): string {
  const listed = projects.value.map((project) => project.id);
  return chosen && listed.includes(chosen) ? chosen : (listed[0] ?? '');
}

/** The project, environment, folder and title, and Save. */
export function SavedBox({ place, onPlace, onSave, saving }: { place: Place; onPlace: (next: Partial<Place>) => void; onSave: () => void; saving: boolean }) {
  const environments = environmentsOf.value[place.project] ?? [];
  return (
    <fieldset class="try-group try-saved">
      <legend>{place.saved ? 'Saved' : 'Save and environment'}</legend>
      <div class="try-param">
        <label class="try-field">
          <span>Project</span>
          <select aria-label="Project" value={place.project} disabled={!!place.saved} onChange={(event) => onPlace({ project: event.currentTarget.value, environment: '' })}>
            {projects.value.map((project) => (
              <option key={project.id} value={project.id}>
                {project.name}
              </option>
            ))}
          </select>
        </label>
        <label class="try-field">
          <span>Environment</span>
          <select aria-label="Environment" value={place.environment} onChange={(event) => onPlace({ environment: event.currentTarget.value })}>
            <option value="">No environment</option>
            {environments.map((one) => (
              <option key={one.name} value={one.name}>
                {one.name}
              </option>
            ))}
          </select>
        </label>
      </div>
      <div class="try-param">
        <input aria-label="Folder" placeholder="Folder (Cards/Moving)" value={place.folder} onInput={(event) => onPlace({ folder: event.currentTarget.value })} />
        <input aria-label="Title" placeholder="Title" value={place.title} onInput={(event) => onPlace({ title: event.currentTarget.value })} />
        <button type="button" disabled={saving || !place.project} onClick={onSave}>
          {place.saved ? 'Save changes' : 'Save'}
        </button>
      </div>
      <p class="faint try-note">
        <code>{'{{name}}'}</code> in the path, query, headers or body is filled from the environment as it is sent. A secret is filled by the factory as it sends a saved request, and is never
        shown here.
      </p>
    </fieldset>
  );
}

/** What is checked of each answer, a check a line, kept with the request as it is saved. */
export function ChecksBox({ checks, onChecks }: { checks: string; onChecks: (checks: string) => void }) {
  return (
    <fieldset class="try-group try-checks-box">
      <legend>Checks</legend>
      <textarea
        class="try-body"
        aria-label="Checks"
        spellcheck={false}
        rows={Math.min(8, Math.max(3, checks.split('\n').length + 1))}
        placeholder={'status is 200\n$.data.title equals "Shop"\n$.data.id exists\nwithin 500 ms'}
        value={checks}
        onInput={(event) => onChecks(event.currentTarget.value)}
      />
      <p class="faint try-note">
        A check a line: its status (<code>status is 200</code>, <code>status is 2xx</code>), a value of the JSON that came back (<code>$.path equals …</code>, <code>exists</code>, <code>matches</code> a
        pattern) or how soon it came (<code>within 500 ms</code>). Each is run on every answer as it is sent, and what came of it is kept with that answer.
      </p>
    </fieldset>
  );
}

/** What came of an answer's checks, a line each: what held, and what did not with what was found instead. */
export function ChecksCame({ lines }: { lines: string[] }) {
  if (lines.length === 0) return null;
  return (
    <ul class="try-checks" aria-label="What the checks came to">
      {lines.map((line, at) => {
        const came = checkCame(line);
        return (
          <li key={at} class={came.passed ? 'try-good' : 'try-bad'}>
            <span class="try-check-mark">{came.passed ? 'Passed' : 'Failed'}</span>
            <code>{came.check}</code>
            {came.why && <span class="faint">{came.why}</span>}
          </li>
        );
      })}
    </ul>
  );
}

/** What each sending of a saved request came back with, the newest first, read once and again as each is said to be answered. */
export function KeptAnswers({ project, id, onShow }: { project: string; id: string; onShow: (kept: Kept) => void }) {
  const [answers, setAnswers] = useState<Kept[] | null>(null);
  const [chosen, setChosen] = useState<string[]>([]);
  const [comparing, setComparing] = useState<[Kept, Kept] | null>(null);
  // Whose checks are shown: the answer last opened, else the newest.
  const [opened, setOpened] = useState<string | null>(null);
  useEffect(() => {
    let gone = false;
    const read = () =>
      void api.savedRequest(project, id).then(
        (got) => !gone && setAnswers(got.answers),
        () => !gone && setAnswers([]),
      );
    read();
    const off = stream.on('request.answered', (event) => {
      if (event.data.record === id) read();
    });
    return () => {
      gone = true;
      off();
    };
  }, [project, id]);
  if (!answers) return null;
  const choose = (kept: string) => setChosen(chosen.includes(kept) ? chosen.filter((one) => one !== kept) : [...chosen, kept].slice(-2));
  const pair = chosen.map((one) => answers.find((kept) => kept.id === one)).filter((kept): kept is Kept => !!kept);
  return (
    <section class="try-kept" aria-label="Kept answers">
      <h3>Kept answers</h3>
      {answers.length === 0 && <p class="faint">Not sent yet: each sending is kept here with what came back.</p>}
      <ul>
        {answers.map((kept) => (
          <li key={kept.id} class="try-kept-line">
            <input type="checkbox" aria-label={`Compare ${kept.id}`} checked={chosen.includes(kept.id)} onChange={() => choose(kept.id)} />
            <button
              type="button"
              class="ghost try-again"
              title="Show what came back"
              onClick={() => {
                setOpened(kept.id);
                onShow(kept);
              }}
            >
              <span class={good(kept.data.status) ? 'try-good' : 'try-bad'}>{kept.data.title}</span>
              {checksSaid(kept.data) && <span class={`try-checked ${kept.data.passed ? 'try-good' : 'try-bad'}`}>{checksSaid(kept.data)}</span>}
              <span class="faint">{kept.data.ms} ms</span>
              <span class="faint">{fileSize(kept.data.size ?? 0)}</span>
              <span class="faint">{new Date(kept.created).toLocaleTimeString()}</span>
              {kept.data.environment && <span class="faint">under {kept.data.environment}</span>}
            </button>
          </li>
        ))}
      </ul>
      <ChecksCame lines={(answers.find((kept) => kept.id === opened) ?? answers[0])?.data.checks ?? []} />
      {answers.length > 1 && (
        <button type="button" disabled={pair.length !== 2} onClick={() => setComparing([pair[0]!, pair[1]!])}>
          Compare the two chosen
        </button>
      )}
      {comparing && <Compared pair={comparing} />}
    </section>
  );
}

const good = (status: number | undefined) => status !== undefined && status >= 200 && status < 300;

/** Two answers, the earlier first: what changed in the body line by line, or the two side by side; and how the later differs from it. */
function Compared({ pair }: { pair: [Kept, Kept] }) {
  const [was, now] = [...pair].sort((a, b) => a.created - b.created || a.number - b.number) as [Kept, Kept];
  const { json, changes } = compared(was.data.body ?? '', now.data.body ?? '');
  const [view, setView] = useKept<DiffView>('try:view', 'changes');
  return (
    <section class="try-compared" aria-label="Compared">
      <DiffViewPills value={view} onChange={setView} />
      <div class="try-side">
        {[was, now].map((kept) => (
          <div key={kept.id} class="try-side-one">
            <div class="try-line">
              <span class={`try-status ${good(kept.data.status) ? 'try-good' : 'try-bad'}`}>{statusSaid(kept.data.status ?? 0)}</span>
              <span class="faint">{kept.data.ms} ms</span>
              <span class="faint">{fileSize(kept.data.size ?? 0)}</span>
            </div>
            {view === 'sides' && <Body text={kept.data.body ?? ''} />}
          </div>
        ))}
      </div>
      {view === 'changes' && <LineDiff older={laidOut(was.data.body ?? '')} newer={laidOut(now.data.body ?? '')} label="What changed in the body" />}
      <h4>{changes.length === 0 ? 'The same' : `${changes.length} ${changes.length === 1 ? 'difference' : 'differences'}${json ? '' : ', as text'}`}</h4>
      {changes.length > 0 && (
        <table class="try-diff">
          <tbody>
            {changes.map((change) => (
              <tr key={change.at} class={`try-diff-${change.kind}`}>
                <th>
                  <code>{change.at}</code>
                </th>
                <td>{change.kind}</td>
                <td>
                  <code>{brief(change.was)}</code>
                </td>
                <td>
                  <code>{brief(change.now)}</code>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}

function Body({ text }: { text: string }) {
  try {
    return <JsonFold value={JSON.parse(text)} />;
  } catch {
    return <pre class="try-text">{text || 'Nothing came back.'}</pre>;
  }
}
