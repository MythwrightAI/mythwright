// Settings › Code blocks: running a page's blocks of code, off until
// whoever manages the factory turns it on (installing the package that
// came with the program and says the runners, as `mw code on` does).
// On, it lists each language's runner and whether it can run here, and
// why not; and says, project by project, whether the last run of a block
// is kept for everybody who reads the page or for who ran it alone.

import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { codeOn, readCode, turnCode } from '../coderun.ts';
import { covers } from '../holds.ts';
import { attempt, me, projects } from '../store.ts';

export function CodePanel() {
  const status = codeOn.value;
  const admin = covers(me.value?.principal.scopes ?? [], 'admin');
  const [project, setProject] = useState('');
  const [shown, setShown] = useState<string | null>(null);
  useEffect(() => void readCode(), []);
  useEffect(() => {
    setShown(null);
    if (!status || !project) return;
    void call<{ shown: string }>('GET', `/code/projects/${encodeURIComponent(project)}`)
      .then((read) => setShown(read.shown))
      .catch(() => {});
  }, [project, Boolean(status)]);
  return (
    <div class="panel code-panel" id="settings-code">
      <div class="panel-head">
        <h2>Code blocks</h2>
        <span class="muted grow">run a page's blocks of code behind the wall</span>
      </div>
      <div class="stack" style="padding:14px">
        <label class="row code-panel-switch">
          <input type="checkbox" role="switch" class="switch" checked={status !== null} disabled={!admin} onChange={(event) => void attempt(() => turnCode(event.currentTarget.checked))} />
          Run code blocks
        </label>
        <p class="faint">
          A block whose language has a toolchain on this machine gets Run: it runs in a scratch folder behind the wall, with no network, held to a time and a memory limit, and its output is kept with the page.
          {admin ? '' : ' Whoever manages the factory turns it on or off.'}
        </p>
        {status && (
          <>
            {!status.wall.held && <p class="code-panel-open">No wall is held here ({status.wall.why}): you are asked once before blocks run with none.</p>}
            <ul class="code-panel-runners">
              {status.runners.map((runner) => (
                <li key={runner.name} data-ready={runner.ready ? 'yes' : 'no'}>
                  <strong>{runner.languages[0]}</strong>{' '}
                  {runner.ready ? <span class="muted">with {runner.tool}{runner.gpu && status.gpu ? `, on ${status.gpu}` : ''}</span> : <span class="faint">{runner.why}</span>}
                </li>
              ))}
            </ul>
            <div class="row code-panel-shown">
              <span class="muted">Last runs in</span>
              <select aria-label="Resource group" value={project} onChange={(event) => setProject(event.currentTarget.value)}>
                <option value="">a resource group…</option>
                {projects.value.map((one) => (
                  <option key={one.id} value={one.id}>
                    {one.name}
                  </option>
                ))}
              </select>
              {project && shown && (
                <select
                  aria-label="Kept for"
                  value={shown}
                  onChange={(event) => {
                    const next = event.currentTarget.value;
                    void attempt(() => call<{ shown: string }>('PUT', `/code/projects/${encodeURIComponent(project)}`, { shown: next })).then((kept) => kept && setShown(kept.shown));
                  }}
                >
                  <option value="all">are kept for everybody who reads it</option>
                  <option value="own">are shown only to who ran each</option>
                </select>
              )}
            </div>
          </>
        )}
      </div>
    </div>
  );
}
