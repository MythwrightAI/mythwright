// What the drawer says of a thing pressed in a workspace's graph: what it
// is and where it lives, the first lines of what it says, when it was last
// edited and by whom, Open, and what it links to and what links to it,
// each a button that goes to that thing in the graph, with a second that
// opens its page. What it says and who edited it are read once as it is
// shown (`GET /api/records/{id}`); the rest is the graph's as the page
// has it (`graphNow`), so that it follows the graph as that is read again.

import { signal } from '@preact/signals';
import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { KIND_CALLED, pagedOf, summaryOf, viaSaid } from '../graph.ts';
import type { Drawn, GraphNode } from '../graph.ts';
import { exactly, since } from '../stamps.ts';
import { projects } from '../store.ts';
import type { Row } from '../table.ts';
import { openedOut } from './drawerout.tsx';
import { signs } from './signs.tsx';
import { namer } from './stamped.tsx';

/** The graph showing, as its drawer reads it: what is drawn, the workspace's name, and how to go to a thing in it. */
export const graphNow = signal<{ drawn: Drawn; spaceName: string; go: (id: string) => void } | null>(null);

const projectName = (id: string) => projects.value.find((one) => one.id === id)?.name ?? id;

/** Where a thing lives, in words: its kind, its workspace, its project, and its table or file. */
export function livesSaid(node: GraphNode, spaceName: string): string {
  const parts = [KIND_CALLED[node.kind].one, spaceName];
  if (node.project) parts.push(projectName(node.project));
  if (node.kind === 'document' && node.path) parts.push(node.path);
  else if (node.kind === 'record' && node.table) parts.push(node.table);
  else if (node.kind === 'card') parts.push(`card ${node.id}`);
  return parts.join(' · ');
}

/** The things one links to (`out`) or that link to it, each once, with what links them. */
function linked(drawn: Drawn, id: string, out: boolean): { node: GraphNode; vias: string[] }[] {
  const found = new Map<string, string[]>();
  for (const edge of drawn.edges) {
    const [here, there] = out ? [edge.from, edge.to] : [edge.to, edge.from];
    if (here !== id) continue;
    found.set(there, [...(found.get(there) ?? []), viaSaid(edge.via)]);
  }
  return [...found].map(([other, vias]) => ({ node: drawn.nodes[drawn.index.get(other)!]!, vias }));
}

function Links({ title, of, go }: { title: string; of: { node: GraphNode; vias: string[] }[]; go: (id: string) => void }) {
  return (
    <section class="graph-links" aria-label={title}>
      <h3>
        {title} <span class="faint">{of.length}</span>
      </h3>
      {of.length === 0 ? (
        <p class="faint graph-none">None</p>
      ) : (
        <ul>
          {of.map(({ node, vias }) => (
            <li key={node.id} class="graph-link" data-node={node.id}>
              <button class="ghost graph-link-go" title={`Go to ${node.title} in the graph`} onClick={() => go(node.id)}>
                <span class="graph-dot" data-kind={node.kind} />
                <span class="truncate grow">{node.title}</span>
                <span class="faint graph-via">{vias.join(', ')}</span>
              </button>
              {pagedOf(node) && (
                <button class="ghost icon graph-link-open" aria-label={`Open ${node.title}`} title="Open its page" onClick={() => openedOut(pagedOf(node) ?? undefined)}>
                  {signs.openOut()}
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** The drawer's body for the thing `id` of the graph showing. */
export function GraphInfo({ id }: { id: string }) {
  const now = graphNow.value;
  const at = now?.drawn.index.get(id);
  const node = at === undefined ? undefined : now!.drawn.nodes[at];
  const [row, setRow] = useState<{ id: string; row: Row } | null>(null);
  const [unread, setUnread] = useState<string | null>(null);
  // Read once for the thing, and again where the graph was read again (it may have been edited).
  useEffect(() => {
    let gone = false;
    setUnread(null);
    api.record(id).then(
      (read) => !gone && setRow({ id, row: read }),
      (err) => !gone && setUnread(err instanceof Error ? err.message : String(err)),
    );
    return () => void (gone = true);
  }, [id, now?.drawn]);
  if (!now || !node) {
    return (
      <div class="graph-info">
        <p class="faint">It is not in the graph as it is shown now: it was taken away, or the filters leave it out.</p>
      </div>
    );
  }
  const mine = row?.id === id ? row.row : null;
  const summary = mine ? summaryOf(node.kind, mine.data, node.title) : '';
  const edited = mine ? (mine.edited || mine.updated || null) : null;
  const by = mine?.edited_by ? namer([])(mine.edited_by) : null;
  const page = pagedOf(node);
  return (
    <div class="graph-info" data-node={node.id}>
      <p class="graph-lives">
        <span class="graph-dot" data-kind={node.kind} />
        <span>{livesSaid(node, now.spaceName)}</span>
      </p>
      {mine === null && unread === null && <p class="faint">Reading…</p>}
      {unread && <p class="faint">What it says could not be read: {unread}</p>}
      {summary && <p class="graph-summary">{summary}</p>}
      {mine && !summary && <p class="faint">It says nothing beside its title.</p>}
      {edited !== null && (
        <p class="faint graph-edited">
          Edited{' '}
          <time dateTime={new Date(edited).toISOString()} title={exactly(edited)}>
            {since(edited)}
          </time>
          {by && ` by ${by}`}
        </p>
      )}
      {page && (
        <div class="graph-acts">
          <button class="graph-open" onClick={() => openedOut(page)}>
            Open
          </button>
        </div>
      )}
      <Links title="Links out" of={linked(now.drawn, id, true)} go={now.go} />
      <Links title="Links in" of={linked(now.drawn, id, false)} go={now.go} />
    </div>
  );
}
