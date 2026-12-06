// The viewer a site draws a model block in (card 910, C8): the page `_app/model/index.html`, in a frame of its own,
// with no origin and no worker. It is the client's own drawing part (`drawing.ts`), built a second time by
// `build.mjs` with three left to the page's import map (`three`, `three/addons/`, beside it under `_app/three/`) and
// no decoder handed in: so one drawing code draws in the factory and on the site.
//
// What it draws is said after its `#`: `file=<project>/<path>` and `alt=<words>`, read only as an ordinary path,
// and fetched from the site's `assets/_files/` beside it, as the live preview serves it and an export writes it. A
// glTF's files beside it are read from there too; one it names elsewhere, a model the site cannot decode (Draco,
// KTX2 needed), or one that is not there, is said in a sentence, never a blank canvas.

import { draw, canDraw } from './drawing.ts';
import type { Look } from './drawing.ts';
import { besideFile, gltfJsonOf, modelKind, neighboursOf, neighboursRefused, noWebglSaid, undecodedOf, undecodedSaid, unreadSaid } from './known.ts';

/** Where the model's files are, from this page. */
const FILES = '../../assets/_files/';

/** What the address after the `#` says, where it says an ordinary path of a project. */
export function asked(hash: string): { project: string; path: string; alt: string } | null {
  const said = new URLSearchParams(hash.replace(/^#/, ''));
  const file = said.get('file') ?? '';
  const parts = file.split('/');
  const ordinary = parts.length >= 2 && parts.every((part) => part !== '' && part !== '.' && part !== '..' && !part.includes('\\') && !part.includes(':'));
  if (!ordinary) return null;
  return { project: parts[0]!, path: parts.slice(1).join('/'), alt: said.get('alt') ?? '' };
}

const fileUrl = (project: string, path: string) => `${FILES}${encodeURIComponent(project)}/${path.split('/').map(encodeURIComponent).join('/')}`;

function say(words: string) {
  const said = document.getElementById('said')!;
  said.textContent = words;
  said.hidden = false;
  document.getElementById('model')!.hidden = true;
}

/** The colours it is drawn among: the light or dark the reader's browser prefers. */
function look(): Look {
  const dark = matchMedia('(prefers-color-scheme: dark)').matches;
  return dark ? { background: '#16181d', grid: '#2a2e36', gridCentre: '#3a404b' } : { background: '#f6f7f9', grid: '#dde1e7', gridCentre: '#c5cbd5' };
}

async function main() {
  const wanted = asked(location.hash);
  if (!wanted) return say('This model block names no file of a project to draw.');
  const { project, path, alt } = wanted;
  const canvas = document.getElementById('model') as HTMLCanvasElement;
  canvas.setAttribute('aria-label', alt || path);
  document.body.style.background = look().background;
  const kind = modelKind(path);
  if (!kind) return say(`${path} is no model this draws: a glTF, a binary glTF, an OBJ or an STL.`);
  if (!canDraw()) return say(noWebglSaid(path));
  const answer = await fetch(fileUrl(project, path)).catch(() => null);
  if (!answer?.ok) return say(`${path} is not on this site: it was left out, or is not there.`);
  const bytes = await answer.arrayBuffer();
  try {
    if (kind === 'glb' || kind === 'gltf') {
      const json = gltfJsonOf(bytes, kind, path);
      const undecoded = undecodedOf(json);
      if (undecoded) return say(undecodedSaid(path, undecoded));
      const refused = neighboursRefused(path, neighboursOf(json, path), null);
      if (refused) return say(refused);
    }
    const beside = (uri: string) => {
      const file = besideFile(path, uri);
      return file === null ? null : fileUrl(project, file);
    };
    await draw(canvas, { bytes, kind, beside, name: path.split('/').pop() ?? path }, look());
    document.body.dataset.drawn = 'yes';
  } catch (err) {
    say(unreadSaid(path, err));
  }
}

if (typeof document !== 'undefined') void main();
