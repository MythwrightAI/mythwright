// A text file of a project as a page has it: read as it is opened and
// again as it is said to have changed, what is typed in it, and what saves
// it. A file read and changed by hand (`file.tsx`) and a document written
// in place (`docpage.tsx`) both have it this way; only when a save is
// asked for differs.

import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { attempt, draftOf, fileVersions, keepDraft, toast } from '../store.ts';
import { useKept } from './returned.tsx';

/**
 * What a text file of a project is, and is being written as. `marks` is
 * whether what is typed and not saved is said to the rest of the page (the
 * tab's mark, what is asked before it is left), given what is not saved:
 * a file changed by hand says so as long as it holds anything unsaved, a
 * document that saves itself only where a save of it failed.
 */
export function useFileText(project: string, path: string, marks: (unsaved: boolean) => boolean) {
  // What was read, and what is written, are shown at once when its tab shows again, and read again behind.
  const [saved, setSaved] = useKept<string | null>('file.saved', null);
  const [text, setText] = useKept('file.text', '');
  const [missing, setMissing] = useState('');
  // How many times the file has been read with something new in it. The
  // block editor is given the text once; a new reading is a new editor.
  const [loaded, setLoaded] = useKept('file.loaded', 0);
  const version = fileVersions.value[`${project}:${path}`] ?? 0;
  const tab = `file:${project}:${path}`;
  const latest = useRef({ text, saved });
  latest.current = { ...latest.current, saved };
  // What is on its way to the daemon: read back before its answer comes, it is this page's own save.
  const sending = useRef<string | null>(null);
  // Where it stands, as its last save said, where it is a file under the name of what ships.
  const told = useRef<string | null>(null);
  // One save at a time, each of what is written as it begins.
  const chain = useRef<Promise<boolean>>(Promise.resolve(true));

  // Read the file when it is opened, and again when it is said to have
  // changed. What is then done depends on what is on disk and what is here.
  useEffect(() => {
    let stale = false;
    api
      .readFile(project, path)
      .then((content) => {
        if (stale) return;
        const { text: mine, saved: was } = latest.current;
        // It reads the same as before, or as it is being saved from here: nothing changed for whoever is in the
        // middle of it, so nothing is redrawn.
        if (content === was || content === sending.current) return;
        if (was !== null && mine !== was) {
          // There are edits here. If the disk now says exactly what is
          // here, that was this view's own save arriving as news.
          if (content === mine) setSaved(content);
          else toast(`${path} changed on disk while you were editing it. Saving will overwrite that.`, true);
          return;
        }
        // Opened again after being put away with edits in it: they come back.
        const draft = was === null ? draftOf(tab) : undefined;
        const kept = draft && draft.text !== content ? draft : null;
        if (kept && kept.base !== content) {
          toast(`${path} changed on disk since you edited it. Saving will overwrite that.`, true);
        }
        latest.current = { text: kept ? kept.text : content, saved: content };
        setSaved(content);
        setText(kept ? kept.text : content);
        setMissing('');
        setLoaded((count) => count + 1);
      })
      .catch((err) => !stale && setMissing(err instanceof Error ? err.message : String(err)));
    return () => {
      stale = true;
    };
  }, [project, path, version]);

  const dirty = saved !== null && text !== saved;
  const marked = marks(dirty);
  // Edits are kept outside this view where they are said to be unsaved: it is only on the page while its tab is
  // showing, and they must outlive it. The whole page then knows of them too, so nothing reloads it over them.
  useEffect(() => {
    if (saved !== null) keepDraft(tab, marked && text !== saved ? { text, base: saved } : null);
  }, [tab, text, saved, marked]);
  // What the editor says is kept at once, and not only when the page is
  // next drawn: whoever asks a moment later (a save, a laying out) has
  // every key that was pressed before it asked.
  const typed = (next: string) => {
    latest.current = { ...latest.current, text: next };
    setText(next);
  };
  const once = async (): Promise<boolean> => {
    const content = latest.current.text;
    // Nothing to write: asked for by something that saves first, as applying does; or the file is not read yet, and
    // what is here is nothing of it (saved then, it was written empty).
    if (latest.current.saved === null || content === latest.current.saved) return true;
    sending.current = content;
    const done = await attempt(() => api.writeFile(project, path, content));
    sending.current = null;
    if (done === undefined) return false;
    latest.current = { ...latest.current, saved: content };
    setSaved(content);
    // A file under the name of what ships says where it stands now that it is saved: in use, or why not; said again
    // only where that changed, as a document saves itself often.
    const stands = (done as { stands?: { said: string; in_use: boolean } } | null)?.stands;
    if (stands && stands.said !== told.current) toast(stands.said, !stands.in_use);
    told.current = stands?.said ?? null;
    return true;
  };
  /** Saves what is written now, after any save on its way: whether all of it is kept. */
  const save = (): Promise<boolean> => (chain.current = chain.current.then(once, once));
  /** Whether what is written now is what was last saved: a file not read yet has nothing written here to save. */
  const kept = () => latest.current.saved === null || latest.current.text === latest.current.saved;
  return { saved, text, missing, loaded, tab, dirty, typed, save, kept };
}
