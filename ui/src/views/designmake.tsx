// A project with no design library yet, as the Design panel's This page says it
// (card 1221, the page builder's P6; spec 1246: "In a project with no design
// library yet, This page says so and offers Make one (the library that ships).
// Until then, blocks are the ones that ship."): in place of an empty choice of
// templates, widths and colours, a sentence and **Make one**, which applies
// `std/design-library` (`design.init`, as the Design page's own button does),
// for whoever may write the page and run blueprints; whoever may not is told so
// in one sentence (`designmade.ts`).
// Once made, the library's tokens are offered at once: its files come in as
// the project's tree says they changed.

import { useState } from 'preact/hooks';
import { api, ApiError } from '../api.ts';
import { TOKENS } from '../designlib.ts';
import { makeOffered } from '../designmade.ts';
import { me, refreshTree, trees } from '../store.ts';

/** Whether `project` has a design library (its tokens' file); nothing while its files are read, or where there is no project. */
export function libraryHeld(project: string | null): boolean | null {
  const entries = project ? trees.value[project] : undefined;
  return entries ? entries.some((entry) => entry.path === TOKENS) : null;
}

/** What This page says where its project has no design library: the sentence, and Make one where it may be made. */
export function MakeLibrary({ project, mayChange }: { project: string; mayChange: boolean }) {
  const [busy, setBusy] = useState(false);
  const [wrong, setWrong] = useState<string | null>(null);
  const offered = makeOffered(me.value?.principal.scopes ?? [], mayChange);
  const make = async () => {
    setBusy(true);
    setWrong(null);
    try {
      const applied = await api.apply({ blueprint: 'std/design-library', project, wait: true });
      if (applied.finished?.status !== 'ok') setWrong(applied.finished?.error ?? 'The design library was not made.');
      else await refreshTree(project).catch(() => undefined);
    } catch (error) {
      setWrong(error instanceof ApiError ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div class="design-make" role="group" aria-label="No design library">
      <p class="design-make-said">This project has no design library yet: its templates, widths, colours, schemes, typefaces and text sizes come from one. Until then, its blocks are the ones that ship.</p>
      {offered.may ? (
        <button type="button" class="primary design-make-button" disabled={busy} onClick={() => void make()}>
          {busy ? 'Making it…' : 'Make one'}
        </button>
      ) : (
        <p class="faint design-make-not">{offered.said}</p>
      )}
      {wrong && (
        <p class="design-make-wrong" role="alert">
          {wrong}
        </p>
      )}
    </div>
  );
}
