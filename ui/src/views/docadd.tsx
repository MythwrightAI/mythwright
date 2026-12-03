// Add a document, in the Documents of a channel's Docs (card 835): a menu
// under the button, nothing else opened. A search box first, the caret in
// it; under it, before anything is typed, the six documents the person
// opened most recently that are there still (the files of their projects
// read once as the menu opens) and that the channel does not keep; as words
// are typed, the documents the search finds for them, and as the last line,
// always, New document "<words>", which makes a document of that title in a
// library (the channel's project's, or each of those offered where it has
// none), keeps it here and opens it. All of it is of the projects of the
// channel's workspace (`projects`), as pins are, or of the person's
// workspaces where the channel is of none. One line is lit, moved by the
// arrows and by the pointer alike, as the side panel's menus go; Enter or a
// press acts on it, the menu closing; Escape closes it. What it offers is
// `docadding.ts`.

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Channel, Entry } from '../api.ts';
import { foundOffers, placesFor, recentOffers } from '../docadding.ts';
import type { Offer } from '../docadding.ts';
import { lately } from '../latelykept.ts';
import { fileOf } from '../library.ts';
import { attempt, collections, openTab, projectName } from '../store.ts';
import { classes } from '../util.ts';
import { Popover } from './popover.tsx';

/** A line of the menu: a document to keep, or one to make. */
type Line = { kind: 'add'; offer: Offer } | { kind: 'make'; title: string; project: string; library: string; many: boolean };

export function AddDoc({ channel, projects, kept, onAdd }: { channel: Channel; projects: string[]; kept: string[]; onAdd: (doc: string) => void }) {
  const opener = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  return (
    <>
      <button ref={opener} type="button" class="ghost docs-add" aria-haspopup="menu" aria-expanded={open} onClick={() => setOpen(!open)}>
        Add a document
      </button>
      {open && (
        <Popover opener={opener} label="Add a document" class="doc-add" width={320} first=".doc-add-find" onClose={() => setOpen(false)}>
          <Finder channel={channel} projects={projects} kept={kept} onAdd={onAdd} onDone={() => setOpen(false)} />
        </Popover>
      )}
    </>
  );
}

function Finder({ channel, projects, kept, onAdd, onDone }: { channel: Channel; projects: string[]; kept: string[]; onAdd: (doc: string) => void; onDone: () => void }) {
  const [typed, setTyped] = useState('');
  const [found, setFound] = useState<Offer[] | null>(null);
  const [lit, setLit] = useState(0);
  const list = useRef<HTMLDivElement>(null);
  const libraries = collections.value;
  const words = typed.trim();
  // The files of the projects lately opened, read once as the menu opens: what is gone is not offered.
  const [trees, setTrees] = useState<Record<string, Entry[] | undefined>>({});
  const lateProjects = [...new Set(lately.peek().recent.flatMap((tab) => (tab.kind === 'file' && projects.includes(tab.project) ? [tab.project] : [])))];
  useEffect(() => {
    for (const project of lateProjects) {
      api.tree(project).then(
        (entries) => setTrees((now) => ({ ...now, [project]: entries })),
        () => setTrees((now) => ({ ...now, [project]: [] })),
      );
    }
  }, []);
  const reading = lateProjects.some((project) => !(project in trees));
  // The search, asked as words are typed and a moment after the last: of two answers, the one asked last is drawn.
  const asked = useRef(0);
  useEffect(() => {
    if (!words) return setFound(null);
    const nth = ++asked.current;
    const soon = window.setTimeout(() => {
      api.search(words).then(
        (answer) => nth === asked.current && setFound(foundOffers(answer.hits, collections.peek(), kept, projects)),
        () => nth === asked.current && setFound([]),
      );
    }, 120);
    return () => window.clearTimeout(soon);
  }, [words]);
  const places = placesFor(channel.project ?? null, projects, libraries);
  const lines: Line[] = words
    ? [...(found ?? []).map((offer): Line => ({ kind: 'add', offer })), ...places.map((place): Line => ({ kind: 'make', title: words, ...place, many: places.length > 1 }))]
    : reading
      ? []
      : recentOffers(lately.value.recent, libraries, kept, projects, trees).map((offer): Line => ({ kind: 'add', offer }));
  const at = Math.min(lit, Math.max(0, lines.length - 1));
  // The line lit is always shown whole.
  useLayoutEffect(() => {
    list.current?.querySelector<HTMLElement>('[data-lit]')?.scrollIntoView({ block: 'nearest' });
  }, [at, lines.length]);
  const act = async (line: Line | undefined) => {
    if (!line) return;
    onDone();
    if (line.kind === 'add') return onAdd(line.offer.doc);
    const library = (collections.peek()[line.project] ?? []).find((one) => one.name === line.library);
    const made = await attempt(() => api.addRecord(line.project, line.library, { title: line.title }));
    if (!made || !library) return;
    onAdd(made.id);
    openTab({ kind: 'file', project: line.project, path: fileOf(library, made) });
  };
  return (
    <div class="doc-add-menu">
      <input
        class="doc-add-find"
        aria-label="Find a document to add"
        placeholder="Find a document"
        value={typed}
        onInput={(event) => {
          setTyped(event.currentTarget.value);
          setLit(0);
        }}
        onKeyDown={(event) => {
          if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            if (lines.length) setLit((at + (event.key === 'ArrowDown' ? 1 : lines.length - 1)) % lines.length);
          } else if (event.key === 'Enter') {
            event.preventDefault();
            void act(lines[at]);
          }
        }}
      />
      {!words && <p class="faint doc-add-said">{reading ? 'Reading what was opened lately' : lines.length ? 'Opened lately' : 'Nothing opened lately to add. Type to find a document.'}</p>}
      {words && found === null && <p class="faint doc-add-said">Finding</p>}
      {words && found?.length === 0 && <p class="faint doc-add-said">No document says that.</p>}
      <div class="doc-add-lines" role="menu" aria-label="Documents to add" ref={list}>
        {lines.map((line, nth) => (
          <button
            key={line.kind === 'add' ? line.offer.doc : `make:${line.project}:${line.library}`}
            type="button"
            role="menuitem"
            tabIndex={-1}
            class={classes('context-row', 'doc-add-line', line.kind === 'make' && 'doc-add-make')}
            data-lit={nth === at ? '' : undefined}
            data-offer={line.kind === 'add' ? line.offer.doc : undefined}
            onMouseDown={(event) => event.preventDefault()}
            onMouseMove={() => nth !== at && setLit(nth)}
            onClick={() => void act(line)}
          >
            {line.kind === 'add' ? (
              <span class="channel-doc-words">
                <span class="truncate">{line.offer.title}</span>
                <span class="faint truncate">{line.offer.where}</span>
              </span>
            ) : (
              <span class="channel-doc-words">
                <span class="truncate">New document “{line.title}”</span>
                {line.many && <span class="faint truncate">in {projectName(line.project)} {line.library}</span>}
              </span>
            )}
          </button>
        ))}
      </div>
    </div>
  );
}
