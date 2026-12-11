// Files put in a project from somewhere else, pasted into a document or
// dropped on a folder (`brought.ts` says where each goes and how it is
// written). They are sent one at a time, so that a few large pictures do
// not take the daemon's memory at once, and each is said among the toasts
// while it goes, with how far it has come. One that would be refused is
// said before anything is sent: nothing in it, or more than the daemon
// takes (`most_file_bytes` of `/api/meta`).

import { signal } from '@preact/signals';
import { useState } from 'preact/hooks';
import { bringFile } from '../api.ts';
import { addressFrom, besideOf, carriesFiles, progressSaid, refusedBefore, writtenAs } from '../brought.ts';
import type { Brought } from '../brought.ts';
import { folderOf } from '../library.ts';
import { collections, meta, toast } from '../store.ts';
import type { Taking } from '../editor/codemirror.ts';
import type { Picturing } from '../write/pictured.ts';
import { pasted } from './attaching.tsx';
import { toAttach } from './attachmany.tsx';

/** A file on its way. */
interface Arriving {
  key: number;
  name: string;
  sent: number;
  total: number;
}

const arriving = signal<Arriving[]>([]);
let counted = 0;

/** The most a file can be where the daemon is from before it said so: what it took then. */
const MOST_BEFORE = 32 * 1024 * 1024;

/** Puts `files` in `folder` of `project`, one at a time, saying how far each has come: those put in, in order. Any refused is said. */
export async function bring(project: string, folder: string, files: File[]): Promise<Brought[]> {
  const put: Brought[] = [];
  const most = meta.value?.most_file_bytes ?? MOST_BEFORE;
  // Any too large named in one line, and many asked about first, as everywhere files are attached (card 1184).
  for (const file of await toAttach(files, most)) {
    const refused = refusedBefore(file, most);
    if (refused) {
      toast(refused, true);
      continue;
    }
    const key = (counted += 1);
    arriving.value = [...arriving.value, { key, name: file.name || 'A file', sent: 0, total: file.size }];
    try {
      put.push(
        await bringFile(project, folder, file, (sent, total) => {
          arriving.value = arriving.value.map((one) => (one.key === key ? { ...one, sent, total } : one));
        }),
      );
    } catch (err) {
      toast(err instanceof Error ? err.message : String(err), true);
    } finally {
      arriving.value = arriving.value.filter((one) => one.key !== key);
    }
  }
  return put;
}

/** Files dropped on a folder: put in it, and said once they are. */
export async function dropped(project: string, folder: string, files: File[]): Promise<void> {
  const put = await bring(project, folder, files);
  if (put.length === 0) return;
  const where = folder ? `${folder}/` : 'the project';
  toast(put.length === 1 ? `${put[0]!.name} is in ${where}.` : `${put.length} files are in ${where}.`);
}

/** Files dropped on a library (its line in the side panel): put in its own folder. */
export async function droppedInLibrary(project: string, name: string, files: File[]): Promise<void> {
  const library = (collections.value[project] ?? []).find((one) => one.name === name);
  if (library) await dropped(project, folderOf(library), files);
}

/** How a document of a project takes what is pasted or dropped in it: kept beside it, each written as a picture or a link. */
export function besideDocument(project: string, document: string): Picturing {
  return {
    record: null,
    files: { project, document },
    attach: async (files) =>
      (await bring(project, besideOf(document), files)).map((one) => ({ to: addressFrom(document, one.path), caption: '', picture: one.shown === 'picture', name: one.name })),
  };
}

/** How a document's source takes what is pasted or dropped in it: kept beside it as in Write, and written in where it was put. */
export function sourceTaking(project: string, document: string): Taking {
  const take = async (files: File[], put: (lines: string[]) => void) => put((await bring(project, besideOf(document), files)).map((one) => writtenAs(one, document)));
  return {
    paste: (event, put) => {
      pasted(event, (files) => take(files, put), (line) => line && toast(line, true));
      return event.defaultPrevented;
    },
    drop: (files, put) => void take(files, put),
  };
}

/**
 * What makes places files can be dropped on: each place's handlers, by
 * the folder it stands for, and which one a drag of files is over now,
 * which is drawn outlined. A place inside another takes the drop itself.
 * Nothing but a drag of files from outside the page is taken.
 */
export function useDropping(onFiles: (folder: string, files: File[]) => void) {
  const [over, setOver] = useState<string | null>(null);
  return {
    over,
    on: (folder: string) => ({
      onDragOver: (event: DragEvent) => {
        if (!carriesFiles(event.dataTransfer?.types)) return;
        event.preventDefault();
        event.stopPropagation();
        if (event.dataTransfer) event.dataTransfer.dropEffect = 'copy';
        if (over !== folder) setOver(folder);
      },
      onDragLeave: (event: DragEvent) => {
        const to = event.relatedTarget;
        if (to instanceof Node && (event.currentTarget as HTMLElement).contains(to)) return;
        setOver((now) => (now === folder ? null : now));
      },
      onDrop: (event: DragEvent) => {
        setOver(null);
        const files = [...(event.dataTransfer?.files ?? [])];
        if (files.length === 0) return;
        event.preventDefault();
        event.stopPropagation();
        onFiles(folder, files);
      },
    }),
  };
}

/** What is on its way, among the toasts: a line each, with how far it has come. */
export function Arriving() {
  return (
    <>
      {arriving.value.map((one) => (
        <div key={one.key} class="toast bringing" aria-label={`Putting in ${one.name}`}>
          <span class="truncate">Putting in {one.name}</span>
          <progress max={Math.max(one.total, 1)} value={one.sent} />
          <span class="faint">{progressSaid(one.sent, one.total)}</span>
        </div>
      ))}
    </>
  );
}
