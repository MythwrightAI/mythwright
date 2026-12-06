// A 3D model on a page (card 910, C8), as plain text: a file of the page's project, a line on what it shows, and how
// tall it is drawn. Read the same by the client, which draws it with card 559's viewer, and by what draws the page
// on a site (`topicsite.ts`), which draws it in a frame of the program's own viewer (`_app/model/`); case for case
// (`modelcases.json`).
//
//   ```model
//   file: models/chair.glb     a glTF, a binary glTF, an OBJ or an STL of the page's project, from its top
//   alt: A wooden chair        what it shows, for a reader who sees no picture
//   height: 420                in pixels; 360 where it says none
//   ```

import { modelKind } from './model/known.ts';

/** A model block as written. */
export interface Modelled {
  file: string;
  alt: string;
  height: number;
}

/** How tall a model is drawn where its block says nothing. */
export const MODEL_HEIGHT = 360;

/** The block read from the lines inside its fence, or what is wrong with it. */
export function modelOf(inside: string): Modelled | { wrong: string } {
  let file: string | null = null;
  let alt = '';
  let height = MODEL_HEIGHT;
  for (const line of inside.split('\n').map((one) => one.trim()).filter(Boolean)) {
    const pair = /^([^:]*):(.*)$/.exec(line);
    if (!pair) return { wrong: `\`${line}\` is not a line of a model block: write \`file:\`, and \`alt:\` and \`height:\`` };
    const key = pair[1]!.trim();
    const value = pair[2]!.trim();
    if (key === 'file') file = value;
    else if (key === 'alt') alt = value;
    else if (key === 'height') {
      const n = Number(value);
      if (!/^\d+$/.test(value) || n < 120 || n > 1200) return { wrong: `\`height: ${value}\` is no height to draw a model at: say a number of pixels from 120 to 1200` };
      height = n;
    } else return { wrong: `a model block has no \`${key}\`: it says \`file:\`, and \`alt:\` and \`height:\`` };
  }
  if (!file) return { wrong: 'a model block names its file: `file: models/chair.glb`, from the top of the page\'s project' };
  const parts = file.split('/');
  if (file.startsWith('/') || parts.some((part) => part === '' || part === '.' || part === '..') || /[\\:]/.test(file)) {
    return { wrong: `\`file: ${file}\` is no file of the page's project: say where it is from the project's top, as \`models/chair.glb\`` };
  }
  if (!modelKind(file)) return { wrong: `\`${file}\` is no model: a block draws a glTF, a binary glTF, an OBJ or an STL` };
  return { file, alt, height };
}

/** What a model block says on a page of no project. */
export const NO_PROJECT = "A model is a file of the page's project: this page is of no project.";
