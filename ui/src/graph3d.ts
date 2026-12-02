// A workspace's graph in three dimensions: three.js, in a part of the
// client of its own that is loaded only when 3D is first asked for
// (`views/graph.tsx` imports it with `import()`), so nothing else grows by
// it. The things are spheres of one mesh drawn many times (instanced),
// coloured by kind as the flat graph is, the links lines of one geometry;
// turned about by a drag, zoomed by the wheel and moved by a drag with the
// right button (three's orbit controls). Far things fade into the page's
// ground. It draws when asked, as the flat one does, and when the orbit
// moves; nothing runs while it is only looked at. What it hands the
// graphics is changed only where it changed: where things stand only when
// they moved (or another is chosen), their colours only when what is lit
// changes or the theme does, each kind's colour worked out once a theme.

import { AmbientLight, BufferAttribute, BufferGeometry, Color, DirectionalLight, Fog, InstancedMesh, LineBasicMaterial, LineSegments, Matrix4, MeshLambertMaterial, PerspectiveCamera, Scene, SphereGeometry, Vector3, WebGLRenderer } from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { KINDS, radiusOf } from './graph.ts';
import type { Kind } from './graph.ts';
import { litOf, standing } from './graphdraw.ts';
import type { Look, Shown, Surface } from './graphdraw.ts';
import { Spots } from './graphseen.ts';

/** Whether this browser can draw in three dimensions: three draws with WebGL 2, which a browser may lack or have turned off. */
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

/** How large a sphere is beside the flat graph's dot of the same thing: seen nearer, it looks larger. */
const SPHERE = 0.6;
/** Past how many things each sphere is drawn of fewer faces (96, not 280): seen from where the whole graph is, nobody tells them apart, and the graphics draw a third as much. */
const MANY = 2000;
/** How much of its colour a thing that is not lit keeps, the rest the ground's. */
const UNLIT = 0.2;

export class Deep implements Surface {
  readonly dims = 3 as const;
  private readonly renderer: WebGLRenderer;
  private readonly scene = new Scene();
  private readonly camera = new PerspectiveCamera(50, 1, 1, 100000);
  private readonly controls: OrbitControls;
  private width = 1;
  private height = 1;
  private nodes: InstancedMesh | null = null;
  private edges: LineSegments | null = null;
  /** What the meshes were made for: kept where the graph is as large, and coloured again where it is another. */
  private madeFor: Shown['drawn'] | null = null;
  /** Where things stood, and which was chosen, when they were last placed; what was lit when last coloured. */
  private placedFor: { pos: Float32Array | null; chosen: number | null } = { pos: null, chosen: null };
  private colouredFor: { drawn: Shown['drawn'] | null; key: string } = { drawn: null, key: '' };
  /** The middle of the graph and how far its furthest thing is from it, as they stood when last placed. */
  private span = { middle: new Vector3(), reach: 40 };
  /** Each kind's colour, lit and not, worked out once a theme. */
  private inks = { lit: new Map<Kind, Color>(), unlit: new Map<Kind, Color>(), quiet: new Color(), strong: new Color(), quietUnlit: new Color() };
  touched = false;
  private readonly matrix = new Matrix4();
  private readonly point = new Vector3();
  private readonly told: () => void;
  /** Where each was seen, worked out when the pointer asks after the view or the graph moved. */
  private readonly spots = new Spots();
  private viewed = 0;
  private spotted: { viewed: number; pos: Float32Array | null } = { viewed: -1, pos: null };

  constructor(canvas: HTMLCanvasElement, look: Look, moved: () => void) {
    // What was drawn is kept until drawn over, so that a picture taken of the page, or a check reading it back, finds it.
    this.renderer = new WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true });
    this.renderer.setPixelRatio(window.devicePixelRatio || 1);
    this.scene.add(new AmbientLight(0xffffff, 1.6));
    const sun = new DirectionalLight(0xffffff, 1.4);
    sun.position.set(1, 1.4, 2);
    this.scene.add(sun);
    this.controls = new OrbitControls(this.camera, canvas);
    this.camera.position.set(0, 0, 600);
    this.told = () => {
      this.touched = true;
      this.viewed += 1;
      moved();
    };
    this.controls.addEventListener('change', this.told);
    this.look(look);
  }

  look(look: Look): void {
    const ground = new Color(look.ground);
    this.scene.background = ground;
    this.scene.fog = new Fog(ground, 1, 2);
    for (const kind of KINDS) {
      const ink = new Color().setStyle(look.ink[kind]);
      this.inks.lit.set(kind, ink);
      this.inks.unlit.set(kind, new Color().copy(ink).lerp(ground, 1 - UNLIT));
    }
    this.inks.quiet.setStyle(look.line.replace(/rgba\((\d+), (\d+), (\d+), [\d.]+\)/, 'rgb($1, $2, $3)'));
    this.inks.strong.setStyle(look.text);
    this.inks.quietUnlit.copy(this.inks.quiet).lerp(ground, 0.6);
    this.colouredFor = { drawn: null, key: '' };
  }

  resize(width: number, height: number): void {
    this.viewed += 1;
    this.width = Math.max(1, width);
    this.height = Math.max(1, height);
    this.renderer.setSize(this.width, this.height, false);
    this.camera.aspect = this.width / this.height;
    this.camera.updateProjectionMatrix();
  }

  /** The meshes for a graph, made again only where it is another graph. */
  private made(shown: Shown): void {
    if (this.madeFor === shown.drawn) return;
    const was = this.madeFor;
    this.madeFor = shown.drawn;
    if (was && this.nodes && was.nodes.length === shown.drawn.nodes.length && was.edges.length === shown.drawn.edges.length) return;
    this.placedFor = { pos: null, chosen: null };
    this.dropMeshes();
    const { drawn } = shown;
    const nodes = new InstancedMesh(new SphereGeometry(1, ...(drawn.nodes.length > MANY ? [8, 6] : [14, 10])), new MeshLambertMaterial(), Math.max(1, drawn.nodes.length));
    nodes.count = drawn.nodes.length;
    const edges = new BufferGeometry();
    edges.setAttribute('position', new BufferAttribute(new Float32Array(drawn.edges.length * 6), 3));
    edges.setAttribute('color', new BufferAttribute(new Float32Array(drawn.edges.length * 6), 3));
    this.nodes = nodes;
    this.edges = new LineSegments(edges, new LineBasicMaterial({ vertexColors: true, transparent: true, opacity: 0.75 }));
    this.scene.add(this.edges, this.nodes);
  }

  private dropMeshes(): void {
    for (const mesh of [this.nodes, this.edges]) {
      if (!mesh) continue;
      this.scene.remove(mesh);
      mesh.geometry.dispose();
      (mesh.material as { dispose(): void }).dispose();
    }
    this.nodes = null;
    this.edges = null;
  }

  draw(shown: Shown): void {
    this.made(shown);
    const pos = shown.dims === 3 ? shown.pos : null;
    if (pos && pos.length >= shown.drawn.nodes.length * 3) {
      if (this.placedFor.pos !== pos || this.placedFor.chosen !== shown.chosen || this.placedFor.pos === null) this.place(shown, pos);
      this.colour(shown);
      this.nodes!.visible = true;
      this.edges!.visible = true;
    } else {
      this.nodes!.visible = false;
      this.edges!.visible = false;
    }
    // Far things fade into the ground: from a little before the graph's near side to well past its far side, as it is seen now.
    const { reach } = this.span;
    const distance = this.camera.position.distanceTo(this.controls.target);
    if (this.scene.fog) {
      this.scene.fog.near = Math.max(0, distance - reach * 0.3);
      this.scene.fog.far = distance + reach * 2.4;
    }
    this.renderer.render(this.scene, this.camera);
  }

  /** Where each thing and each line is, handed over again only when they moved or another is chosen. */
  private place(shown: Shown, pos: Float32Array): void {
    const { drawn } = shown;
    const nodes = this.nodes!;
    for (let i = 0; i < drawn.nodes.length; i++) {
      const r = radiusOf(drawn.nodes[i]!) * SPHERE * (i === shown.chosen ? 1.35 : 1);
      this.matrix.makeScale(r, r, r).setPosition(pos[i * 3]!, -pos[i * 3 + 1]!, pos[i * 3 + 2]!);
      nodes.setMatrixAt(i, this.matrix);
    }
    nodes.instanceMatrix.needsUpdate = true;
    nodes.computeBoundingSphere();
    const geometry = this.edges!.geometry;
    const at = geometry.attributes.position!.array as Float32Array;
    const { ends } = drawn;
    for (let e = 0; e < ends.length; e++) {
      const i = ends[e]!;
      at[e * 3] = pos[i * 3]!;
      at[e * 3 + 1] = -pos[i * 3 + 1]!;
      at[e * 3 + 2] = pos[i * 3 + 2]!;
    }
    geometry.attributes.position!.needsUpdate = true;
    geometry.computeBoundingSphere();
    if (this.placedFor.pos !== pos) this.span = this.bounds(shown.drawn.nodes.length, pos);
    this.placedFor = { pos, chosen: shown.chosen };
  }

  /** Each thing's colour and each line's, handed over again only when what is lit changes, the graph is another, or the theme. */
  private colour(shown: Shown): void {
    const focus = shown.hovered ?? shown.chosen;
    const key = `${focus ?? ''}`;
    if (this.colouredFor.drawn === shown.drawn && this.colouredFor.key === key) return;
    const { drawn } = shown;
    const nodes = this.nodes!;
    const lit = litOf(shown);
    for (let i = 0; i < drawn.nodes.length; i++) {
      const kind = drawn.nodes[i]!.kind;
      nodes.setColorAt(i, (lit && !lit.has(i) ? this.inks.unlit : this.inks.lit).get(kind)!);
    }
    if (nodes.instanceColor) nodes.instanceColor.needsUpdate = true;
    const geometry = this.edges!.geometry;
    const inks = geometry.attributes.color!.array as Float32Array;
    const { ends } = drawn;
    for (let e = 0; e < ends.length; e += 2) {
      const touching = focus !== null && (ends[e] === focus || ends[e + 1] === focus);
      const colour = touching ? this.inks.strong : lit ? this.inks.quietUnlit : this.inks.quiet;
      inks.set([colour.r, colour.g, colour.b, colour.r, colour.g, colour.b], e * 3);
    }
    geometry.attributes.color!.needsUpdate = true;
    this.colouredFor = { drawn, key };
  }

  seen(shown: Shown, i: number): { x: number; y: number; r: number } | null {
    const at = standing(shown, i, 3);
    if (!at) return null;
    this.point.set(at[0]!, -at[1]!, at[2]!);
    const far = this.point.distanceTo(this.camera.position);
    this.point.project(this.camera);
    if (this.point.z > 1) return null;
    const focal = this.height / 2 / Math.tan((this.camera.fov * Math.PI) / 360);
    return { x: ((this.point.x + 1) / 2) * this.width, y: ((1 - this.point.y) / 2) * this.height, r: (radiusOf(shown.drawn.nodes[i]!) * SPHERE * focal) / Math.max(1, far) };
  }

  hit(shown: Shown, x: number, y: number): number | null {
    const pos = shown.dims === 3 ? shown.pos : null;
    const n = shown.drawn.nodes.length;
    if (!pos || pos.length < n * 3) return null;
    if (this.spotted.viewed !== this.viewed || this.spotted.pos !== pos || this.spots.n !== n) {
      this.camera.updateMatrixWorld();
      this.spots.size(n);
      for (let i = 0; i < n; i++) {
        const seen = this.seen(shown, i);
        if (!seen) continue;
        this.spots.x[i] = seen.x;
        this.spots.y[i] = seen.y;
        this.spots.r[i] = seen.r;
      }
      this.spots.index(this.width, this.height);
      this.spotted = { viewed: this.viewed, pos };
    }
    return this.spots.at(x, y);
  }

  /** The middle of the graph, and how far its furthest thing is from it. */
  private bounds(n: number, pos: Float32Array): { middle: Vector3; reach: number } {
    const middle = new Vector3();
    for (let i = 0; i < n; i++) {
      middle.x += pos[i * 3]! / n;
      middle.y -= pos[i * 3 + 1]! / n;
      middle.z += pos[i * 3 + 2]! / n;
    }
    let reach = 40;
    for (let i = 0; i < n; i++) reach = Math.max(reach, Math.hypot(pos[i * 3]! - middle.x, -pos[i * 3 + 1]! - middle.y, pos[i * 3 + 2]! - middle.z));
    return { middle, reach };
  }

  fit(shown: Shown): void {
    const pos = shown.dims === 3 ? shown.pos : null;
    if (!pos) return;
    if (this.placedFor.pos !== pos) this.span = this.bounds(shown.drawn.nodes.length, pos);
    const { middle, reach } = this.span;
    const half = Math.min(this.camera.fov, (2 * Math.atan(Math.tan((this.camera.fov * Math.PI) / 360) * this.camera.aspect) * 180) / Math.PI) / 2;
    const distance = (reach * 1.15) / Math.sin((half * Math.PI) / 180);
    const towards = this.camera.position.clone().sub(this.controls.target).normalize();
    if (towards.lengthSq() === 0) towards.set(0, 0, 1);
    this.controls.target.copy(middle);
    this.camera.position.copy(middle).addScaledVector(towards, distance);
    this.camera.near = Math.max(0.5, distance / 200);
    this.camera.far = distance * 6;
    this.camera.updateProjectionMatrix();
    this.controls.removeEventListener('change', this.told);
    this.controls.update();
    this.controls.addEventListener('change', this.told);
    this.viewed += 1;
  }

  centre(shown: Shown, i: number): void {
    const at = standing(shown, i, 3);
    if (!at) return;
    const to = new Vector3(at[0]!, -at[1]!, at[2]!);
    const by = to.clone().sub(this.controls.target);
    this.controls.target.copy(to);
    this.camera.position.add(by);
    this.controls.update();
  }

  zoom(by: number): void {
    const towards = this.camera.position.clone().sub(this.controls.target);
    this.camera.position.copy(this.controls.target).addScaledVector(towards, 1 / by);
    this.controls.update();
  }

  dispose(): void {
    this.controls.removeEventListener('change', this.told);
    this.controls.dispose();
    this.dropMeshes();
    this.renderer.dispose();
    this.renderer.forceContextLoss();
  }
}
