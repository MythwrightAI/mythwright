// A file of a project that is not text, opened as itself: a picture full
// size or fitted, with the pictures of its folder a step away; a PDF in
// the browser's own viewer; a video or a sound in the browser's player;
// and anything else by its name, its size and what it is, to download.
// Which is decided by its name (`shownOf` in `brought.ts`).
//
// Each is the file as the daemon hands it over (`/raw`): told what it is,
// told not to guess, and kept from running anything (a PDF is opened by
// the browser's viewer, which runs nothing of it on this page).

import type { ComponentChildren } from 'preact';
import { projectFileUrl } from '../api.ts';
import { folderOfPath, picturesIn, stepped } from '../brought.ts';
import { inPlace } from '../inplace.ts';
import { closeTab, fileVersions, openTab, trees } from '../store.ts';
import { tabKey } from '../tab.ts';
import { Empty } from '../ui.tsx';
import { fileSize } from '../util.ts';
import { Stage } from './gallery.tsx';

const nameOf = (path: string) => path.split('/').pop() ?? path;

/** A picture, as large as it is or fitted, among those of its folder, which are stepped through in the same place. */
export function PictureFile({ project, path, head }: { project: string; path: string; head: ComponentChildren }) {
  const others = picturesIn(trees.value[project] ?? [], folderOfPath(path)).map((one) => one.path);
  const step = (by: 1 | -1) => {
    const next = stepped(others, path, by);
    if (!next || next === path) return;
    openTab({ kind: 'file', project, path: next });
    // In the window, where things are tabs, the next is shown in place of this one rather than beside it.
    if (!inPlace) closeTab(tabKey({ kind: 'file', project, path }));
  };
  const at = others.indexOf(path);
  return (
    <div class="split">
      {head}
      <div class="file-shown">
        <Stage project={project} path={path} onStep={others.length > 1 ? step : undefined} count={others.length > 1 && at >= 0 ? `${at + 1} of ${others.length}` : undefined} />
      </div>
    </div>
  );
}

/** A PDF in the browser's own viewer, in the page where the file would be. */
export function PdfFile({ project, path, head }: { project: string; path: string; head: ComponentChildren }) {
  const version = fileVersions.value[`${project}:${path}`] ?? 0;
  return (
    <div class="split">
      {head}
      <div class="file-shown">
        <iframe class="file-pdf" title={nameOf(path)} src={`${projectFileUrl(project, path)}&v=${version}`} />
      </div>
    </div>
  );
}

/** A video or a sound, in the browser's own player. */
export function PlayedFile({ project, path, head, video }: { project: string; path: string; head: ComponentChildren; video: boolean }) {
  const version = fileVersions.value[`${project}:${path}`] ?? 0;
  const src = `${projectFileUrl(project, path)}&v=${version}`;
  return (
    <div class="split">
      {head}
      <div class="file-shown file-played">
        {video ? <video class="file-video" src={src} controls preload="metadata" aria-label={nameOf(path)} /> : <audio class="file-sound" src={src} controls preload="metadata" aria-label={nameOf(path)} />}
      </div>
    </div>
  );
}

/** Anything nothing here shows: what it is called, how large it is, and a way to keep a copy. */
export function KeptFile({ project, path, head, why }: { project: string; path: string; head: ComponentChildren; why?: string }) {
  const entry = (trees.value[project] ?? []).find((one) => one.path === path);
  return (
    <div class="split">
      {head}
      <div class="file-kept">
        <Empty title={nameOf(path)}>
          <span class="faint">
            {entry ? fileSize(entry.size) : ''}
            {entry ? ' · ' : ''}
            {why ?? 'Nothing here shows a file of this kind: download it to open it with a program that does.'}
          </span>
          <a class="file-download" href={projectFileUrl(project, path)} download={nameOf(path)}>
            Download
          </a>
        </Empty>
      </div>
    </div>
  );
}
