// The Graph tab: the workspace the side panel is of, its wikis' pages, its
// projects' documents, cards and records, and what links them, drawn as
// dots and lines, flat or in three dimensions, as Obsidian draws a vault.
//
// It is read once (`graph.ts`) and again only where the daemon says
// something that changes its shape (a thing or a link made or taken away),
// never on a timer; a thing given a new title is named anew where it is
// drawn, and nothing else moves. It is drawn and laid out by the one stage
// every graph of the client has (`graphstage.tsx`), kept with the tab, so
// that a tab shown again is where it was. A thing pressed opens the drawer
// with what is known of it (`graphinfo.tsx`). The keyboard goes from a
// thing to the one linked to it nearest the way of the arrow, Enter opens
// its drawer, Escape closes it, and `/` goes to the filter: each a command
// of the `graph` context (`graphcommands.ts`). Where this browser cannot
// draw three dimensions, that is said in a sentence over the stage.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { held } from '../chosen.ts';
import { coalesce } from '../events.ts';
import { drawnOf, FOLLOWED, graphApi, KIND_CALLED, KINDS, pagedOf, touched } from '../graph.ts';
import type { Kind, Read } from '../graph.ts';
import { phone } from '../phone.ts';
import { workspaces } from '../spaces.ts';
import { drawer, projects } from '../store.ts';
import type { Drawer } from '../store.ts';
import { Empty, Pills, useEvents } from '../ui.tsx';
import { openedOut } from './drawerout.tsx';
import { GraphInfo, graphNow, livesSaid } from './graphinfo.tsx';
import { firstOf, GraphStage } from './graphstage.tsx';
import type { StageHandle } from './graphstage.tsx';
import { useKept } from './returned.tsx';
import { signs } from './signs.tsx';

/** The drawers this page opened: put away or changed by it, and nobody else's. */
const ours = new WeakSet<Drawer>();
const oursOpen = () => drawer.value !== null && ours.has(drawer.value);

function openInfo(node: { id: string; title: string } & Parameters<typeof pagedOf>[0]): void {
  const made: Drawer = { title: node.title, body: () => <GraphInfo id={node.id} />, page: pagedOf(node) ?? undefined };
  ours.add(made);
  drawer.value = made;
}

export function GraphView() {
  const all = workspaces.value;
  const of = held.value;
  const space = (of.kind === 'space' ? all.find((one) => one.id === of.id) : undefined) ?? all.find((one) => one.usual) ?? all[0] ?? null;
  const [project, setProject] = useKept<string | null>('graph.project', null);
  const [kinds, setKinds] = useKept<Kind[]>('graph.kinds', [...KINDS]);
  const [sought, setSought] = useKept('graph.sought', '');
  const [dims, setDims] = useKept<2 | 3>('graph.dims', 2);
  const [kept, setKept] = useKept<{ of: string; read: Read } | null>('graph.read', null);
  const [chosenId, setChosenId] = useKept<string | null>('graph.chosen', null);
  const [failed, setFailed] = useState<string | null>(null);
  // That a thing was named anew: drawn again where it stands.
  const [told, setTold] = useState(0);
  const narrowed = project !== null && space?.projects.includes(project) ? project : null;
  const asking = `${space?.id ?? ''}|${narrowed ?? ''}`;
  const read = kept?.of === asking ? kept.read : null;

  // Read as it is shown, again for whatever changes its shape, and of two readings on their way only the last asked is kept.
  const asked = useRef(0);
  const readNow = useMemo(
    () => () => {
      if (!space) return;
      const mine = ++asked.current;
      graphApi.read(space.id, narrowed).then(
        (got) => {
          if (mine !== asked.current) return;
          setKept({ of: asking, read: got });
          setFailed(null);
        },
        (err) => mine === asked.current && setFailed(err instanceof Error ? err.message : String(err)),
      );
    },
    [asking],
  );
  useEffect(readNow, [readNow]);
  const again = useMemo(() => coalesce(readNow, 250), [readNow]);

  const drawn = useMemo(() => drawnOf(read, kinds, sought), [read, kinds, sought]);
  const chosen = chosenId === null ? null : (drawn.index.get(chosenId) ?? null);
  const now = useRef({ read, drawn, sought });
  now.current = { read, drawn, sought };
  const stage = useRef<StageHandle>(null);

  // A thing given a new title is named anew where it is drawn: nothing is read, and nothing moves.
  const retitled = (id: string, title: string) => {
    const { read: had, drawn: shown, sought: seeking } = now.current;
    const node = had?.nodes.find((one) => one.id === id);
    if (!had || !node || node.title === title) return;
    node.title = title;
    const i = shown.index.get(id);
    if (i !== undefined) shown.nodes[i]!.title = title;
    // Filtered by title, it may be drawn or not now: what is drawn is worked out again.
    if (seeking.trim() !== '') setKept({ of: asking, read: { ...had } });
    else setTold((n) => n + 1);
  };
  useEvents(
    FOLLOWED,
    (event) => {
      if (!space) return;
      const touch = touched(event, space.projects, now.current.read?.tables);
      if (touch === 'shape') again();
      else if (touch) retitled(touch.titled, touch.title);
    },
    [again, space],
    again,
  );

  const seek = useRef<HTMLInputElement>(null);
  // What the drawer reads of the graph, and how a link in it goes to its thing here.
  graphNow.value = { drawn, spaceName: space?.name ?? '', go: (id) => stage.current?.choose(drawn.index.get(id) ?? null, { info: true, centre: true }) };
  useEffect(() => () => void (graphNow.value = null), []);

  // The commands of the graph that are this page's: the rest are its stage's.
  const command = (id: string, which: number | null): boolean => {
    switch (id) {
      case 'graph.page': {
        const page = which === null ? null : pagedOf(drawn.nodes[which]!);
        if (page) openedOut(page);
        return page !== null;
      }
      case 'graph.clear':
        if (!oursOpen()) return false;
        drawer.value = null;
        return true;
      case 'graph.filter':
        seek.current?.focus();
        seek.current?.select();
        return true;
      case 'graph.dims':
        setDims(dims === 2 ? 3 : 2);
        return true;
      default:
        return false;
    }
  };

  const choice = chosen === null ? null : drawn.nodes[chosen]!;
  const toggled = (kind: Kind) => setKinds(kinds.includes(kind) ? kinds.filter((one) => one !== kind) : KINDS.filter((one) => one === kind || kinds.includes(one)));
  const counts = useMemo(() => Object.fromEntries(KINDS.map((kind) => [kind, (read?.nodes ?? []).filter((one) => one.kind === kind).length])), [read]);

  if (!space) {
    return (
      <div class="graph-view">
        <div class="view-head">
          <h1>Graph</h1>
        </div>
        <Empty title="There is no workspace to draw yet" />
      </div>
    );
  }
  return (
    <div class="graph-view">
      <div class="view-head graph-head">
        <h1>
          Graph <span class="faint graph-of">{space.name}</span>
        </h1>
        <Pills
          value={String(dims) as '2' | '3'}
          options={[
            ['2', '2D'],
            ['3', '3D'],
          ]}
          onChange={(next) => setDims(next === '3' ? 3 : 2)}
        />
        <select class="graph-project" aria-label="Resource group" value={narrowed ?? ''} onChange={(event) => setProject((event.target as HTMLSelectElement).value || null)}>
          <option value="">Every resource group</option>
          {space.projects.map((id) => (
            <option key={id} value={id}>
              {projects.value.find((one) => one.id === id)?.name ?? id}
            </option>
          ))}
        </select>
        <div class="graph-kinds" role="group" aria-label="Kinds">
          {KINDS.map((kind) => (
            <button key={kind} class="graph-kind" data-kind={kind} aria-pressed={kinds.includes(kind)} onClick={() => toggled(kind)}>
              <span class="graph-dot" data-kind={kind} />
              {KIND_CALLED[kind].many}
              <span class="faint">{counts[kind] ?? 0}</span>
            </button>
          ))}
        </div>
        <input
          ref={seek}
          class="graph-seek"
          type="search"
          placeholder="Filter by title"
          aria-label="Filter by title"
          value={sought}
          onInput={(event) => setSought((event.target as HTMLInputElement).value)}
          onKeyDown={(event) => {
            // Enter goes to the graph at the first thing found; Escape back to it as it is.
            if (event.key === 'Enter' || event.key === 'Escape') {
              event.preventDefault();
              event.stopPropagation();
              if (event.key === 'Enter' && drawn.nodes.length > 0) stage.current?.choose(firstOf(drawn), { centre: true });
              (event.currentTarget.closest('.graph-view')?.querySelector('.graph-stage') as HTMLElement | null)?.focus();
            }
          }}
        />
      </div>
      <GraphStage
        handle={stage}
        drawn={drawn}
        dims={dims}
        kept="graph"
        chosenId={chosenId}
        setChosenId={setChosenId}
        onInfo={(i) => openInfo(drawn.nodes[i]!)}
        infoOpen={oursOpen}
        onCommand={command}
        told={told}
        onFlat={() => setDims(2)}
        label={`Graph of ${space.name}: ${drawn.nodes.length} things, ${drawn.edges.length} links. Arrows go from thing to thing, Enter says more, / filters.`}
        of={space.id}
        read={read !== null}
        failed={failed !== null}
      >
        {failed && (
          <div class="graph-said" role="alert">
            <p>The graph could not be read: {failed}</p>
            <button onClick={readNow}>Try again</button>
          </div>
        )}
        {read && drawn.nodes.length === 0 && !failed && (
          <div class="graph-said">
            <p>{read.nodes.length === 0 ? 'Nothing here links yet: write a page, a document, a card or a record, and it is drawn here.' : 'Nothing is shown with these filters.'}</p>
          </div>
        )}
        <p class="graph-status" aria-live="polite">
          {choice ? (
            <>
              <span class="graph-dot" data-kind={choice.kind} />
              <strong class="truncate">{choice.title}</strong>
              <span class="faint truncate">{livesSaid(choice, space.name)}</span>
            </>
          ) : (
            <span class="faint">{phone.value ? (dims === 3 ? 'Drag to turn · pinch to zoom' : 'Drag to move · pinch to zoom') : dims === 3 ? 'Drag to turn · scroll to zoom · arrows go from thing to thing' : 'Drag to move · scroll to zoom · arrows go from thing to thing'}</span>
          )}
        </p>
        <span class="graph-mark faint" aria-hidden="true">
          {signs.graph(14)}
        </span>
      </GraphStage>
    </div>
  );
}
