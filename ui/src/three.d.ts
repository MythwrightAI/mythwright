// What the client uses of three.js (`model/`), as the type checker reads
// it. three ships no types of its own, and these are what is used of it
// and no more: a part of it that is used anew is said here first.

declare module 'three' {
  export class Vector3 {
    constructor(x?: number, y?: number, z?: number);
    x: number;
    y: number;
    z: number;
    set(x: number, y: number, z: number): this;
    copy(other: Vector3): this;
    clone(): Vector3;
    sub(other: Vector3): this;
    addScaledVector(other: Vector3, scale: number): this;
    normalize(): this;
    lengthSq(): number;
    distanceTo(other: Vector3): number;
    add(other: Vector3): this;
    project(camera: Camera): this;
  }
  export class Matrix4 {
    makeScale(x: number, y: number, z: number): this;
    setPosition(x: number, y: number, z: number): this;
  }
  export class Euler {
    x: number;
    y: number;
    z: number;
  }
  export class Color {
    constructor(value?: string | number);
    r: number;
    g: number;
    b: number;
    setStyle(style: string): this;
    copy(other: Color): this;
    lerp(other: Color, alpha: number): this;
  }
  export class Fog {
    constructor(colour: Color | string | number, near?: number, far?: number);
    near: number;
    far: number;
  }
  export class Sphere {
    center: Vector3;
    radius: number;
  }
  export class Box3 {
    min: Vector3;
    max: Vector3;
    setFromObject(object: Object3D, precise?: boolean): this;
    isEmpty(): boolean;
    getSize(target: Vector3): Vector3;
    getBoundingSphere(target: Sphere): Sphere;
  }
  export class BufferAttribute {
    constructor(array: ArrayLike<number>, itemSize: number);
    count: number;
    array: ArrayLike<number>;
    needsUpdate: boolean;
  }
  export class BufferGeometry {
    index: BufferAttribute | null;
    attributes: Record<string, BufferAttribute | undefined>;
    drawRange: { start: number; count: number };
    setAttribute(name: string, attribute: BufferAttribute): this;
    setIndex(index: number[] | BufferAttribute | null): this;
    setDrawRange(start: number, count: number): void;
    computeBoundingSphere(): void;
    dispose(): void;
  }
  export class SphereGeometry extends BufferGeometry {
    constructor(radius?: number, widthSegments?: number, heightSegments?: number);
  }
  export class BoxGeometry extends BufferGeometry {
    constructor(width?: number, height?: number, depth?: number);
  }
  export class Texture {
    isTexture: true;
    dispose(): void;
  }
  export class Material {
    dispose(): void;
  }
  export class MeshStandardMaterial extends Material {
    constructor(parameters?: { color?: number; vertexColors?: boolean; roughness?: number; metalness?: number; flatShading?: boolean; side?: number });
  }
  export class MeshBasicMaterial extends Material {}
  export class MeshLambertMaterial extends Material {
    constructor(parameters?: { color?: number });
  }
  export class LineBasicMaterial extends Material {
    constructor(parameters?: { vertexColors?: boolean; transparent?: boolean; opacity?: number });
  }
  export class Object3D {
    position: Vector3;
    rotation: Euler;
    scale: Vector3;
    visible: boolean;
    parent: Object3D | null;
    children: Object3D[];
    isMesh?: boolean;
    isInstancedMesh?: boolean;
    isLine?: boolean;
    isPoints?: boolean;
    count?: number;
    geometry?: BufferGeometry;
    material?: Material | Material[];
    add(...objects: Object3D[]): this;
    remove(...objects: Object3D[]): this;
    traverse(callback: (object: Object3D) => void): void;
    updateMatrixWorld(force?: boolean): void;
  }
  export class Group extends Object3D {}
  export class Mesh extends Object3D {
    constructor(geometry?: BufferGeometry, material?: Material | Material[]);
    geometry: BufferGeometry;
  }
  export class InstancedMesh extends Mesh {
    constructor(geometry: BufferGeometry, material: Material | Material[], count: number);
    count: number;
    instanceMatrix: BufferAttribute;
    instanceColor: BufferAttribute | null;
    setMatrixAt(index: number, matrix: Matrix4): void;
    setColorAt(index: number, colour: Color): void;
    computeBoundingSphere(): void;
  }
  export class LineSegments extends Object3D {
    constructor(geometry?: BufferGeometry, material?: Material);
    geometry: BufferGeometry;
    material: Material;
  }
  export class Scene extends Object3D {
    background: Color | Texture | null;
    fog: Fog | null;
    environment: Texture | null;
    environmentIntensity: number;
  }
  export class Camera extends Object3D {}
  export class PerspectiveCamera extends Camera {
    constructor(fov?: number, aspect?: number, near?: number, far?: number);
    fov: number;
    aspect: number;
    near: number;
    far: number;
    updateProjectionMatrix(): void;
  }
  export class Light extends Object3D {}
  export class AmbientLight extends Light {
    constructor(colour?: number, intensity?: number);
  }
  export class HemisphereLight extends Light {
    constructor(sky?: number, ground?: number, intensity?: number);
  }
  export class DirectionalLight extends Light {
    constructor(colour?: number, intensity?: number);
    target: Object3D;
  }
  export class GridHelper extends Object3D {
    constructor(size?: number, divisions?: number, centre?: Color, lines?: Color);
    dispose(): void;
  }
  export class WebGLRenderer {
    constructor(parameters?: { canvas?: HTMLCanvasElement; antialias?: boolean; preserveDrawingBuffer?: boolean });
    toneMapping: number;
    setPixelRatio(ratio: number): void;
    setSize(width: number, height: number, updateStyle?: boolean): void;
    render(scene: Scene, camera: Camera): void;
    dispose(): void;
    forceContextLoss(): void;
  }
  export class PMREMGenerator {
    constructor(renderer: WebGLRenderer);
    fromScene(scene: Scene, sigma?: number): { texture: Texture };
    dispose(): void;
  }
  export class LoadingManager {
    setURLModifier(modify: (url: string) => string): this;
  }
  export const NeutralToneMapping: number;
  export const DoubleSide: number;
}

declare module 'three/examples/jsm/controls/OrbitControls.js' {
  import type { Camera, Vector3 } from 'three';
  export class OrbitControls {
    constructor(camera: Camera, element: HTMLElement);
    target: Vector3;
    minDistance: number;
    maxDistance: number;
    update(): boolean;
    addEventListener(type: 'change', listener: () => void): void;
    removeEventListener(type: 'change', listener: () => void): void;
    dispose(): void;
  }
}

declare module 'three/examples/jsm/environments/RoomEnvironment.js' {
  import type { Scene } from 'three';
  export class RoomEnvironment extends Scene {
    dispose?(): void;
  }
}

declare module 'three/examples/jsm/loaders/DRACOLoader.js' {
  export class DRACOLoader {
    setDecoderPath(path: string): this;
    dispose(): this;
  }
}

declare module 'three/examples/jsm/loaders/KTX2Loader.js' {
  import type { WebGLRenderer } from 'three';
  export class KTX2Loader {
    setTranscoderPath(path: string): this;
    detectSupport(renderer: WebGLRenderer): this;
    dispose(): this;
  }
}

declare module 'three/examples/jsm/libs/meshopt_decoder.module.js' {
  export const MeshoptDecoder: unknown;
}

declare module 'three/examples/jsm/loaders/GLTFLoader.js' {
  import type { LoadingManager, Object3D } from 'three';
  import type { DRACOLoader } from 'three/examples/jsm/loaders/DRACOLoader.js';
  import type { KTX2Loader } from 'three/examples/jsm/loaders/KTX2Loader.js';
  export class GLTFLoader {
    constructor(manager?: LoadingManager);
    setDRACOLoader(loader: DRACOLoader): this;
    setKTX2Loader(loader: KTX2Loader): this;
    setMeshoptDecoder(decoder: unknown): this;
    parse(data: ArrayBuffer | string, path: string, onLoad: (gltf: { scene?: Object3D; scenes?: Object3D[] }) => void, onError: (err: unknown) => void): void;
  }
}

declare module 'three/examples/jsm/loaders/OBJLoader.js' {
  import type { Group } from 'three';
  export class OBJLoader {
    parse(text: string): Group;
  }
}

declare module 'three/examples/jsm/loaders/STLLoader.js' {
  import type { BufferGeometry } from 'three';
  export class STLLoader {
    parse(data: ArrayBuffer | string): BufferGeometry;
  }
}
