// A design's history and its named versions (D8), as Figma's version
// history: every change saved through the factory, who made it (a person,
// or a designer's card accepted) and when; the design named a version as
// it is; any version opened on the canvas to look at (read-only), compared
// with now, frame by frame side by side with what changed outlined (D6's
// before and after) or each file's text line by line as a code review
// draws a change (`linediff.tsx`), and restored, which names what was there a version
// first so that nothing is lost. Kept by the daemon (`design::history`,
// `topics::designs`).

import { useEffect, useMemo, useState } from 'preact/hooks';
import { ApiError } from '../api.ts';
import { changedNodes, frameOfFile } from '../designagent.ts';
import type { Change, Version } from '../designread.ts';
import { designApi } from '../designread.ts';
import type { Library } from '../designrender.ts';
import { COMPONENTS, TOKENS } from '../designlib.ts';
import { checkedTokens } from '../designtokens.ts';
import type { Component } from '../designtree.ts';
import { readComponent } from '../designtree.ts';
import { toast } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { Side } from './designagent.tsx';
import { DiffViewPills, FileChange } from './linediff.tsx';
import type { DiffView } from './linediff.tsx';
import { useKept as useKeptView } from './returned.tsx';

const HEARD = ['design.versioned', 'design.restored', 'project.file.changed'];

/** When something was, as a person reads it. */
const when = (at: number) => new Date(at).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });

/** Who made a change: a person, or the designer's card a person accepted. */
export function madeBy(change: Change): string {
  if (change.card) return `${change.agent ? `${change.agent}'s ` : ''}${change.card}, accepted by ${change.who}`;
  return change.who;
}

/** The design's history and versions, read again as either changes. */
function useKept(project: string) {
  const [versions, setVersions] = useState<Version[] | null>(null);
  const [changes, setChanges] = useState<Change[] | null>(null);
  const read = () => {
    designApi.versions(project).then(setVersions, () => setVersions([]));
    designApi.history(project).then(setChanges, () => setChanges([]));
  };
  useEffect(read, [project]);
  useEvents(HEARD, (event) => event.data?.project === project && (event.topic !== 'project.file.changed' || String(event.data?.path ?? '').startsWith('design/')) && read(), [project]);
  return { versions, changes };
}

/** The canvas's Versions panel: name the design a version, the versions to open, and every change. */
export function VersionsPanel({ project, writes, onOpen, onClose }: { project: string; writes: boolean; onOpen: (name: string) => void; onClose: () => void }) {
  const { versions, changes } = useKept(project);
  const [name, setName] = useState('');
  const [busy, setBusy] = useState(false);
  const named = async () => {
    if (!name.trim()) return;
    setBusy(true);
    try {
      const said = await designApi.name(project, name);
      toast(`Named the design “${said.name}”.`);
      setName('');
    } catch (error) {
      toast(error instanceof ApiError ? error.message : String(error), true);
    } finally {
      setBusy(false);
    }
  };
  return (
    <aside class="canvas-panel canvas-versions" aria-label="Versions" onPointerDown={(event) => event.stopPropagation()}>
      <div class="canvas-panel-head">
        <h2 class="grow">Versions</h2>
        <button type="button" class="ghost" aria-label="Close the versions" onClick={onClose}>
          ×
        </button>
      </div>
      {writes && (
        <form
          class="row canvas-version-name"
          onSubmit={(event) => {
            event.preventDefault();
            void named();
          }}
        >
          <input class="grow" aria-label="Version name" placeholder="Before checkout redesign" value={name} onInput={(event) => setName(event.currentTarget.value)} />
          <button type="submit" disabled={busy || !name.trim()}>
            Name version
          </button>
        </form>
      )}
      {versions?.length === 0 && <p class="muted">No versions yet: name the design as it is now to keep it.</p>}
      <ol class="canvas-panel-list">
        {(versions ?? []).map((one) => (
          <li key={one.name}>
            <button type="button" class="canvas-panel-item" data-version={one.name} onClick={() => onOpen(one.name)}>
              <span class="truncate">{one.name}</span>
              <span class="faint">
                {when(one.at)} · {one.paths.length} files
              </span>
            </button>
          </li>
        ))}
      </ol>
      <h3 class="canvas-panel-sub">History</h3>
      {changes?.length === 0 && <p class="muted">Nothing saved through the factory yet.</p>}
      <ol class="canvas-panel-list canvas-history">
        {(changes ?? []).slice(0, 100).map((one) => (
          <li key={one.nth} class="canvas-change" data-change={one.nth}>
            <span class="truncate">
              {one.path.replace(/^design\//, '')}
              {one.removed ? ' (taken away)' : ''}
            </span>
            <span class="faint">
              {madeBy(one)} · {when(one.at)}
            </span>
          </li>
        ))}
      </ol>
    </aside>
  );
}

/** A design's library as a set of its files has it: its tokens, and the components that read. */
export function libraryOf(files: Record<string, string>): Library {
  let raw: unknown = null;
  try {
    raw = files[TOKENS] === undefined ? null : JSON.parse(files[TOKENS]!);
  } catch {
    raw = null;
  }
  const read = raw === null ? null : checkedTokens(raw);
  const tokens = read && !('wrong' in read) ? read : null;
  const components = new Map<string, Component>();
  for (const [path, text] of Object.entries(files)) {
    if (!path.startsWith(COMPONENTS) || !path.endsWith('.json')) continue;
    const name = path.slice(COMPONENTS.length, -'.json'.length);
    const one = readComponent(name, text, tokens);
    if (!('wrong' in one)) components.set(name, one);
  }
  return { tokens, components };
}

/**
 * A version compared with the design now: each screen and component that is not the same, the version's beside now's,
 * the nodes changed outlined (D6's before and after); and what is only in one of them.
 */
export function CompareVersion({ name, files, now, library }: { name: string; files: Record<string, string>; now: Record<string, string>; library: Library }) {
  const before = useMemo(() => libraryOf(files), [files]);
  const paths = [...new Set([...Object.keys(files), ...Object.keys(now)])].filter((path) => frameOfFile(path) !== null).sort();
  const differ = paths.filter((path) => files[path] !== now[path]);
  // The pictures first: a design is compared by what it looks like; its files' lines a press away.
  const [view, setView] = useKeptView<DiffView>('design:view', 'sides');
  return (
    <section class="design-compare stack" aria-label={`“${name}” compared with now`}>
      {differ.length === 0 && <p class="muted">Every screen and component is as “{name}” has it.</p>}
      {differ.length > 0 && <DiffViewPills value={view} onChange={setView} />}
      {differ.map((path) => {
        const was = files[path] ?? null;
        const is = now[path] ?? null;
        const changed = is === null ? { after: [], gone: [] } : changedNodes(was, is);
        return (
          <div key={path} class="design-file" data-file={path}>
            <p class="design-file-head">
              {path}{' '}
              <span class="faint">{was === null ? 'new since' : is === null ? 'taken away since' : `${changed.after.length} changed${changed.gone.length ? `, ${changed.gone.length} taken away` : ''}`}</span>
            </p>
            <FileChange view={view} older={was} newer={is} label={`What changed in ${path} from “${name}” to now`}>
              <div class="design-sides">
                <Side path={path} text={was} library={before} nodes={changed.gone} label={name} side={320} />
                <Side path={path} text={is} library={library} nodes={was === null ? [] : changed.after} label="Now" side={320} />
              </div>
            </FileChange>
          </div>
        );
      })}
    </section>
  );
}
