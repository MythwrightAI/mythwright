// A folder the projects are in on the disk, as a line of the side panel's
// Projects (`foldered.ts`): its name, which folds what is in it, and the
// projects and folders in it under it. It is no project: it opens no
// page and has no menu, and pressing anywhere on it folds it, as a folder
// of a project's outline does. It is drawn as one element of its tree, so
// that the tree's lines are drawn to it as to any line.

import type { ComponentChildren, HTMLAttributes } from 'preact';
import { useContext } from 'preact/hooks';
import { projectsFolderFold } from '../folds.ts';
import { ofFolder, whereIs } from '../foldered.ts';
import { holds, shows } from '../panelsought.ts';
import { PROJECTS_FOLDER } from '../linemarks.ts';
import { projectsFolder } from '../store.ts';
import { Line } from './navtree.tsx';
import { Sought } from './panelseek.tsx';

export function ProjectsFolder(props: { folder: string; name: string; written: string; group?: boolean; row?: Omit<HTMLAttributes<HTMLDivElement>, 'class'>; children: ComponentChildren }) {
  const found = useContext(Sought);
  const id = ofFolder(props.folder);
  if (!shows(found, id)) return null;
  // Held open by what was typed in the panel's box where something in it was found, whatever its fold was left as.
  const hold = holds(found, id);
  const at = projectsFolderFold(props.folder);
  const root = projectsFolder.value;
  // A group of the panel's own is on no disk (`ofGroup`): it says so, where a folder says where it is.
  const title = props.group ? `${props.name}: a group of projects in the side panel, on no disk` : root ? whereIs(root, props.written) : props.name;
  // Drawn as a project's row is, its toggle, mark and name where theirs are, and written as a project's name is,
  // since it stands among them; its name folds it too, as a branch of the Channels panel's does.
  return (
    <Line own={{ 'data-folder': props.folder, 'data-group': props.group ? props.name : undefined }} row={props.row} at={at} mark={PROJECTS_FOLDER.mark} label={props.name} strong held={hold} title={title}>
      {props.children}
    </Line>
  );
}
