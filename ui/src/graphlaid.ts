// The page's side of the worker that lays a graph out (`graphwork.ts`):
// it starts the worker, asks it where what is drawn stands, and hands on
// only what the last asking came to.
//
// The worker is the build's script of `graphwork.ts` (`worker:` in
// `build.mjs`), made a worker from what was built into this part: nothing
// is fetched for it, and it is the same build as the page.

import code from 'worker:./graphwork.ts';
import type { Asked, Stood, Told } from './graphwork.ts';

export { merged } from './graphwork.ts';
export type { Asked, Stood, Told };

let url: string | null = null;

/** A worker laying out what the page draws, and what it said last of the last asking. */
export class Laid {
  private readonly worker: Worker;
  private asked = 0;

  constructor(heard: (told: Told) => void) {
    url ??= URL.createObjectURL(new Blob([code], { type: 'text/javascript' }));
    this.worker = new Worker(url, { name: 'graph layout' });
    this.worker.onmessage = (event: MessageEvent<Told>) => {
      if (event.data.asked === this.asked) heard(event.data);
    };
  }

  /** Asks where the things stand; what an earlier asking comes to is not handed on. */
  lay(asking: Omit<Asked, 'asked'>): void {
    this.asked += 1;
    this.worker.postMessage({ ...asking, asked: this.asked } satisfies Asked);
  }

  dispose(): void {
    this.worker.terminate();
  }
}
