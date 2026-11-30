// What is under a project's Environments, Blueprints and Git lines in the
// side panel once they are unfolded: its environments, each saying how it
// stands; the blueprints it runs, each saying whether it runs and on how
// many instances; its own branches, the one its folder is on first. Each
// is read the first time its line is unfolded and followed by what the
// daemon says while it is (`envsheld.ts`, `blueprintsheld.ts`,
// `githeld.ts`), never on a timer; what was read is kept for the page, so
// that Expand all unfolds what was read and asks for nothing (`heldRead`).
// What each line says is `inside.ts`.

import { useEffect } from 'preact/hooks';
import { blueprintsOf, blueprintsRead, followBlueprints } from '../blueprintsheld.ts';
import { environmentsOf, followEnvironments } from '../envsheld.ts';
import { branchesRead, followRepository, seenOf } from '../githeld.ts';
import { showGit } from '../gitshown.ts';
import { blueprintHeld, branchesHeld, environmentHeld } from '../inside.ts';
import type { Held } from '../inside.ts';
import { FIRST_ROWS, MARKS, MORE_ROWS, NOTHING_INSIDE } from '../linemarks.ts';
import type { Mark } from '../linemarks.ts';
import { active, openTab, tabKey } from '../store.ts';
import type { Tab } from '../store.ts';
import { ago } from '../util.ts';
import { openBlueprint } from './blueprints.tsx';
import { openEnvironment, openedEnvironment } from './envdrawer.tsx';
import { Line } from './navtree.tsx';

/** How many lines were read under a project's thing on this page, by its key: nothing where they were not read, or it holds none of these. */
export function heldRead(project: string, thing: string): number | null {
  if (thing === 'environments') return environmentsOf.value[project]?.length ?? null;
  if (thing === 'blueprints') return blueprintsRead(project);
  if (thing === 'git') return branchesRead(project);
  return null;
}

/** What is under a thing that holds its environments, blueprints or branches: nothing for any other. */
export function Inside({ project, thing, page }: { project: string; thing: string; page: Tab }) {
  if (thing === 'environments') return <Environments project={project} page={page} />;
  if (thing === 'blueprints') return <Blueprints project={project} page={page} />;
  if (thing === 'git') return <Branches project={project} />;
  return null;
}

/** The lines read, each opening what it is: a window of the first so many, the last opening the page that has them all. */
function Lines({ held, mark, press, current, more }: { held: Held[] | null; mark: Mark; press: (one: Held) => void; current: (one: Held) => boolean; more: () => void }) {
  if (held === null) return <span class="nav-note inside">Reading…</span>;
  if (held.length === 0) return <span class="nav-note inside">{NOTHING_INSIDE}</span>;
  return (
    <>
      {held.slice(0, FIRST_ROWS).map((one) => (
        <Line
          key={one.key}
          mark={mark}
          label={one.label}
          hint={one.says || undefined}
          tone={one.tone}
          title={one.title}
          press={() => press(one)}
          current={current(one)}
          named={{ 'data-held': one.key }}
        />
      ))}
      {held.length > FIRST_ROWS && <Line mark={{ glyph: '…' }} label={MORE_ROWS} title="Open it, where all of them are" press={more} />}
    </>
  );
}

/** Its environments, each saying how it stands, as its Environments page's *Last run* says it; pressed, opened on that page. */
function Environments({ project, page }: { project: string; page: Tab }) {
  useEffect(() => followEnvironments(project), [project]);
  const read = environmentsOf.value[project];
  const held = read ? read.map((one) => environmentHeld(one, ago)) : null;
  const shown = openedEnvironment();
  const here = active.value === tabKey(page);
  return (
    <Lines
      held={held}
      mark={MARKS.environments}
      press={(one) => {
        openTab(page);
        openEnvironment(project, one.key);
      }}
      current={(one) => here && shown?.project === project && shown.name === one.key}
      more={() => openTab(page)}
    />
  );
}

/** The blueprints it runs, each saying whether it runs and on how many instances; pressed, its details in the drawer beside its Blueprints page. */
function Blueprints({ project, page }: { project: string; page: Tab }) {
  useEffect(() => followBlueprints(project), [project]);
  const read = blueprintsOf.value[project];
  const held = read ? read.map(blueprintHeld) : null;
  return (
    <Lines
      held={held}
      mark={MARKS.blueprints}
      press={(one) => {
        openTab(page);
        openBlueprint(project, one.key);
      }}
      current={() => false}
      more={() => openTab(page)}
    />
  );
}

/** Its own branches, the one its folder is on first; pressed, the Git page listing that branch's commits. */
function Branches({ project }: { project: string }) {
  useEffect(() => followRepository(project), [project]);
  const seen = seenOf.value[project];
  const held = seen ? branchesHeld(seen.repository ? (seen.branches ?? []) : [], seen.head) : null;
  return <Lines held={held} mark={MARKS.git} press={(one) => showGit(project, 'commits', one.key)} current={() => false} more={() => showGit(project, 'branches')} />;
}
