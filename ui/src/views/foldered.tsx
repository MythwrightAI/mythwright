// A folder the projects are in on the disk, as a line of the side panel's
// Projects (`foldered.ts`): its name, which folds what is in it, and the
// projects and folders in it under it. It is no project: it opens no
// page and has no menu, and pressing anywhere on it folds it, as a folder
// of a project's outline does. It is drawn as one element of its tree, so
// that the tree's lines are drawn to it as to any line.

import type { ComponentChildren } from 'preact';
import { useContext } from 'preact/hooks';
import { projectsFolderFold } from '../folds.ts';
import { ofFolder, whereIs } from '../foldered.ts';
import { holds, shows } from '../panelsought.ts';
import { projectsFolder, turn, turned } from '../store.ts';
import { Twist } from '../ui.tsx';
import { Sought } from './panelseek.tsx';

export function ProjectsFolder(props: { folder: string; name: string; written: string; children: ComponentChildren }) {
  const found = useContext(Sought);
  const id = ofFolder(props.folder);
  if (!shows(found, id)) return null;
  // Held open by what was typed in the panel's box where something in it was found, whatever its fold was left as.
  const hold = holds(found, id);
  const at = projectsFolderFold(props.folder);
  const open = hold || turned.value.has(at);
  const root = projectsFolder.value;
  const fold = () => !hold && turn(at);
  // Drawn as a project's row is, its arrow and name where theirs are; both fold it, as a branch of the Channels panel.
  return (
    <div data-folder={props.folder}>
      <div class="nav-row">
        <button class="nav-twist" aria-label={open ? `Fold ${props.name}` : `Unfold ${props.name}`} aria-expanded={open} aria-disabled={hold || undefined} onClick={fold}>
          <Twist open={open} />
        </button>
        <button class="nav-item projects-folder" aria-expanded={open} aria-disabled={hold || undefined} title={root ? whereIs(root, props.written) : props.name} onClick={fold}>
          {/* Written as a project's name is, since it stands among them. */}
          <span class="truncate" style="font-weight:600;color:var(--text)">
            {props.name}
          </span>
        </button>
      </div>
      {open && <div class="tree">{props.children}</div>}
    </div>
  );
}
