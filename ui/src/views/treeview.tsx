// A workspace's tree drawn in the side panel's Projects (card 865, G3; `tree.ts`), once it was arranged: its folders,
// its groups (each drawn as a group always is, with its own outline under it), its own pages and channels, and links to
// any resource, each by its own name and mark. A folder is made from the Projects heading (New folder); a group, a line or a
// folder is dragged onto a folder to put it there, or onto the list's top to put it back at the top; a link is put by
// a resource's own menu (Link in this workspace, `pagehead.tsx`) and taken out by its own. A link whose resource is
// gone for good is said under the tree to whoever arranges it, to unlink. Until a workspace is arranged its groups are
// drawn as they always were (`spaces.tsx`).

import { signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import type { Project } from '../api.ts';
import { call } from '../api.ts';
import { opens } from '../address.ts';
import { attempt, channels, projects, turn, turned } from '../store.ts';
import { routeOf } from '../resourced.ts';
import { arrange, readTree, trees } from '../tree.ts';
import type { TreeNode } from '../tree.ts';
import { Modal, Twist, useFocus } from '../ui.tsx';
import type { Mark } from '../linemarks.ts';
import { hashed } from '../kept.ts';
import { MarkOf } from './navtree.tsx';
import { forChannel, More } from './grouped.tsx';
import { offer } from './rowmenu.tsx';
import { RowActs } from './rowacts.tsx';
import { takenOut } from './projectplaced.tsx';

/** What each address a tree draws resolved to, for its name and the page it opens; `false` where it is nothing to this reader. */
const resolved = signal<Record<string, { name: string; open: string; type: string } | false>>({});

/** Asks what an address names, once. */
function ask(address: string): void {
  if (address in resolved.peek()) return;
  resolved.value = { ...resolved.peek(), [address]: false };
  void call<{ name: string; open: string; type: string }>('GET', routeOf(address)).then(
    (found) => (resolved.value = { ...resolved.peek(), [address]: found }),
    () => undefined,
  );
}

/** The mark a resource is drawn with, by its type, as the side panel's lines draw each; a channel by its `#`. A type this does not know is a page. */
const MARKS: Record<string, Mark> = {
  page: { sign: 'page' },
  table: { sign: 'table' },
  record: { sign: 'record' },
  channel: { glyph: '#' },
  repository: { sign: 'git' },
  library: { sign: 'library' },
  agent: { sign: 'robot' },
  process: { sign: 'activity' },
  project: { sign: 'mark' },
  type: { sign: 'type' },
};

/** Where something dragged is put, by what it was dropped on: a folder's id, or none for the top. */
function dropOn(workspace: string, into: string | null) {
  return {
    onDragOver: (event: DragEvent) => {
      if (event.dataTransfer?.types.includes('text/tree-node')) event.preventDefault();
    },
    onDrop: (event: DragEvent) => {
      const node = event.dataTransfer?.getData('text/tree-node');
      if (!node || node === into) return;
      event.preventDefault();
      event.stopPropagation();
      void takenOut(node);
      void attempt(() => arrange(workspace, { op: 'move', nodes: [node], into }));
    },
  };
}

/** What makes a node dragged by its key. */
const dragged = (key: string) => ({
  draggable: true,
  'data-tree-node': key,
  onDragStart: (event: DragEvent) => event.dataTransfer?.setData('text/tree-node', key),
});

/** The tree of `workspace` as it was arranged; `group` draws one group as it is drawn anywhere. */
export function WorkspaceTree({ workspace, group, may, elsewhere, children }: { workspace: string; group: (project: Project) => ComponentChildren; may: boolean; elsewhere: Set<string>; children?: ComponentChildren }) {
  const read = trees.value[workspace];
  if (!read) return null;
  const node = (one: TreeNode): ComponentChildren => {
    if ('folder' in one) return <Folder key={one.folder} workspace={workspace} id={one.folder} name={one.name} items={one.items.map(node)} />;
    const key = one.thing;
    if (key.startsWith('project:')) {
      const project = projects.value.find((each) => each.id === key.slice('project:'.length));
      // One put under another project or in a group is drawn there (card 1476, `foldered.ts`).
      return project && !elsewhere.has(project.id) ? (
        <div key={key} class="tree-node" {...dragged(key)}>
          {group(project)}
        </div>
      ) : null;
    }
    return <Line key={key} workspace={workspace} thing={key} may={may} />;
  };
  return (
    <div class="workspace-tree" data-workspace={workspace} {...dropOn(workspace, null)}>
      {read.items.map(node)}
      {children}
      {may && read.gone.map((key) => <Gone key={key} workspace={workspace} link={key} />)}
    </div>
  );
}

/** A folder of the tree's own: folded as anything of the panel is, and what is dropped on it put in it. */
function Folder({ workspace, id, name, items }: { workspace: string; id: string; name: string; items: ComponentChildren }) {
  const at = `tree:${workspace}:${id}`;
  const open = turned.value.has(at);
  return (
    <div class="spaced tree-folder" data-tree-folder={id} {...dragged(id)} {...dropOn(workspace, id)}>
      <div class="nav-row">
        <button class="nav-twist" aria-label={`${open ? 'Fold' : 'Unfold'} ${name}`} aria-expanded={open} onClick={() => turn(at)}>
          <Twist open={open} />
        </button>
        <button class="nav-item tree-folder-name" onClick={() => turn(at)}>
          <span class="glyph" aria-hidden="true">
            <MarkOf mark={{ sign: 'folder' }} />
          </span>
          <span class="truncate">{name}</span>
        </button>
      </div>
      {open && <div class="tree">{items}</div>}
    </div>
  );
}

/**
 * A page, a channel or a link: by its own name and mark, opening its page. A channel's line has the menu its line in the
 * Channels panel has, at its end and by a right press (card 1477): one menu, `forChannel`.
 */
function Line({ workspace, thing, may }: { workspace: string; thing: string; may: boolean }) {
  const link = thing.startsWith('link:');
  const address = link ? thing.slice('link:'.length) : thing;
  ask(address);
  const found = resolved.value[address];
  if (!found) return null;
  const channel = address.startsWith('channel:') ? channels.value.find((one) => one.id === address.slice('channel:'.length)) : undefined;
  return (
    <div
      class="nav-row tree-line"
      {...dragged(thing)}
      data-tree-link={link ? address : undefined}
      onContextMenu={
        channel
          ? (event: MouseEvent) => {
              event.preventDefault();
              offer({ x: event.clientX, y: event.clientY }, forChannel(channel));
            }
          : undefined
      }
    >
      <button class="nav-item" title={link ? `${found.name}: linked here, where it is not kept` : found.name} onClick={() => opens(`${location.origin}${found.open}`)}>
        <span class="glyph" aria-hidden="true">
          <MarkOf mark={Object.hasOwn(MARKS, found.type) ? MARKS[found.type]! : MARKS.page!} />
        </span>
        <span class="truncate">{found.name}</span>
      </button>
      {link && may && (
        <button class="ghost icon tree-unlink" aria-label={`Unlink ${found.name}`} title="Take this link out of the workspace" onClick={() => void attempt(() => arrange(workspace, { op: 'unlink', link: thing }))}>
          ×
        </button>
      )}
      {channel && (
        <RowActs>
          <More label={`More for ${hashed(channel)}`} items={() => forChannel(channel)} />
        </RowActs>
      )}
    </div>
  );
}

/** A link whose resource is gone for good, said to whoever arranges the tree, who may take it out. */
function Gone({ workspace, link }: { workspace: string; link: string }) {
  return (
    <div class="nav-row tree-gone faint">
      <span class="truncate">{link.slice('link:'.length)} is gone for good</span>
      <button class="ghost link" onClick={() => void attempt(() => arrange(workspace, { op: 'unlink', link }))}>
        Unlink
      </button>
    </div>
  );
}

/** The workspace a new folder is being named for, from the Projects heading's folder button; nothing otherwise. */
export const newFolderFor = signal<string | null>(null);

/** Names a new folder of the workspace's tree, made at the end of its top. */
export function NewFolderAsk() {
  const workspace = newFolderFor.value;
  const [name, setName] = useState('');
  const field = useFocus<HTMLInputElement>();
  if (!workspace) return null;
  const close = () => {
    newFolderFor.value = null;
    setName('');
  };
  const make = (event: Event) => {
    event.preventDefault();
    const called = name.trim();
    if (!called) return;
    close();
    void attempt(async () => {
      // Made against what the tree drew at its top, read first where it was not.
      if (!trees.peek()[workspace]) await readTree(workspace);
      return arrange(workspace, { op: 'folder', name: called });
    });
  };
  return (
    <Modal onClose={close}>
      <h2>New folder</h2>
      <form class="stack" onSubmit={make}>
        <label>
          Name
          <input ref={field} required value={name} aria-label="Name of the new folder" onInput={(event) => setName(event.currentTarget.value)} />
        </label>
        <p class="faint" style="margin:0;font-size:calc(12px * var(--size))">
          A folder of this workspace's own, in its Projects: groups and what is linked are dragged into it. It changes where they are shown, and nothing of who may read them.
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
