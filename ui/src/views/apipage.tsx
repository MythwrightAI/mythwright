// The API, a page of the factory's (Factory, in Resources): every route
// the daemon serves, by area, as its API guide writes them down (`GET
// /api/routes`), narrowed by what is typed in its box, each with Try,
// which opens it in the drawer (`tryroute.tsx`); a project's saved
// requests by folder (`savedlist.tsx`); and what was sent from the page,
// each opened again from there.

import { useEffect, useState } from 'preact/hooks';
import { areasOf, narrowed } from '../tryroute.ts';
import type { Route } from '../tryroute.ts';
import { readRoutes, routesServed } from '../trysent.ts';
import { Empty } from '../ui.tsx';
import { SavedList } from './savedlist.tsx';
import { openTry, Ticked, TriedList } from './tryroute.tsx';

export function ApiPage() {
  const [trouble, setTrouble] = useState('');
  const [typed, setTyped] = useState('');
  useEffect(() => {
    readRoutes().catch((err) => setTrouble(err instanceof Error ? err.message : String(err)));
  }, []);
  const all = routesServed.value;
  if (trouble) return <Empty title="The routes could not be read">{trouble}</Empty>;
  if (!all) return <div class="empty">Reading the routes</div>;
  const shown = narrowed(all, typed);
  return (
    <div class="api-page">
      <div class="view-head">
        <h1 class="grow">API</h1>
        <span class="muted">{shown.length === all.length ? `${all.length} routes` : `${shown.length} of ${all.length} routes`}</span>
      </div>
      <div class="view-body stack" style="gap:16px">
        <p class="muted api-said">
          Every route this factory serves, as its API guide writes it down, with the scope a key needs for it. Try sends one from this page to this factory and nowhere else, as you or as one of your keys.
        </p>
        <input type="search" class="api-find" aria-label="Find a route" placeholder="Find a route: a method, a path, a scope, a word" value={typed} onInput={(event) => setTyped(event.currentTarget.value)} />
        <SavedList />
        <TriedList />
        {shown.length === 0 && <p class="muted">No route has all of “{typed}”.</p>}
        {areasOf(shown).map((area) => (
          <section key={area} class="panel api-area" aria-label={area}>
            <div class="panel-head">
              <h2 class="grow">{area}</h2>
            </div>
            <table class="api-routes">
              <tbody>
                {shown
                  .filter((route) => route.area === area)
                  .map((route) => (
                    <RouteRow key={`${route.method} ${route.path}`} route={route} />
                  ))}
              </tbody>
            </table>
          </section>
        ))}
      </div>
    </div>
  );
}

function RouteRow({ route }: { route: Route }) {
  return (
    <tr class="api-route" data-route={`${route.method} ${route.path}`}>
      {/* First, where the drawer it opens leaves it in sight to try another. */}
      <td class="api-try">
        <button type="button" aria-label={`Try ${route.method} ${route.path}`} onClick={() => openTry(route)}>
          Try
        </button>
      </td>
      <td class="api-way">
        <span class={`try-method try-${route.method.toLowerCase()}`}>{route.method}</span> <code>{route.path}</code>
      </td>
      <td class="api-scope">
        <Ticked text={route.scope} />
      </td>
      <td class="api-does">
        <Ticked text={route.does} />
      </td>
    </tr>
  );
}
