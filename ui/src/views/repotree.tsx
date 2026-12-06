// A project's folder on its Repo page as a tree, as the side panel draws
// one: each folder a line with its toggle (a box with + or −, or the
// chevron where the reader chose chevrons) that unfolds what is in it
// beneath it, one step in, and each file a line that opens it in a tab.
// Nothing is a page of its own: a folder unfolds where it is.
//
// It is worked by the keys the side panel's trees are (`treekeys.ts`, the
// `tree` context): the arrows and j and k along the lines, Right or l
// unfolds or goes in, Left or h folds or goes up, Enter opens a file or
// folds a folder, `o` opens a file beside the page, a letter goes to a
// name. Which folders are unfolded is kept by the page's tab (`useKept`),
// so the tab shown again is as it was left. What is in each folder and how
// much of it is drawn at once is `repotree.ts`.

import { useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import type { Entry } from '../api.ts';
import { names } from '../inplace.ts';
import { FILE, FILES_FOLDER, NOTHING_INSIDE } from '../linemarks.ts';
import { FIRST, byFolder, moreSays, turnedIn } from '../repotree.ts';
import { active, openTab, tabKey } from '../store.ts';
import { asOpened } from '../tab.ts';
import { keepTree } from '../treekeys.ts';
import { Twist } from '../ui.tsx';
import { ago, classes, fileSize, when } from '../util.ts';
import { MarkOf } from './navtree.tsx';
import { useKept } from './returned.tsx';

/** The tree of a project's folder `folder`, of the entries the page has of the project. */
export function RepoTree({ project, folder, entries }: { project: string; folder: string; entries: Entry[] }) {
  const under = useMemo(() => byFolder(entries), [entries]);
  // Which folders are unfolded, by path, as the tab was left.
  const [unfolded, setUnfolded] = useKept<string[]>(`repo:unfolded:${project}`, []);
  const tree = useRef<HTMLDivElement>(null);
  // Kept as the side panel's tree is, for keys alone: one line tabbed into, each saying how deep it is.
  useLayoutEffect(() => (tree.current ? keepTree(tree.current) : undefined), []);
  const open = new Set(unfolded);
  const turn = (path: string) => setUnfolded((was) => turnedIn(was, path));
  const here = under.get(folder) ?? [];
  return (
    <div ref={tree} class="page-tree repo-tree" aria-label={`What is in ${folder || 'the repo'}`}>
      <Lines project={project} entries={here} under={under} open={open} turn={turn} />
      {here.length === 0 && <p class="faint repo-empty">This folder is empty.</p>}
    </div>
  );
}

interface LinesProps {
  project: string;
  entries: Entry[];
  under: Map<string, Entry[]>;
  open: Set<string>;
  turn: (path: string) => void;
}

/** The lines of one folder: the first `FIRST` of them, and a line that draws more where it holds more. */
function Lines({ project, entries, under, open, turn }: LinesProps) {
  const [drawn, setDrawn] = useState(FIRST);
  const left = entries.length - drawn;
  return (
    <>
      {entries.slice(0, drawn).map((entry) => (
        <EntryLine key={entry.path} project={project} entry={entry} under={under} open={open} turn={turn} />
      ))}
      {left > 0 && (
        <div class="nav-row nav-line marked inner repo-line">
          <span class="nav-twist" aria-hidden="true" />
          <button class="nav-item repo-more" onClick={() => setDrawn((was) => was + FIRST)}>
            <span class="glyph" aria-hidden="true">
              <MarkOf mark={{ sign: 'more' }} />
            </span>
            <span class="truncate">{moreSays(left)}</span>
          </button>
        </div>
      )}
    </>
  );
}

/** One entry: a folder with its toggle and what is in it while unfolded, or a file that opens in a tab. */
function EntryLine({ project, entry, under, open, turn }: Omit<LinesProps, 'entries'> & { entry: Entry }) {
  const unfolded = entry.dir && open.has(entry.path);
  const tab = entry.dir ? null : asOpened({ kind: 'file', project, path: entry.path });
  const current = tab !== null && active.value === tabKey(tab);
  const inside = unfolded ? (under.get(entry.path) ?? []) : [];
  return (
    <div class="repo-entry" data-path={entry.path}>
      <div class={classes('nav-row', 'nav-line', 'marked', 'inner', 'repo-line', current && 'current')}>
        {entry.dir ? (
          <button class="nav-twist" aria-label={unfolded ? `Fold ${entry.name}` : `Unfold ${entry.name}`} aria-expanded={unfolded} onClick={() => turn(entry.path)}>
            <Twist open={unfolded} />
          </button>
        ) : (
          <span class="nav-twist" aria-hidden="true" />
        )}
        <button
          class="nav-item"
          aria-current={current || undefined}
          // A folder's name folds it, and says whether it is unfolded as its toggle does; a file's says what it opens.
          aria-expanded={entry.dir ? unfolded : undefined}
          data-names={tab ? names(tab) : undefined}
          title={entry.path}
          onClick={() => (entry.dir ? turn(entry.path) : openTab(tab!))}
        >
          <span class="glyph" aria-hidden="true">
            <MarkOf mark={entry.dir ? FILES_FOLDER.mark : FILE.mark} />
          </span>
          <span class="truncate">{entry.name}</span>
        </button>
        <span class="repo-size">{entry.dir ? '' : fileSize(entry.size)}</span>
        <span class="repo-when" title={when(entry.modified)}>
          {ago(entry.modified)}
        </span>
      </div>
      {unfolded && (
        <div class="tree">
          {inside.length === 0 ? <span class="nav-note inside">{NOTHING_INSIDE}</span> : <Lines project={project} entries={inside} under={under} open={open} turn={turn} />}
        </div>
      )}
    </div>
  );
}
