// Where a project is drawn in the side panel, as a setting of its own
// (card 1476): under another project, in a group with a name, or at the
// top, for everybody, wherever its folder is on the disk. Set from its
// menu's Move to… (`placeLines`), by dragging its row onto another
// project's or onto a group's (`dragProject`, `dropProject`), and from a
// terminal (`project place`). What is drawn where is `foldered.ts`'s.

import { signal } from '@preact/signals';
import { useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { Project } from '../api.ts';
import { held } from '../chosen.ts';
import { belowOf, groupsOf } from '../foldered.ts';
import { covers } from '../holds.ts';
import { me, meta, projects, toast } from '../store.ts';
import { Modal, useFocus } from '../ui.tsx';
import { workspaces } from '../spaces.ts';
import { listed } from '../workspaces.ts';
import type { Offered, Said } from './grouped.tsx';
import { signs } from './signs.tsx';

/** Where a project is to be drawn: under a project, in a group, or (neither) at the top. */
type To = { under: string } | { group: string } | Record<string, never>;

/** Puts it there, saying in a toast why it could not be: what the daemon says of it is drawn as `project.drawn` comes. */
export async function placeProject(project: string, to: To): Promise<void> {
  try {
    await call<Project>('POST', `/projects/${encodeURIComponent(project)}/place`, to);
  } catch (refused) {
    toast(refused instanceof Error ? refused.message : String(refused), true);
  }
}

/** The project a group is being made for from its menu, while the dialog that names the group is open. */
const groupFor = signal<Project | null>(null);

/**
 * The lines Move to… offers beside the workspaces for where a project is
 * drawn: at the top, each group there is and a new one, and each project
 * it could be under. Never itself or one under it, and where it is now
 * is marked and nothing to press.
 */
export function placeLines(project: Project): (Offered | Said)[] {
  // Those of the workspace the panel is of: one under a project listed elsewhere would be at the top of its own.
  const all = listed(projects.value, workspaces.value, held.value);
  const below = belowOf(project.id, all);
  const here = (under: string, group: string) => (project.under ?? '') === under && (project.group ?? '') === group;
  const line = (label: string, chosen: boolean, to: To): Offered => ({ label, chosen, closed: chosen ? 'It is here already' : undefined, act: () => void placeProject(project.id, to) });
  const lines: (Offered | Said)[] = [{ said: 'In the side panel', apart: true }, line('At the top', here('', ''), {})];
  for (const group of groupsOf(all)) lines.push(line(group, here('', group), { group }));
  lines.push({ label: 'New group…', mark: signs.plus(), act: () => (groupFor.value = project) });
  const others = all.filter((one) => one.id !== project.id && !below.has(one.id));
  if (others.length) lines.push({ said: 'Under a project', apart: true }, ...others.map((one) => line(one.name, here(one.id, ''), { under: one.id })));
  return lines;
}

const DRAGGED = 'text/x-project';

/** Whether whoever reads the panel may put a project somewhere: who may change projects (`projects:write`). */
export const mayPlace = (): boolean => covers(me.value?.principal.scopes ?? [], 'projects:write', meta.value?.scopes ?? []);

/** What makes a project's row dragged onto another project or a group, for whoever may change projects. */
export function dragProject(project: string, may: boolean) {
  if (!may) return {};
  return {
    draggable: true,
    'data-dragged-project': project,
    // Said as a workspace's tree says one too (`treeview.tsx`), and to nothing above: dragged from under another, it is itself that goes.
    onDragStart: (event: DragEvent) => {
      event.stopPropagation();
      event.dataTransfer?.setData(DRAGGED, project);
      event.dataTransfer?.setData('text/tree-node', `project:${project}`);
    },
  };
}

/** A project dropped on a place of a workspace's tree is no longer under another, nor in a group: it is drawn where it was dropped. */
export async function takenOut(node: string): Promise<void> {
  const project = projects.value.find((one) => `project:${one.id}` === node);
  if (project && (project.under || project.group)) await placeProject(project.id, {});
}

/** What a project's row, or a group's, takes when a project's row is dropped on it: that project put under it, or in it. */
export function dropProject(to: To & ({ under: string } | { group: string }), may: boolean) {
  if (!may) return {};
  return {
    onDragOver: (event: DragEvent) => {
      if (event.dataTransfer?.types.includes(DRAGGED)) event.preventDefault();
    },
    onDrop: (event: DragEvent) => {
      const project = event.dataTransfer?.getData(DRAGGED);
      if (!project) return;
      event.preventDefault();
      event.stopPropagation();
      // Let go of over itself it stays where it is, and what is behind its row is not handed it either.
      if (!('under' in to && to.under === project)) void placeProject(project, to);
    },
  };
}

/** The dialog that names a new group, opened from Move to…: the project goes in it once it is named. */
export function NewGroupAsk() {
  const project = groupFor.value;
  const [name, setName] = useState('');
  const field = useFocus<HTMLInputElement>();
  if (!project) return null;
  const close = () => {
    groupFor.value = null;
    setName('');
  };
  const make = (event: Event) => {
    event.preventDefault();
    const group = name.trim();
    if (!group) return;
    close();
    void placeProject(project.id, { group });
  };
  return (
    <Modal onClose={close}>
      <h2>New group</h2>
      <form class="stack" onSubmit={make}>
        <label>
          Name
          <input ref={field} required value={name} aria-label="Name of the new group" onInput={(event) => setName(event.currentTarget.value)} />
        </label>
        <p class="faint" style="margin:0;font-size:calc(12px * var(--size))">
          {project.name} is drawn in it in the side panel, for everybody. Its folder stays where it is, and nothing of who may read it changes.
        </p>
        <div class="row" style="justify-content:flex-end">
          <button type="button" onClick={close}>
            Cancel
          </button>
          <button class="primary" type="submit">
            Create
          </button>
        </div>
      </form>
    </Modal>
  );
}
