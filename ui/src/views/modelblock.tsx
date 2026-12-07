// A 3D model on a page in the factory (card 910, C8): card 559's viewer drawn in the page, from the page's project's
// file as the reader may read it (`ModelStage`), as tall as the block says. A model a site cannot decode (Draco, or
// KTX2 needed) is drawn here, and the block says under it that a site will not draw it, so nobody finds out at
// publishing. On a site the same block is a frame of the program's own viewer (`topicsite.ts`).

import { useEffect, useState } from 'preact/hooks';
import { projectFileUrl } from '../api.ts';
import { gltfJsonOf, modelKind, undecodedOf } from '../model/known.ts';
import { modelOf, NO_PROJECT } from '../modelblock.ts';
import { topics } from '../topicsread.ts';
import type { ComponentChildren } from 'preact';
import { ModelStage } from './modelview.tsx';

/** What a site cannot decode of the glTF at `path` of `project`, read once: nothing for one it draws, or not read. */
function useUndecoded(project: string | null, path: string | null): 'Draco' | 'KTX2' | null {
  const [said, setSaid] = useState<'Draco' | 'KTX2' | null>(null);
  useEffect(() => {
    setSaid(null);
    const kind = path ? modelKind(path) : null;
    if (!project || !path || (kind !== 'glb' && kind !== 'gltf')) return;
    let gone = false;
    fetch(projectFileUrl(project, path), { credentials: 'same-origin' })
      .then(async (answer) => (answer.ok ? undecodedOf(gltfJsonOf(await answer.arrayBuffer(), kind, path)) : null))
      .then(
        (found) => gone || setSaid(found),
        () => {},
      );
    return () => {
      gone = true;
    };
  }, [project, path]);
  return said;
}

export function ModelBlock({ text, code, record }: { text: string; code: ComponentChildren; record: string | null }) {
  const read = modelOf(text);
  const project = record ? (topics.value.find((line) => line.id === record)?.project ?? null) : null;
  const file = 'wrong' in read ? null : read.file;
  const undecoded = useUndecoded(project, file);
  if ('wrong' in read) {
    return (
      <div class="code-undrawn" data-lang="model">
        {code}
        <p class="faint code-undrawn-said">{read.wrong}</p>
      </div>
    );
  }
  if (!project) return <p class="model-block-said faint">{NO_PROJECT}</p>;
  return (
    <figure class="model-block" data-model={`${project}:${read.file}`} aria-label={read.alt || read.file}>
      <div class="model-block-room" style={{ height: `${read.height}px` }}>
        <ModelStage project={project} path={read.file} />
      </div>
      {undecoded && <figcaption class="model-block-said faint">Not drawn on a site: {undecoded === 'Draco' ? 'compressed with Draco' : 'its pictures are KTX2'}.</figcaption>}
    </figure>
  );
}
