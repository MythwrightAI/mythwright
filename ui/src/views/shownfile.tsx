// A file of a project that is not text, opened as itself: a picture full
// size or fitted, with the pictures of its folder a step away; a PDF in
// the browser's own viewer; a video or a sound in the browser's player;
// and anything else by its name, its size and what it is, to download.
// Which is decided by its name (`shownOf` in `brought.ts`).
//
// Each is the file as the daemon hands it over (`/raw`): told what it is,
// told not to guess, and kept from running anything (a PDF is opened by
// the browser's viewer, which runs nothing of it on this page). Saved
// again, each is read again where it is (`resaved.ts`); a video or a sound
// goes on from where it was played to. One that is not there any more says
// so, and is shown again if it comes back.

import type { ComponentChildren } from 'preact';
import { useRef } from 'preact/hooks';
import { projectFileUrl } from '../api.ts';
import { folderOfPath, picturesIn, stepped } from '../brought.ts';
import { inPlace } from '../inplace.ts';
import { goneSaid } from '../resaved.ts';
import { closeTab, openTab, trees } from '../store.ts';
import { tabKey } from '../tab.ts';
import { Empty } from '../ui.tsx';
import { fileSize } from '../util.ts';
import { Stage } from './gallery.tsx';
import { fileNow, resaved } from './resaved.ts';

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

/** What is shown in place of a file that is not there any more. */
function Gone({ path }: { path: string }) {
  return (
    <div class="file-kept">
      <Empty title={nameOf(path)}>
        <span class="faint picture-gone">{goneSaid(path)}</span>
      </Empty>
    </div>
  );
}

/** A PDF in the browser's own viewer, in the page where the file would be. */
export function PdfFile({ project, path, head }: { project: string; path: string; head: ComponentChildren }) {
  const { key, own } = resaved(project, [path]);
  return (
    <div class="split">
      {head}
      <div class="file-shown">{own.there === false ? <Gone path={path} /> : <iframe class="file-pdf" title={nameOf(path)} src={fileNow(project, path, key)} />}</div>
    </div>
  );
}

/** A video or a sound, in the browser's own player: read again where it is saved again, from where it was played to. */
export function PlayedFile({ project, path, head, video }: { project: string; path: string; head: ComponentChildren; video: boolean }) {
  const { key, own } = resaved(project, [path]);
  const src = fileNow(project, path, key);
  // Where it was played to, and whether it was playing, as the version before was let go of.
  const was = useRef<{ path: string; at: number; playing: boolean } | null>(null);
  const keep = (event: { currentTarget: HTMLMediaElement }) => {
    const player = event.currentTarget;
    // Said as another version begins to load, it is of nothing yet: where the one before was is kept.
    if (player.readyState === HTMLMediaElement.HAVE_NOTHING) return;
    was.current = { path, at: player.currentTime, playing: !player.paused };
  };
  const goOn = (event: { currentTarget: HTMLMediaElement }) => {
    const player = event.currentTarget;
    const kept = was.current;
    if (!kept || kept.path !== path) return;
    player.currentTime = Math.min(kept.at, Number.isFinite(player.duration) ? player.duration : kept.at);
    if (kept.playing) void player.play().catch(() => {});
  };
  const said = { src, controls: true, preload: 'metadata' as const, 'aria-label': nameOf(path), onTimeUpdate: keep, onPause: keep, onLoadedMetadata: goOn };
  return (
    <div class="split">
      {head}
      {own.there === false ? (
        <div class="file-shown">
          <Gone path={path} />
        </div>
      ) : (
        <div class="file-shown file-played">{video ? <video class="file-video" {...said} /> : <audio class="file-sound" {...said} />}</div>
      )}
    </div>
  );
}

/** Anything nothing here shows: what it is called, how large it is, and a way to keep a copy. */
export function KeptFile({ project, path, head, why }: { project: string; path: string; head: ComponentChildren; why?: string }) {
  const entry = (trees.value[project] ?? []).find((one) => one.path === path);
  if (resaved(project, [path]).own.there === false)
    return (
      <div class="split">
        {head}
        <Gone path={path} />
      </div>
    );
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
