// The API, a page of the factory's (Factory, in Resources): every route
// the daemon serves, by area, as its API guide writes them down (`GET
// /api/routes`), narrowed by what is typed in its box, each with Try,
// which opens it in the drawer (`tryroute.tsx`); a project's saved
// requests by folder (`savedlist.tsx`); and what was sent from the page,
// each opened again from there. Its top row is a topic's (`pagetop.tsx`),
// the gear opening the drawer at Settings (which project's saved requests
// it shows) and Details (where the API is, and how it is asked from a
// terminal).

import { signal } from '@preact/signals';
import { useEffect, useState } from 'preact/hooks';
import { drawer, meta, projects } from '../store.ts';
import { areasOf, narrowed } from '../tryroute.ts';
import type { Route } from '../tryroute.ts';
import { readRoutes, routesServed } from '../trysent.ts';
import { Empty } from '../ui.tsx';
import { LinkButton, PinButton, Titled } from './pagehead.tsx';
import { DrawerGear, DrawerTabs, openPageDrawer, pageOfDrawer, PageTop } from './pagetop.tsx';
import { savedIn, savedShown, SavedList } from './savedlist.tsx';
import { openTry, Ticked, TriedList } from './tryroute.tsx';
import { scrollToPart, usePartAsked } from '../pageparts.ts';
import { Cardable } from './cardable.tsx';

export function ApiPage() {
  // An area or the saved requests, asked for from the side panel (`pageparts.ts`): scrolled into view.
  usePartAsked('api', (part) => scrollToPart(document.querySelector('.api-page'), part));
  const [trouble, setTrouble] = useState('');
  const [typed, setTyped] = useState('');
  useEffect(() => {
    readRoutes().catch((err) => setTrouble(err instanceof Error ? err.message : String(err)));
  }, []);
  const all = routesServed.value;
  if (trouble) return <Empty title="The routes could not be read">{trouble}</Empty>;
  if (!all) return <div class="empty">Reading the routes</div>;
  const shown = narrowed(all, typed);
  const open = pageOfDrawer(drawer.value) === OF;
  const openAt = (at: ApiPane) => {
    apiPane.value = at;
    if (!open) openPageDrawer(OF, { title: 'API', body: () => <ApiDrawer /> });
  };
  return (
    <div class="api-page">
      <PageTop
        class="api-top"
        where={
          <Titled>
            <h1 class="api-title">API</h1>
          </Titled>
        }
      >
        <span class="muted api-count">{shown.length === all.length ? `${all.length} routes` : `${shown.length} of ${all.length} routes`}</span>
        <LinkButton tab={{ kind: 'api' }} />
        <PinButton tab={{ kind: 'api' }} />
        <DrawerGear open={open} label={API_GEAR} onPress={() => (open ? (drawer.value = null) : openAt(apiPane.value))} />
      </PageTop>
      <div class="view-body stack" style="gap:16px">
        <p class="muted api-said">
          Every route this factory serves, as its API guide writes it down, with the scope a key needs for it. Try sends one from this page to this factory and nowhere else, as you or as one of your keys.
        </p>
        <input type="search" class="api-find" aria-label="Find a route" placeholder="Find a route: a method, a path, a scope, a word" value={typed} onInput={(event) => setTyped(event.currentTarget.value)} />
        <SavedList />
        <TriedList />
        {shown.length === 0 && <p class="muted">No route has all of “{typed}”.</p>}
        {areasOf(shown).map((area) => (
          <section key={area} class="panel api-area" aria-label={area} data-part={area}>
            <div class="panel-head">
              <h2 class="grow">{area}</h2>
            </div>
            <Cardable at={640}>
              <table class="api-routes">
                <tbody>
                  {shown
                    .filter((route) => route.area === area)
                    .map((route) => (
                      <RouteRow key={`${route.method} ${route.path}`} route={route} />
                    ))}
                </tbody>
              </table>
            </Cardable>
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

/** The thing the API page's drawer is of, and what its gear is called. */
const OF = 'api';
const API_GEAR = 'Settings and details';

/** A tab of the API page's drawer, the one last open kept while the program runs. */
type ApiPane = 'settings' | 'details';
const PANES: { id: ApiPane; name: string }[] = [
  { id: 'settings', name: 'Settings' },
  { id: 'details', name: 'Details' },
];
const apiPane = signal<ApiPane>('settings');

/** The API page's drawer: Settings (which project's saved requests it shows) and Details. */
function ApiDrawer() {
  const shown = apiPane.value;
  return (
    <div class="record-tabs topic-drawer api-drawer" data-pane={shown}>
      <DrawerTabs panes={PANES} shown={shown} label={API_GEAR} kind="api" of={OF} onChoose={(pane) => (apiPane.value = pane)} />
      <div role="tabpanel" id={`api-${shown}-${OF}`} aria-labelledby={`api-pane-${shown}-${OF}`}>
        {shown === 'settings' ? <ApiSettings /> : <ApiDetails />}
      </div>
    </div>
  );
}

/** Which project's saved requests the page shows. */
function ApiSettings() {
  if (projects.value.length === 0) return <p class="faint">No project yet: requests are saved in a project.</p>;
  return (
    <dl class="topic-details-list api-settings">
      <dt id="api-saved-in">Saved requests from</dt>
      <dd>
        <select aria-labelledby="api-saved-in" value={savedShown()} onChange={(event) => (savedIn.value = event.currentTarget.value)}>
          {projects.value.map((one) => (
            <option key={one.id} value={one.id}>
              {one.name}
            </option>
          ))}
        </select>
      </dd>
    </dl>
  );
}

/** Where the API is, how many routes it serves, and how it is asked from a terminal. */
function ApiDetails() {
  const cli = meta.value?.cli ?? 'mw';
  const count = routesServed.value?.length ?? 0;
  return (
    <dl class="topic-details-list api-details">
      <dt>Address</dt>
      <dd>
        <code>{`${location.origin}/api`}</code>
      </dd>
      <dt>Routes</dt>
      <dd>{count}</dd>
      <dt>From a terminal</dt>
      <dd>
        <code>{`${cli} api GET /api/me`}</code>
        <span class="faint">sent as the terminal is signed in</span>
      </dd>
      <dt>A key</dt>
      <dd class="faint">Sent with the header Authorization: Bearer and the key&apos;s token; Try sends as you or as one of your keys.</dd>
    </dl>
  );
}
