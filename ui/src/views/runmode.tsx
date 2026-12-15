// How a project's work is run (card 1426), in the drawer over whatever page
// is showing: what the palette's command of that name opens, for the project
// of the page in front. One of four modes, Autopilot until it is said; the
// record is kept in every one. It is the one row of the project's table
// `run-mode`, mirrored in its `process` settings file, and changed here as at
// every other door (`mw project mode`, the file, a cell).

import { useEffect, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { attempt, drawer, projectName } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { projectInFront } from './visualsetting.tsx';

/** The table the mode is the one row of. */
export const RUN_MODE_TABLE = 'run-mode';

/** What the setting is called where a person reads it. */
export const RUN_MODE_SAID = 'How its work is run';

/** What the daemon says of a project's mode: the one it runs in, and each it may. */
export type RunMode = { mode: string; modes: { mode: string; said: string; does: string }[] };

const read = (project: string) => call<RunMode>('GET', `/projects/${encodeURIComponent(project)}/run-mode`);
const keep = (project: string, mode: string) =>
  call<RunMode>('PUT', `/projects/${encodeURIComponent(project)}/run-mode`, { mode });

/** The four modes, the one it runs in chosen. */
export function RunModeChoice({ project }: { project: string }) {
  const [now, setNow] = useState<RunMode | null>(null);
  const again = () => void attempt(() => read(project)).then((said) => said && setNow(said));
  useEffect(() => {
    let live = true;
    void attempt(() => read(project)).then((said) => live && said && setNow(said));
    return () => {
      live = false;
    };
  }, [project]);
  useEvents(['record.updated', 'record.created'], (event) => event.data.project === project && event.data.collection === RUN_MODE_TABLE && again(), [project]);
  if (!now) return null;
  const choose = (mode: string) => void attempt(() => keep(project, mode)).then((said) => said && setNow(said));
  return (
    <div class="stack run-mode" role="radiogroup" aria-label={RUN_MODE_SAID}>
      {now.modes.map((one) => (
        <label key={one.mode}>
          <input type="radio" name="run-mode" checked={now.mode === one.mode} onChange={() => choose(one.mode)} />
          <span>{one.said}</span>
          <span class="faint"> {one.does}</span>
        </label>
      ))}
    </div>
  );
}

/** Opens the setting of `project` in the drawer. */
export function openRunMode(project: string): void {
  drawer.value = { title: `${projectName(project)}: ${RUN_MODE_SAID}`, body: () => <RunModeChoice project={project} /> };
}

/** The palette's command: the setting of the project in front, where there is one. */
export function runModeInFront(): boolean {
  const project = projectInFront();
  if (!project) return false;
  openRunMode(project);
  return true;
}
