// A 3D model of a project's, as far as it is known without drawing it:
// which files are models and of what kind, the files a glTF reads beside
// it, and how its size and its triangles are said. Nothing of the drawing
// library is in it, so that the rest of the client never loads that
// library and its tests can read it; `drawing.ts` draws, and
// `views/modelview.tsx` shows.
//
// **What a glTF reads beside it.** A `.gltf` is JSON that names its
// buffers and its pictures by addresses from where it is
// (`scene.bin`, `textures/wood.png`), as a document names its files; a
// `.glb` holds them, and may name some too. Each is found as a document's
// address is (`fileFrom` in `brought.ts`): from the model's folder, within
// the project. One held in the address itself (`data:`) is read from
// there. One at an address elsewhere, or out of the project, is never
// fetched: the model is refused, saying which, before anything is read.

import { fileFrom, shownOf } from '../brought.ts';

/** The kinds of model there are, by the end of a name. */
export type ModelKind = 'glb' | 'gltf' | 'obj' | 'stl';

/** The kind of model a file is by its name, or nothing for one that is no model. */
export function modelKind(path: string): ModelKind | null {
  if (shownOf(path) !== 'model') return null;
  return path.slice(path.lastIndexOf('.') + 1).toLowerCase() as ModelKind;
}

/** What a kind of model is called, for a line or a tile. */
export const KIND_CALLED: Record<ModelKind, string> = { glb: 'binary glTF', gltf: 'glTF', obj: 'OBJ', stl: 'STL' };
const ONE_OF: Record<ModelKind, string> = { glb: 'a binary glTF', gltf: 'a glTF', obj: 'an OBJ', stl: 'an STL' };

const nameOf = (path: string) => path.split('/').pop() ?? path;

/** A sentence, said as it is where a model could not be read. */
export class Unread extends Error {}

/**
 * The JSON a glTF is, from its bytes: the file itself for a `.gltf`, the
 * first chunk of a `.glb` (after its header: `glTF`, version 2, its
 * length; the chunk's length and `JSON`). Throws `Unread` with why, for a
 * file that is not one.
 */
export function gltfJsonOf(bytes: ArrayBuffer, kind: 'glb' | 'gltf', path: string): GltfJson {
  const name = nameOf(path);
  let text: string;
  if (kind === 'glb') {
    const view = new DataView(bytes);
    if (bytes.byteLength < 20 || view.getUint32(0, true) !== 0x46546c67) throw new Unread(`${name} is not a binary glTF: it does not begin as one does.`);
    const version = view.getUint32(4, true);
    if (version !== 2) throw new Unread(`${name} is a binary glTF of version ${version}, and only version 2 is drawn here.`);
    const length = view.getUint32(12, true);
    if (view.getUint32(16, true) !== 0x4e4f534a || 20 + length > bytes.byteLength) throw new Unread(`${name} is not a whole binary glTF: what it says of itself is not in it.`);
    text = new TextDecoder().decode(new Uint8Array(bytes, 20, length));
  } else {
    text = new TextDecoder().decode(bytes);
  }
  let json: unknown;
  try {
    json = JSON.parse(text);
  } catch {
    throw new Unread(`${name} is not a glTF: what it holds is not JSON.`);
  }
  if (typeof json !== 'object' || json === null || Array.isArray(json)) throw new Unread(`${name} is not a glTF: what it holds is not one.`);
  const asset = (json as GltfJson).asset;
  const major = typeof asset?.version === 'string' ? asset.version.split('.')[0] : undefined;
  if (major !== '2') throw new Unread(`${name} is a glTF of version ${asset?.version ?? 'none it says'}, and only version 2 is drawn here.`);
  return json as GltfJson;
}

/** As much of a glTF's JSON as is read here. */
export interface GltfJson {
  asset?: { version?: unknown };
  buffers?: { uri?: unknown }[];
  images?: { uri?: unknown }[];
  extensionsUsed?: unknown;
  extensionsRequired?: unknown;
}

/** The files a glTF reads, sorted by where each is. */
export interface Neighbours {
  /** Files of the project, from its top, each once, in the order the model names them. */
  files: string[];
  /** Addresses that lead elsewhere or out of the project, as the model writes them. */
  elsewhere: string[];
}

/** The files a glTF at `path` reads besides itself: its buffers' and its pictures' addresses. */
export function neighboursOf(json: GltfJson, path: string): Neighbours {
  const files: string[] = [];
  const elsewhere: string[] = [];
  const addresses = [...(json.buffers ?? []), ...(json.images ?? [])].map((one) => one?.uri).filter((uri): uri is string => typeof uri === 'string' && uri !== '');
  for (const uri of addresses) {
    if (/^data:/i.test(uri)) continue;
    const file = besideFile(path, uri);
    if (file === null) {
      if (!elsewhere.includes(uri)) elsewhere.push(uri);
    } else if (!files.includes(file)) files.push(file);
  }
  return { files, elsewhere };
}

/** The file of the project an address in the model at `path` leads to, or nothing where it leads elsewhere. */
export const besideFile = (path: string, uri: string): string | null => fileFrom(path, uri);

/** The extensions a site cannot decode, which need a worker a site's frame may not make (card 910, C8). */
const DRACO = 'KHR_draco_mesh_compression';
const KTX2 = 'KHR_texture_basisu';

/**
 * What a site cannot decode of a glTF, by name, where there is something: Draco used at all, or KTX2 needed (KTX2
 * only used, with other pictures beside it, still draws). As `kernel::gltf::undecoded`, case for case
 * (`gltfcases.json`).
 */
export function undecodedOf(json: GltfJson): 'Draco' | 'KTX2' | null {
  const says = (list: unknown, extension: string) => Array.isArray(list) && list.includes(extension);
  if (says(json.extensionsUsed, DRACO) || says(json.extensionsRequired, DRACO)) return 'Draco';
  return says(json.extensionsRequired, KTX2) ? 'KTX2' : null;
}

/** What a site says of a model it cannot decode. */
export const undecodedSaid = (path: string, what: 'Draco' | 'KTX2') =>
  what === 'Draco'
    ? `${nameOf(path)} is compressed with Draco, which a site cannot decode: save it uncompressed or with meshopt.`
    : `${nameOf(path)}'s pictures are KTX2, which a site cannot decode: save them as PNG or JPEG.`;

/** What is said where a glTF names what is not read: files elsewhere, or files of the project that are not there. */
export function neighboursRefused(path: string, neighbours: Neighbours, present: ((file: string) => boolean) | null): string | null {
  const name = nameOf(path);
  const list = (items: string[]) => (items.length === 1 ? items[0]! : `${items.slice(0, -1).join(', ')} and ${items.at(-1)!}`);
  if (neighbours.elsewhere.length > 0) {
    const shown = neighbours.elsewhere.map((uri) => (uri.length > 80 ? `${uri.slice(0, 77)}...` : uri));
    return `${name} reads ${list(shown)}, which ${shown.length === 1 ? 'is' : 'are'} not in the project; nothing is fetched from anywhere else, so it is not drawn.`;
  }
  const missing = present ? neighbours.files.filter((file) => !present(file)) : [];
  if (missing.length > 0) return `${name} reads ${list(missing)}, which ${missing.length === 1 ? 'is' : 'are'} not there: put ${missing.length === 1 ? 'it' : 'them'} beside it as ${name} names ${missing.length === 1 ? 'it' : 'them'}.`;
  return null;
}

/** How large a model is and how much it holds, as it is measured once loaded (`model/measure.ts`). */
export interface Measured {
  /** Its bounding box along each of its axes, in its own units. */
  size: [number, number, number];
  triangles: number;
}

/** A number as a person reads a measure: three figures at most, a thousand with a comma. */
function figure(value: number): string {
  if (!Number.isFinite(value) || value === 0) return '0';
  const rounded = Number(value.toPrecision(3));
  return rounded.toLocaleString('en-US', { maximumFractionDigits: 6 });
}

/**
 * The line under a model: its bounding box, along its own axes (X × Y ×
 * Z), and how many triangles it has. A glTF is in metres by its standard;
 * OBJ and STL say nothing of their units, so their size is in units.
 */
export function sizeSaid(measured: Measured, kind: ModelKind): string {
  const unit = kind === 'glb' || kind === 'gltf' ? ' m' : ' units';
  const triangles = `${measured.triangles.toLocaleString('en-US')} ${measured.triangles === 1 ? 'triangle' : 'triangles'}`;
  return `${measured.size.map(figure).join(' × ')}${unit} · ${triangles}`;
}

/** What is said where this browser cannot draw a model. */
export const noWebglSaid = (path: string) => `${nameOf(path)} cannot be drawn here: this browser has no WebGL 2, or it is turned off. Download it to open it with a program that draws models.`;

/** What is said where a model could not be read, by what went wrong. */
export function unreadSaid(path: string, err: unknown): string {
  if (err instanceof Unread) return err.message;
  const said = err instanceof Error ? err.message : typeof err === 'string' ? err : '';
  const why = said.trim().replace(/\.$/, '');
  return `${nameOf(path)} could not be read as ${ONE_OF[modelKind(path) ?? 'glb']} model${why ? `: ${why}` : ''}.`;
}
