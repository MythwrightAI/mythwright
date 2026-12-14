// System resources, under each Measurements page (card 852): what the daemon's parts, each project, each agent's turn,
// hosted service and step spend of the machine, as one table laid out by the one table view (`spentrows.ts`, its views
// kept in this browser, `listviews.ts`). Followed while it is shown (`/api/metrics/resources/follow`, which the daemon
// samples every five seconds only while somebody follows it) and let go of as it goes: never asked on a timer. A row
// pressed opens its project.

import { useEffect, useMemo, useState } from 'preact/hooks';
import { shown as address } from '../api.ts';
import { KEPT_HERE, listTable } from '../listviews.ts';
import { openTab } from '../store.ts';
import { SPENT_LIST, SPENT_WIDTHS, spentFields, spentHead, spentOver, spentRows } from '../spentrows.ts';
import type { SpentTable } from '../spentrows.ts';
import { Laid, ViewsHead, useViews } from './laid.tsx';
import { useKept } from './returned.tsx';

/** Where the page follows what is spent: everything, or the projects it is of. */
const followed = (projects: string[] | null) => address(`/api/metrics/resources/follow${projects ? `?projects=${projects.map(encodeURIComponent).join(',')}` : ''}`);

/** The System resources of `projects` (every project and the daemon's own where it is none), as a section of Measurements. */
export function SystemResources({ projects }: { projects: string[] | null }) {
  const [lost, setLost] = useState(false);
  const of = projects ? projects.join(',') : '*';
  // What was followed is shown at once when its tab shows again, and followed again behind, as the rest of Measurements
  // is (`useKept`): made again, it said Reading… until the next sample came. It says whose it is: another's is not shown.
  const [followedHere, setFollowed] = useKept<{ of: string; table: SpentTable } | null>('metrics.spent', null);
  const table = followedHere?.of === of ? followedHere.table : null;
  useEffect(() => {
    setLost(false);
    if (projects?.length === 0) return;
    const stream = new EventSource(followed(projects), { withCredentials: true });
    stream.onmessage = (event) => {
      setFollowed({ of, table: JSON.parse(String(event.data)) as SpentTable });
      setLost(false);
    };
    // The browser follows again by itself; one closed for good (refused) is said.
    stream.onerror = () => stream.readyState === EventSource.CLOSED && setLost(true);
    return () => stream.close();
  }, [of]);
  const fields = useMemo(spentFields, []);
  const rows = useMemo(() => spentRows(table?.rows ?? []), [table]);
  const kept = useMemo(() => listTable(of, SPENT_LIST, fields, { name: 'All', kind: 'table', widths: SPENT_WIDTHS }), [of, fields]);
  const views = useViews(of, kept, SPENT_LIST, 'table', KEPT_HERE);
  const head = table ? spentHead(table) : [];
  return (
    <section class="panel spent" aria-label="System resources" data-part="System resources">
      <div class="view-head analytics-list-head">
        <h2 class="grow">
          System resources <span class="muted analytics-head-said">{table ? spentOver(table) : 'what each part of the factory spends of this machine'}</span>
        </h2>
        {table?.given && rows.length > 0 && <ViewsHead views={views} rows={rows} what="part" />}
      </div>
      {head.length > 0 && (
        <p class="faint analytics-pad spent-head">
          {head.map((line, at) => (
            <span key={line}>
              {at > 0 && <br />}
              {line}
            </span>
          ))}
        </p>
      )}
      {projects?.length === 0 && <p class="muted analytics-pad">Nothing here spends anything: there is no project.</p>}
      {lost && <p class="muted analytics-pad">System resources could not be followed.</p>}
      {!table && !lost && projects?.length !== 0 && <p class="muted analytics-pad">Reading…</p>}
      {table && !table.given && <p class="muted analytics-pad">{table.said}</p>}
      {table?.given && rows.length === 0 && <p class="muted analytics-pad">Nothing of these projects spends anything you may see.</p>}
      {table?.given && rows.length > 0 && (
        <div class="table-body analytics-list">
          <Laid
            views={views}
            fields={fields}
            rows={rows}
            people={[]}
            what="part"
            byHand={false}
            onOpen={(row) => typeof row.data.project === 'string' && openTab({ kind: 'project', id: row.data.project })}
          />
        </div>
      )}
    </section>
  );
}
