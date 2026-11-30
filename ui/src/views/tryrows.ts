// Try beside each route a page writes down: a row of a table whose first
// cell is `` `METHOD /path` `` of a route the daemon serves (the API
// guide's tables, `docs/api/routes.md`, read in a library as a page) is
// given a Try button at its end, which opens the route in the drawer.
//
// A page is drawn in a frame that runs nothing (`file.tsx`): the button
// is put there by the client, which hears its press itself, as it hears
// a link's.

import { routeNamed } from '../tryroute.ts';
import { readRoutes } from '../trysent.ts';
import { openTry } from './tryroute.tsx';

const LOOK = `.try-route{margin-left:8px;padding:1px 8px;font:inherit;font-size:.8em;border:1px solid currentColor;border-radius:4px;background:transparent;color:inherit;opacity:.75;cursor:pointer}.try-route:hover,.try-route:focus-visible{opacity:1}`;

/** Gives each row of the frame's page that names a route served its Try button; once. */
export function offerTry(frame: HTMLIFrameElement | null): void {
  const page = frame?.contentDocument;
  if (!page?.body || page.body.dataset.tried !== undefined) return;
  const cells = [...page.querySelectorAll('tr > td:first-child')].filter((cell) => /^(GET|POST|PUT|PATCH|DELETE) \//.test(cell.querySelector('code')?.textContent ?? ''));
  if (cells.length === 0) return;
  page.body.dataset.tried = '';
  void readRoutes()
    .then((routes) => {
      if (frame?.contentDocument !== page) return;
      const style = page.createElement('style');
      style.textContent = LOOK;
      page.head?.append(style);
      for (const cell of cells) {
        const route = routeNamed(cell.querySelector('code')?.textContent ?? '', routes);
        if (!route) continue;
        const button = page.createElement('button');
        button.type = 'button';
        button.className = 'try-route';
        button.textContent = 'Try';
        button.setAttribute('aria-label', `Try ${route.method} ${route.path}`);
        button.addEventListener('click', (event) => {
          event.preventDefault();
          openTry(route);
        });
        cell.append(button);
      }
    })
    .catch(() => {
      // Nothing is offered where the routes could not be read: the page is as it was.
    });
}
