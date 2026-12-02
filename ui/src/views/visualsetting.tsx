// The setting of visuals picked as a project's pages are written, in the
// drawer over whatever page is showing: what the palette's command of that
// name opens, for the project of the page in front. It is one row of the
// project's settings (`page-visuals`, beside its board so as to be no line
// of its own, and no table of the board's gear either: `SETTINGS` in
// `sits.ts`), which Search finds by its name; the table is offered from
// here, the one place it is opened as one.

import { active, collections, drawer, projectName, tabs } from '../store.ts';
import { tabKey } from '../tab.ts';
import { AsWritten, PICKED_SAID, PICKED_TABLE } from './visualmaking.tsx';
import { openAside } from './records.tsx';

/** The project of the page in front, where it is one's. */
export function projectInFront(): string | null {
  const tab = tabs.value.find((one) => tabKey(one) === active.value);
  if (!tab) return null;
  if ('project' in tab && typeof tab.project === 'string') return tab.project;
  return tab.kind === 'project' ? tab.id : null;
}

/** Opens the setting of `project` in the drawer. */
export function openVisualsSetting(project: string): void {
  drawer.value = {
    title: `${projectName(project)}: ${PICKED_SAID}`,
    body: () => (
      <div class="stack visual-setting">
        <AsWritten project={project} />
        {/* A project given no board (`--bare`) is given the table as it is first set. */}
        {(collections.value[project] ?? []).some((one) => one.name === PICKED_TABLE) && (
        <button type="button" class="ghost link" onClick={() => openAside(project, PICKED_TABLE)}>
          Open it as a table of {projectName(project)}'s settings
        </button>
        )}
      </div>
    ),
  };
}

/** The palette's command: the setting of the project in front, where there is one. */
export function visualsSettingInFront(): boolean {
  const project = projectInFront();
  if (!project) return false;
  openVisualsSetting(project);
  return true;
}
