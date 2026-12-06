// The decoders of compressed glTF the client hands to the drawing part (`drawing.ts`): Draco's and Basis's, served
// beside the client (`/lib/draco/`, `/lib/basis/`, put there by `build.mjs`), each run in a worker made from what
// was read. Loaded with the drawing part, the first time a model is opened, and never by a site's viewer, whose
// frame makes no worker (card 910, C8).

import type { WebGLRenderer } from 'three';
import { DRACOLoader } from 'three/examples/jsm/loaders/DRACOLoader.js';
import type { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { KTX2Loader } from 'three/examples/jsm/loaders/KTX2Loader.js';

/** Where the decoders three ships are served, beside the client. */
const DRACO = '/lib/draco/';
const BASIS = '/lib/basis/';

/** Gives `loader` the client's Draco and KTX2 decoders: what lets go of their workers once the model is read. */
export function decoders(loader: GLTFLoader, renderer: WebGLRenderer): () => void {
  const draco = new DRACOLoader().setDecoderPath(DRACO);
  const ktx2 = new KTX2Loader().setTranscoderPath(BASIS).detectSupport(renderer);
  loader.setDRACOLoader(draco).setKTX2Loader(ktx2);
  return () => {
    draco.dispose();
    ktx2.dispose();
  };
}
