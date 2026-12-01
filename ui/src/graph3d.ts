// A workspace's graph in three dimensions: three.js, in a part of the
// client of its own that is loaded only when 3D is first asked for
// (`views/graph.tsx` imports it with `import()`), so nothing else grows by
// it. The things are spheres of one mesh drawn many times (instanced),
// coloured by kind as the flat graph is, the links lines of one geometry;
// turned about by a drag, zoomed by the wheel and moved by a drag with the
// right button (three's orbit controls). Far things fade into the page's
// ground. It draws when asked, as the flat one does, and when the orbit
// moves; nothing runs while it is only looked at.

import { AmbientLight, BufferAttribute, BufferGeometry, Color, DirectionalLight, Fog, InstancedMesh, LineBasicMaterial, LineSegments, Matrix4, MeshLambertMaterial, PerspectiveCamera, Scene, SphereGeometry, Vector3, WebGLRenderer } from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { radiusOf } from './graph.ts';
import { litOf } from './graphdraw.ts';
import type { Look, Shown, Surface } from './graphdraw.ts';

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
/** How much of its colour a thing that is not lit keeps, the rest the ground's. */
const UNLIT = 0.2;

export class Deep implements Surface {
  readonly dims = 3 as const;
  private readonly renderer: WebGLRenderer;
  private readonly scene = new Scene();
  private readonly camera = new PerspectiveCamera(50, 1, 1, 100000);
  private readonly controls: OrbitControls;
  private colours: Look;
  private width = 1;
  private height = 1;
  private nodes: InstancedMesh | null = null;
  private edges: LineSegments | null = null;
  /** What the meshes were made for: drawn again as they are where it is the same graph. */
  private madeFor: Shown['drawn'] | null = null;
  touched = false;
  private readonly matrix = new Matrix4();
  private readonly point = new Vector3();
  private readonly told: () => void;

  constructor(canvas: HTMLCanvasElement, look: Look, moved: () => void) {
    // What was drawn is kept until drawn over, so that a picture taken of the page, or a check reading it back, finds it.
    this.renderer = new WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true });
    this.renderer.setPixelRatio(window.devicePixelRatio || 1);
    this.colours = look;
    this.scene.add(new AmbientLight(0xffffff, 1.6));
    const sun = new DirectionalLight(0xffffff, 1.4);
    sun.position.set(1, 1.4, 2);
    this.scene.add(sun);
    this.controls = new OrbitControls(this.camera, canvas);
    this.camera.position.set(0, 0, 600);
    this.told = () => {
      this.touched = true;
      moved();
    };
    this.controls.addEventListener('change', this.told);
    this.look(look);
  }

  look(look: Look): void {
    this.colours = look;
    const ground = new Color(look.ground);
    this.scene.background = ground;
    this.scene.fog = new Fog(ground, 1, 2);
    this.madeFor = null;
  }

  resize(width: number, height: number): void {
    this.width = Math.max(1, width);
    this.height = Math.max(1, height);
    this.renderer.setSize(this.width, this.height, false);
    this.camera.aspect = this.width / this.height;
    this.camera.updateProjectionMatrix();
  }

  /** The meshes for a graph, made again only where it is another graph. */
  private made(shown: Shown): void {
    if (this.madeFor === shown.drawn) return;
    this.dropMeshes();
    const { drawn } = shown;
    const nodes = new InstancedMesh(new SphereGeometry(1, 14, 10), new MeshLambertMaterial(), Math.max(1, drawn.nodes.length));
    nodes.count = drawn.nodes.length;
    const edges = new BufferGeometry();
    edges.setAttribute('position', new BufferAttribute(new Float32Array(drawn.edges.length * 6), 3));
    edges.setAttribute('color', new BufferAttribute(new Float32Array(drawn.edges.length * 6), 3));
    this.nodes = nodes;
    this.edges = new LineSegments(edges, new LineBasicMaterial({ vertexColors: true, transparent: true, opacity: 0.75 }));
    this.scene.add(this.edges, this.nodes);
    this.madeFor = drawn;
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
    const { drawn, layout } = shown;
    const nodes = this.nodes!;
    const lit = litOf(shown);
    const ground = new Color(this.colours.ground);
    const colour = new Color();
    for (let i = 0; i < drawn.nodes.length; i++) {
      const [x = 0, y = 0, z = 0] = layout.at(i);
      const r = radiusOf(drawn.nodes[i]!) * SPHERE * (i === shown.chosen ? 1.35 : 1);
      this.matrix.makeScale(r, r, r).setPosition(x, -y, z);
      nodes.setMatrixAt(i, this.matrix);
      colour.setStyle(this.colours.ink[drawn.nodes[i]!.kind]);
      if (lit && !lit.has(i)) colour.lerp(ground, 1 - UNLIT);
      nodes.setColorAt(i, colour);
    }
    nodes.instanceMatrix.needsUpdate = true;
    if (nodes.instanceColor) nodes.instanceColor.needsUpdate = true;
    const geometry = this.edges!.geometry;
    const at = geometry.attributes.position!.array as Float32Array;
    const inks = geometry.attributes.color!.array as Float32Array;
    const quiet = new Color(this.colours.line);
    const strong = new Color(this.colours.text);
    const focus = shown.hovered ?? shown.chosen;
    drawn.edges.forEach((edge, e) => {
      const ends = [drawn.index.get(edge.from)!, drawn.index.get(edge.to)!];
      const touching = focus !== null && ends.includes(focus);
      colour.copy(touching ? strong : quiet);
      if (lit && !touching) colour.lerp(ground, 0.6);
      ends.forEach((i, end) => {
        const [x = 0, y = 0, z = 0] = layout.at(i);
        at.set([x, -y, z], e * 6 + end * 3);
        inks.set([colour.r, colour.g, colour.b], e * 6 + end * 3);
      });
    });
    geometry.attributes.position!.needsUpdate = true;
    geometry.attributes.color!.needsUpdate = true;
    geometry.computeBoundingSphere();
    // Far things fade into the ground: from a little before the graph's near side to well past its far side, as it is seen now.
    const { reach } = this.bounds(shown);
    const distance = this.camera.position.distanceTo(this.controls.target);
    if (this.scene.fog) {
      this.scene.fog.near = Math.max(0, distance - reach * 0.3);
      this.scene.fog.far = distance + reach * 2.4;
    }
    this.renderer.render(this.scene, this.camera);
  }

  seen(shown: Shown, i: number): { x: number; y: number; r: number } | null {
    const [x = 0, y = 0, z = 0] = shown.layout.at(i);
    this.point.set(x, -y, z);
    const far = this.point.distanceTo(this.camera.position);
    this.point.project(this.camera);
    if (this.point.z > 1) return null;
    const focal = this.height / 2 / Math.tan((this.camera.fov * Math.PI) / 360);
    return { x: ((this.point.x + 1) / 2) * this.width, y: ((1 - this.point.y) / 2) * this.height, r: (radiusOf(shown.drawn.nodes[i]!) * SPHERE * focal) / Math.max(1, far) };
  }

  /** The middle of the graph, and how far its furthest thing is from it. */
  private bounds(shown: Shown): { middle: Vector3; reach: number } {
    const n = shown.drawn.nodes.length;
    const middle = new Vector3();
    for (let i = 0; i < n; i++) {
      const [x = 0, y = 0, z = 0] = shown.layout.at(i);
      middle.x += x / n;
      middle.y -= y / n;
      middle.z += z / n;
    }
    let reach = 40;
    for (let i = 0; i < n; i++) {
      const [x = 0, y = 0, z = 0] = shown.layout.at(i);
      reach = Math.max(reach, Math.hypot(x - middle.x, -y - middle.y, z - middle.z));
    }
    return { middle, reach };
  }

  fit(shown: Shown): void {
    const { middle, reach } = this.bounds(shown);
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
  }

  centre(shown: Shown, i: number): void {
    const [x = 0, y = 0, z = 0] = shown.layout.at(i);
    const to = new Vector3(x, -y, z);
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
