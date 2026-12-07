// A 3D model drawn on a canvas, to be turned about, zoomed and moved:
// three.js and its loaders, in a part of the client of its own that is
// loaded only when a model is first opened (`views/modelview.tsx` imports
// it with `import()`), so nothing else grows by it.
//
// It draws when something changes and at no other time: a turn, a zoom, a
// move, the room changing size, the light or dark changing. Nothing runs
// while it is only looked at.
//
// **Nothing from anywhere else.** A glTF's files beside it are read from
// the daemon by the address `beside` gives for each (`known.ts` says which
// are refused before this is asked); one held in its address (`data:`), or
// a picture a `.glb` holds, which the loader hands itself as a `blob:`, is
// read from there. Every other address is handed nothing. The decoders of
// compressed glTF (Draco, meshopt, KTX2), which three ships: meshopt's is
// built into this part; the Draco and Basis decoders, which run in a
// worker, are handed in by whoever draws (`Decoders`): the client's are
// served beside it (`/lib/draco/`, `/lib/basis/`, `decoders.ts`), and a
// site's viewer hands in none (`site.ts`).

import {
  Color,
  DirectionalLight,
  DoubleSide,
  GridHelper,
  Group,
  HemisphereLight,
  LoadingManager,
  Mesh,
  MeshStandardMaterial,
  NeutralToneMapping,
  Object3D,
  PerspectiveCamera,
  PMREMGenerator,
  Scene,
  Sphere,
  Box3,
  Vector3,
  WebGLRenderer,
} from 'three';
import type { BufferGeometry } from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { RoomEnvironment } from 'three/examples/jsm/environments/RoomEnvironment.js';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { OBJLoader } from 'three/examples/jsm/loaders/OBJLoader.js';
import { STLLoader } from 'three/examples/jsm/loaders/STLLoader.js';
import { MeshoptDecoder } from 'three/examples/jsm/libs/meshopt_decoder.module.js';
import type { Measured, ModelKind } from './known.ts';
import { Unread } from './known.ts';
import { measured } from './measure.ts';

/**
 * The decoders of compressed glTF that run in a worker (Draco, KTX2), handed in by whoever draws: the client hands
 * them in (`decoders.ts`), and a site's viewer, whose frame may make no worker, hands in none (card 910, C8). So
 * this part imports neither, and a build of it for a site makes no worker.
 */
export type Decoders = (loader: GLTFLoader, renderer: WebGLRenderer) => () => void;
/** What a glTF's own addresses are read against, so that each comes to `beside` and to nothing else. */
const BESIDE = 'beside:';
/** What an address that leads nowhere this reads is handed: nothing. */
const NOWHERE = 'data:application/octet-stream,';

/** The colours a model is drawn among: the page's, as the browser computes its tokens. */
export interface Look {
  background: string;
  grid: string;
  gridCentre: string;
}

/** What a model is to be drawn from. */
export interface Model {
  bytes: ArrayBuffer;
  kind: ModelKind;
  /** The address on the daemon of a file a glTF names (as it writes it), or nothing where it is not read. */
  beside: (uri: string) => string | null;
  name: string;
}

/** A model being drawn, and what can be done to how it is seen. */
export interface Drawn {
  measured: Measured;
  /** Seen from where it was first seen. */
  reset(): void;
  /** Fitted to the room again, from where it is seen now. */
  fit(): void;
  floor(shown: boolean): void;
  look(look: Look): void;
  /**
   * Draws `model` in place of what is drawn, seen from where it is seen
   * now: the same file saved again. Throws where it cannot be read, and
   * what was drawn stays. Where `wanted` says by the time it is read that
   * it is wanted no more (a newer one is being read), it is let go of and
   * nothing changes: `null`.
   */
  swap(model: Model, wanted: () => boolean): Promise<Measured | null>;
  dispose(): void;
}

/** Whether this browser can draw here at all: three draws with WebGL 2. */
export function canDraw(): boolean {
  try {
    const probe = document.createElement('canvas');
    const context = probe.getContext('webgl2');
    context?.getExtension('WEBGL_lose_context')?.loseContext();
    return context !== null;
  } catch {
    return false;
  }
}

/** The direction a model is first seen from: from the front, a little to its right and above it. */
const FIRST = new Vector3(0.55, 0.42, 1).normalize();

function loadGltf(model: Model, renderer: WebGLRenderer, decoders: Decoders | null): Promise<Object3D> {
  const manager = new LoadingManager();
  manager.setURLModifier((url) => {
    if (url.startsWith(BESIDE)) return model.beside(url.slice(BESIDE.length)) ?? NOWHERE;
    return /^(data|blob):/i.test(url) ? url : NOWHERE;
  });
  const loader = new GLTFLoader(manager).setMeshoptDecoder(MeshoptDecoder);
  const letGoOfDecoders = decoders?.(loader, renderer);
  return new Promise<Object3D>((done, failed) => {
    loader.parse(
      model.bytes,
      BESIDE,
      (gltf) => {
        const scene = gltf.scene ?? gltf.scenes?.[0];
        if (scene) done(scene);
        else failed(new Unread(`${model.name} holds no scene to draw.`));
      },
      (err) => failed(err),
    );
  }).finally(() => {
    // Each decoder made a worker that is not needed once the model is read.
    letGoOfDecoders?.();
  });
}

/**
 * What an OBJ or an STL is drawn in, which say nothing of what they are
 * made of (an OBJ's materials file is not read): one grey, each face flat
 * as it is, from either side, since such files often say nothing of which
 * way a face looks (an STL's normals are often nothing) or say it wrongly.
 */
const plain = (coloured: boolean) => new MeshStandardMaterial({ color: coloured ? 0xffffff : 0xb4b8bf, vertexColors: coloured, roughness: 0.6, metalness: 0.05, flatShading: true, side: DoubleSide });

function loadStl(model: Model): Object3D {
  const geometry: BufferGeometry = new STLLoader().parse(model.bytes);
  return new Mesh(geometry, plain(Boolean((geometry as { hasColors?: boolean }).hasColors)));
}

function loadObj(model: Model): Object3D {
  const group = new OBJLoader().parse(new TextDecoder().decode(model.bytes));
  group.traverse((one) => {
    if (!one.isMesh || !one.material) return;
    const coloured = Boolean(one.geometry?.attributes.color);
    for (const material of Array.isArray(one.material) ? one.material : [one.material]) material.dispose();
    one.material = plain(coloured);
  });
  return group;
}

async function loaded(model: Model, renderer: WebGLRenderer, decoders: Decoders | null): Promise<Object3D> {
  if (model.kind === 'glb' || model.kind === 'gltf') return loadGltf(model, renderer, decoders);
  if (model.kind === 'obj') return loadObj(model);
  return loadStl(model);
}

/** What `model` is to be drawn as, or why it cannot be: it cannot be read, or holds nothing to draw. */
async function readable(model: Model, renderer: WebGLRenderer, decoders: Decoders | null): Promise<Object3D> {
  const object = await loaded(model, renderer, decoders);
  if (measured(object).triangles > 0) return object;
  let other = false;
  object.traverse((one) => {
    other ||= Boolean(one.isLine || one.isPoints);
  });
  if (other) return object;
  letGo(object);
  throw new Unread(`${model.name} has nothing in it to draw.`);
}

/** Lets go of what the graphics hold for everything under `root`. */
function letGo(root: Object3D) {
  root.traverse((one) => {
    one.geometry?.dispose();
    for (const material of Array.isArray(one.material) ? one.material : one.material ? [one.material] : []) {
      // Its pictures are what of it the graphics hold most of.
      for (const value of Object.values(material) as ({ isTexture?: boolean; dispose?: () => void } | null)[]) {
        if (value?.isTexture) value.dispose?.();
      }
      material.dispose();
    }
  });
}

/**
 * Draws `model` on `canvas`, filling the canvas's parent, among `look`'s colours, decoding with `decoders` where it
 * is handed some. Throws where it cannot be read.
 */
export async function draw(canvas: HTMLCanvasElement, model: Model, look: Look, decoders: Decoders | null = null): Promise<Drawn> {
  // The drawing is kept so that what is drawn can be read back (a check reads it).
  const renderer = new WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  renderer.toneMapping = NeutralToneMapping;
  const scene = new Scene();
  const environment = new PMREMGenerator(renderer);
  const room = new RoomEnvironment();
  scene.environment = environment.fromScene(room, 0.04).texture;
  scene.environmentIntensity = 0.85;
  room.dispose?.();
  environment.dispose();
  const camera = new PerspectiveCamera(40, 1, 0.01, 1000);
  // A light set that takes no side: a plain room all round (above), a
  // little of the sky and the ground a little apart for what takes no
  // room's light, and a light from where it is seen, so that its shape shows.
  scene.add(new HemisphereLight(0xffffff, 0x8a8a8a, 0.3));
  const key = new DirectionalLight(0xffffff, 0.7);
  key.position.set(0.4, 0.6, 1);
  const ahead = new Object3D();
  ahead.position.set(0, 0, -1);
  key.target = ahead;
  camera.add(key, ahead);
  scene.add(camera);

  let object: Object3D;
  try {
    object = await readable(model, renderer, decoders);
  } catch (err) {
    renderer.dispose();
    renderer.forceContextLoss();
    throw err;
  }

  // What is drawn, and what is known of where it is: given again when the file is saved again.
  let said = measured(object);
  let held = new Group();
  let box = new Box3();
  let sphere = new Sphere();
  let radius = 1;
  let grid: GridHelper | null = null;
  let floorShown = true;
  let colours = look;
  const lay = () => {
    scene.background = new Color(colours.background);
    if (grid) {
      scene.remove(grid);
      grid.dispose();
    }
    // A floor under it, as wide as a round number of its lines, its middle under its middle.
    const across = Math.max(box.max.x - box.min.x, box.max.z - box.min.z, radius);
    const step = 10 ** Math.floor(Math.log10(across / 5));
    const lines = Math.min(200, Math.ceil((across * 2) / step / 2) * 2);
    grid = new GridHelper(lines * step, lines, new Color(colours.gridCentre), new Color(colours.grid));
    grid.position.set(sphere.center.x, box.min.y, sphere.center.z);
    grid.visible = floorShown;
    scene.add(grid);
  };
  const place = (read: Object3D, kind: ModelKind) => {
    // An STL stands on its Z as a printer's model does; three stands on its Y.
    held = new Group();
    if (kind === 'stl') held.rotation.x = -Math.PI / 2;
    held.add(read);
    scene.add(held);
    held.updateMatrixWorld(true);
    box = new Box3().setFromObject(held, true);
    sphere = box.getBoundingSphere(new Sphere());
    radius = sphere.radius > 0 ? sphere.radius : 1;
    camera.near = radius / 200;
    camera.far = radius * 400;
    camera.updateProjectionMatrix();
    lay();
  };
  place(object, model.kind);

  const controls = new OrbitControls(camera, canvas);
  const render = () => renderer.render(scene, camera);
  controls.addEventListener('change', render);

  const fitFrom = (direction: Vector3) => {
    const aspect = camera.aspect || 1;
    const half = (camera.fov * Math.PI) / 360;
    // As far off as keeps the whole of it in the narrower of the two ways the room is.
    const narrow = aspect < 1 ? Math.atan(Math.tan(half) * aspect) : half;
    const distance = (radius / Math.sin(narrow)) * 1.08;
    controls.target.copy(sphere.center);
    camera.position.copy(sphere.center).addScaledVector(direction.clone().normalize(), distance);
    controls.minDistance = radius / 50;
    controls.maxDistance = distance * 20;
    controls.update();
    render();
  };

  const parent = canvas.parentElement ?? canvas;
  const resize = () => {
    const width = Math.max(1, parent.clientWidth);
    const height = Math.max(1, parent.clientHeight);
    renderer.setSize(width, height, false);
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    render();
  };
  const watching = new ResizeObserver(resize);
  watching.observe(parent);
  resize();
  fitFrom(FIRST);

  return {
    get measured() {
      return said;
    },
    reset: () => fitFrom(FIRST),
    fit: () => fitFrom(camera.position.clone().sub(controls.target).lengthSq() > 0 ? camera.position.clone().sub(controls.target) : FIRST),
    floor: (shown) => {
      floorShown = shown;
      if (grid) grid.visible = shown;
      render();
    },
    look: (now) => {
      colours = now;
      lay();
      render();
    },
    swap: async (next, wanted) => {
      const read = await readable(next, renderer, decoders);
      if (!wanted()) {
        letGo(read);
        return null;
      }
      scene.remove(held);
      letGo(object);
      object = read;
      said = measured(read);
      place(read, next.kind);
      // Seen from where it was: only as near and as far as it can be seen from are its own.
      controls.minDistance = radius / 50;
      controls.maxDistance = Math.max(controls.maxDistance, camera.position.distanceTo(controls.target) * 2);
      controls.update();
      render();
      return said;
    },
    dispose: () => {
      watching.disconnect();
      controls.removeEventListener('change', render);
      controls.dispose();
      grid?.dispose();
      letGo(object);
      scene.environment?.dispose();
      renderer.dispose();
      renderer.forceContextLoss();
    },
  };
}
