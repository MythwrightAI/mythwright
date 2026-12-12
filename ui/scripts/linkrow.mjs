// The row a link is, at the top of the drawer it is read beside (card 1048), as Notion's side peek shows a database
// page's properties. A day's note in Lifeos bookmarks three pages of a site on the machine's own loopback: one that is
// the address of a row of the table of articles (a rating chosen of 1 to 5, and why, in words), one that is the address
// of a row of a private table, and one that is no row's. Ada opens the first beside the note: the drawer rises to the
// workbench's top on a ground of its own (card 1218), its head its one line, the » and the site at its left and
// Properties · 2 and Open in browser at its right (card 1214; on a phone the site, Properties, Open in browser and the
// », as before), the page framed right under it, the row's properties closed in a browser that has said nothing (card
// 1212). Properties pressed, the row's table and name and both of its fields, each Empty, open again after a reload;
// she chooses a rating of 4 and writes why, and the row has both, each change said once; Properties pressed again
// closes them. The frame fills the drawer, scrolled to its end, its foot within a few pixels of the drawer's. Its
// properties' grips stand clear of their names and of the drawer's edge; a press on Rating's grip moves nothing, a drag
// puts it after Notes, saved once, each grip then beside its own line (cards 1210, 1211). The one that is no row's
// shows nothing over the page and no Properties. Theo, a member who may not read the private table, opens its link
// beside: nothing of the row; Ada sees it, and sees it again when its read is dropped twice as the network changed,
// asked again by the drawer. At 1280 and at a phone's 390 across. Each bookmark is pressed once its box is still, and
// each side view waits for its own link's row (card 1248). A wait for the row that times out says
// what the drawer holds, what the page asked of the link's row and the project's tables and what each answered, and
// what the daemon answers now (`showing`).
//
//   DAEMON=../target/debug/factory node scripts/linkrow.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 1048) the row a link is, at the top of the drawer it is read beside: a day's note bookmarking a row's address
// of a table of articles (a rating of 1 to 5 and why), a private table's row and a page that is no row's; opened
// beside, the drawer at the workbench's top on a ground of its own (card 1218), its head one line, the » and the site
// at its left and Properties · 2 and Open in browser at its right (on a phone the site, Properties, Open in browser
// and the », as before), nothing between it and the framed page (card 1214); the row's properties closed in a browser
// that has said nothing (card 1212), Properties naming the table in its tip; pressed, the row's table and name and
// its two fields over the framed page, each Empty, what the notes are for said where it is pointed at, and open again
// after a reload; a rating chosen and why written there, the row holding both and each change said once; Properties
// pressed again closing them; nothing over a page that is no row's and no Properties; the private row to the owner
// and nothing of it to a member who may not read its table; the private row opened again with its read dropped twice
// as the network changed, read again by the drawer and shown; each bookmark pressed once its box is still (a drawer
// put away widens the page and the feed is laid out in two columns a frame later: a box read in between pressed the
// next card, card 1248), the drawer framing the link pressed and its own link's row answered; a wait for the row that
// times out says what the drawer holds, what the page asked of the row and the tables and what each answered, and
// what the daemon answers now; the frame's foot within a few pixels of the drawer's once the drawer is scrolled to
// its end (card 1137), and nothing under the pointer that draws a label of its own once the drawer is open; the note
// keeping its own row beside the link at each picture (`pageRowKept`, card 1241); at 1280 and 390 across
// (`linkrow-*-<width>-<scheme>.png`). In the side view (cards 1210, 1211): each grip clear of its name and of the
// drawer's edge and beside its own line, at 1280 and 390; a press on Rating's grip moves and saves nothing; dragged
// below Notes it is put after it, saved once, each grip then beside its own line (`linkrow-1b-moved-1280-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { createServer } from 'node:http';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageRowKept } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { gripsAstray, middleOf, placings } from './grips.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'linkrow-data');
const home = join(out, 'linkrow-home');
const scheme = process.env.SCHEME ?? 'dark';

/** The note, written as LifeOS writes one: by a blueprint through the runner's file action. */
const DAILY = `
var meta = { name: "daily", takes: [{ name: "note", kind: "text" }], does: ["fs.write"], ends: ["written"] };
function next(view) {
  if ((view.done || []).length) return { end: "written" };
  return { do: [{ key: "note", do: "fs.write", with: { path: "docs/days/sunday.md", content: view.about.note } }] };
}
`;
/** The articles read, rated with why; and a private table a member may not read. */
const TABLES = blueprint({
  name: 'reading',
  holds: ['projects', 'records', 'private'],
  steps: [
    {
      key: 'articles',
      do: 'collection.ensure',
      with: {
        project: 'lifeos',
        name: 'articles',
        fields: {
          title: { type: 'text', required: true },
          url: { type: 'text' },
          rating: { type: 'choice', of: ['1', '2', '3', '4', '5'] },
          notes: { type: 'text', description: 'Why this rating, for whoever reads it later' },
        },
      },
    },
    { key: 'kept', do: 'collection.ensure', with: { project: 'lifeos', name: 'kept', reads: 'private:lifeos', fields: { title: { type: 'text', required: true }, link: { type: 'text' }, why: { type: 'text' } } } },
  ],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// The site: every page lets itself be framed.
const story = (title) =>
  `<!doctype html><html><head><title>${title}</title><meta property="og:title" content="${title}"><meta property="og:site_name" content="Example Journal"></head>` +
  `<body><article><h1>${title}</h1><p>The first paragraph of ${title.toLowerCase()}, long enough to be read as words of an article.</p></article></body></html>`;
const site = createServer((request, answer) => {
  const title = { '/queues': 'Queues', '/secret': 'Secret plans', '/nobody': 'Nobody’s page' }[request.url];
  if (!title) return answer.writeHead(404).end();
  answer.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }).end(story(title));
});
await new Promise((listening) => site.listen(0, '127.0.0.1', listening));
const where = `http://127.0.0.1:${site.address().port}`;

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const key = JSON.parse((await cli('key', 'rows', '--json')).stdout).token;
  const asking = (path, how = {}) => fetch(`${url}/api${path}`, { ...how, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
  const sent = async (path, body, method = 'POST') => {
    const answer = await asking(path, { method, body: JSON.stringify(body) });
    const said = await answer.json();
    if (!answer.ok) throw new Error(`${method} ${path}: ${JSON.stringify(said)}`);
    return said;
  };
  await sent('/icons/fetching', { on: true }, 'PUT');
  await cli('project', 'create', '--bare', 'Lifeos');
  await cli('apply', 'std/docs', '--project', 'lifeos');
  await loaded(cli, home, TABLES);
  await cli('apply', 'reading', '--project', 'lifeos');
  const row = await sent('/collections/lifeos/articles/records', { fields: { title: 'Queues and their tails', url: `${where}/queues` } });
  await sent('/collections/lifeos/kept/records', { fields: { title: 'Kept plans', link: `${where}/secret`, why: 'Nobody else is to know' } });
  const daily = await sent('/blueprints', { source: DAILY, file: 'daily.js' });
  const note = ['# Sunday', '', '## Reading', '', `[Queues](${where}/queues)`, '', `[Secret](${where}/secret)`, '', `[Nobody](${where}/nobody)`, '', 'Read: 3 picked.', ''].join('\n');
  const applied = await sent('/apply', { blueprint: `daily@${daily.version}`, project: 'lifeos', params: { note }, wait: true });
  if (applied.finished?.status !== 'ok') throw new Error(`the note was not written: ${JSON.stringify(applied)}`);
  // Each bookmark fetched once as the note is written, and kept as one that may be framed: what is waited for.
  for (let tries = 0; ; tries += 1) {
    const kept = await Promise.all(['/queues', '/secret', '/nobody'].map(async (path) => (await asking(`/bookmarks?url=${encodeURIComponent(where + path)}`)).json()));
    if (kept.every((one) => one.kept && one.framed)) break;
    if (tries > 100) throw new Error(`expected the factory to fetch the note's bookmarks: ${JSON.stringify(kept)}`);
    await new Promise((then) => setTimeout(then, 100));
  }
  // Theo, a member, who may read the note and the articles and not the private table.
  const code = JSON.parse((await cli('invite', '--json')).stdout).code;
  const joined = await fetch(`${url}/api/auth/register`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ email: 'theo@example.com', name: 'Theo', password: 'correct horse', invite: code }) });
  if (!joined.ok) throw new Error(`expected Theo to have registered, got ${joined.status}`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const signedIn = async (email, width) => {
    // Signed in where the rail shows, then at the width asked, as a phone opens the note.
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    heard(page);
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    await page.setViewportSize({ width, height: 860 });
    await page.goto(`${url}/lifeos/docs/days/sunday.md`);
    await page.locator('.topic-page .ProseMirror p', { hasText: 'Read: 3 picked.' }).waitFor();
    await page.waitForFunction(() => document.querySelectorAll('.ProseMirror .bookmark:not(.plain)').length === 3);
    return page;
  };
  /**
   * What the page asked the daemon of a link's rows and of the project's tables, and what each answered, kept by page, so
   * that a wait for the row that times out says what was asked and answered (card 1248) rather than only that it waited.
   */
  const asked = new Map();
  const heard = (page) => {
    const kept = [];
    asked.set(page, kept);
    const started = Date.now();
    const of = (request) => /\/rowed\?url=|\/collections\?/.test(request.url());
    const said = (request) => `${request.method()} ${decodeURIComponent(new URL(request.url()).pathname + new URL(request.url()).search)}`;
    page.on('request', (request) => of(request) && kept.push({ at: Date.now() - started, asked: said(request), answered: 'nothing yet' }));
    const answered = async (request, what) => {
      const one = kept.findLast((each) => each.asked === said(request) && each.answered === 'nothing yet');
      if (one) one.answered = `${what} after ${Date.now() - started - one.at} ms`;
    };
    page.on('requestfailed', (request) => of(request) && answered(request, `failed: ${request.failure()?.errorText}`));
    page.on('requestfinished', async (request) => {
      if (!of(request)) return;
      const response = await request.response();
      let body = '';
      try {
        const read = await response.json();
        body = read.rows ? `rows ${JSON.stringify(read.rows.map((one) => `${one.table}:${one.row?.data?.title}`))}, project ${read.project}` : read.collections ? `tables ${read.collections.map((one) => one.name).join(' ')}` : JSON.stringify(read).slice(0, 200);
      } catch (err) {
        body = `unread: ${err.message}`;
      }
      await answered(request, `${response.status()} ${body}`);
    });
  };
  /**
   * Waits for `waited` (a locator to show, or what is awaited, as an answer); where it does not come, says what the drawer
   * holds, what was asked and answered, and what the daemon answers now.
   */
  const showing = async (page, waited, what) => {
    try {
      return await (typeof waited.waitFor === 'function' ? waited.waitFor() : waited);
    } catch (err) {
      const drawn = await page
        .evaluate(() => {
          const drawer = document.querySelector('.main > .drawer');
          if (!drawer) return 'no drawer';
          const body = drawer.querySelector('.drawer-body');
          return {
            label: drawer.getAttribute('aria-label'),
            classes: drawer.className,
            head: [...drawer.querySelectorAll('.drawer-head button')].map((one) => `${one.textContent.trim() || one.getAttribute('aria-label')}${one.hasAttribute('aria-expanded') ? ` (expanded ${one.getAttribute('aria-expanded')})` : ''}`),
            body: body ? [...body.querySelectorAll('*')].slice(0, 30).map((one) => `${one.tagName.toLowerCase()}.${[...one.classList].join('.')}`) : null,
            frame: drawer.querySelector('iframe.beside-frame')?.getAttribute('src') ?? null,
            folded: localStorage.getItem('client.linked.folded'),
            row: drawer.querySelector('.linked-row')?.textContent ?? null,
            drawers: document.querySelectorAll('.drawer').length,
          };
        })
        .catch((failed) => `unread: ${failed.message}`);
      const kept = asked.get(page) ?? [];
      if (typeof drawn === 'object' && drawn.frame) drawn.frame = new URL(drawn.frame, url).searchParams.get('url');
      const rowed = kept.findLast((one) => one.asked.includes('/rowed?url='));
      const now = rowed ? await (await asking(rowed.asked.replace(/^GET \/api/, ''))).text().catch((failed) => failed.message) : 'never asked';
      const tables = await (await asking('/collections?project=lifeos')).json().then((read) => read.collections.map((one) => one.name).join(' '), (failed) => failed.message);
      throw new Error(
        `expected ${what}: ${err.message.split('\n')[0]}\n  the drawer: ${JSON.stringify(drawn)}\n  asked by the page, and answered:\n${kept.slice(-12).map((one) => `    at ${one.at} ms ${one.asked}: ${one.answered}`).join('\n')}\n  the daemon now, of the last row asked: ${now.slice(0, 400)}\n  the project's tables now: ${tables}`,
      );
    }
  };
  /** The bookmark `nth` opened beside the note, its page framed in the drawer, and the drawer's row asked and answered. */
  const beside = async (page, nth) => {
    const card = page.locator('.ProseMirror .writer-drawn[data-drawn="bookmark"] .bookmark').nth(nth);
    // Its own link's row, answered: never another's, read again as its drawer was put away (card 1248).
    const link = await card.getAttribute('data-bookmark');
    const answered = page.waitForResponse((answer) => answer.url().includes('/rowed?url=') && new URL(answer.url()).searchParams.get('url') === link);
    // Pressed where its title is once its box is still, and only where the press lands on it (card 1248): a drawer just put
    // away widens the page, and the feed is laid out in two columns again a frame later (`write/bookmarked.ts`), so a box
    // read in between was where the next card stood by the time the press came, and the drawer framed that card's page.
    const title = card.locator('.bookmark-title');
    await title.click({ position: { x: 10, y: (await title.boundingBox()).height / 2 } });
    const item = await page.getByRole('menu').getByRole('menuitem', { name: /^Open beside/ }).boundingBox();
    const [x, y] = [item.x + item.width / 2, item.y + item.height / 2];
    await page.mouse.click(x, y);
    const framed = new URL(await page.locator('.drawer iframe.beside-frame').getAttribute('src'), url).searchParams.get('url');
    expect(`the drawer to frame the link opened, ${link}, got ${framed}`, framed === link);
    expect('the row a link is asked as it is opened beside', (await showing(page, answered, `its own link's row answered (${link})`)).status() === 200);
    // The pointer stays where it pressed: nothing under it now draws a label of its own over the drawer.
    await settled(page);
    const labelled = await page.evaluate(([x, y]) => {
      for (let at = document.elementFromPoint(x, y); at; at = at.parentElement) if (at.getAttribute('title')) return `${at.tagName}: ${at.getAttribute('title')}`;
      return null;
    }, [x, y]);
    expect(`no label drawn under the pointer once the drawer is open, got ${labelled}`, labelled === null);
    return page.locator('.drawer');
  };
  const close = async (page) => {
    await page.locator('.drawer .drawer-fold').click();
    await page.locator('.drawer').waitFor({ state: 'detached' });
  };
  const settled = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.effect?.getTiming().iterations === Infinity || one.playState !== 'running'));
  /**
   * That the drawer's head is its one line (card 1214): the site at its left, and at its right Properties where the link
   * is a row's, then Open in browser, then the », each on that line; and nothing between it and the framed page, the site's
   * own line and the row's line gone.
   */
  const headLine = async (page, width) => {
    await settled(page);
    const laid = await page.evaluate(() => {
      const box = (one) => (one ? one.getBoundingClientRect().toJSON() : null);
      const head = document.querySelector('.drawer .drawer-head');
      const named = (pattern) => [...head.querySelectorAll('button')].find((one) => pattern.test(one.textContent.trim() || one.getAttribute('aria-label') || ''));
      return {
        head: box(head),
        title: head.querySelector('.panel-top-title')?.textContent ?? null,
        titled: box(head.querySelector('.panel-top-title')),
        drawer: box(document.querySelector('.main > .drawer')),
        view: box([...document.querySelectorAll('.panes .view:not([data-away])')].sort((a, b) => b.getBoundingClientRect().right - a.getBoundingClientRect().right)[0]),
        ground: [getComputedStyle(document.querySelector('.main > .drawer')).backgroundColor, getComputedStyle(document.querySelector('.panes .view:not([data-away])')).backgroundColor],
        properties: box(named(/^Properties/)),
        outside: box(named(/^Open in browser$/)),
        away: box(head.querySelector('.drawer-fold')),
        frame: box(document.querySelector('.drawer iframe.beside-frame')),
        between: [...document.querySelectorAll('.drawer .article-read > *')].findIndex((one) => one.matches('iframe.beside-frame')),
        siteLine: document.querySelectorAll('.drawer .article-head, .drawer .article-site').length,
      };
    });
    const on = (one) => one === null || (one.top >= laid.head.top - 0.5 && one.bottom <= laid.head.bottom + 0.5);
    expect(`the site named in the head at ${width}, got ${laid.title}`, laid.title === new URL(where).host);
    expect(`Open in browser and the » on the head's line, at ${width}: ${JSON.stringify(laid)}`, laid.outside && laid.away && on(laid.outside) && on(laid.away) && on(laid.properties));
    if (width >= 800) {
      // Beside the page (card 1218): at the workbench's top, over the page's top row, on a ground of its own; the » first,
      // the site after it, and Properties and Open in browser at the right.
      expect(`the drawer at the workbench's top on a ground of its own, at ${width}: ${JSON.stringify(laid)}`, Math.abs(laid.drawer.top - laid.view.top) <= 1 && laid.ground[0] !== laid.ground[1]);
      expect(`the », the site, then Properties and Open in browser, at ${width}: ${JSON.stringify(laid)}`, laid.away.right <= laid.titled.left && laid.titled.right <= (laid.properties ?? laid.outside).left && (laid.properties === null || laid.properties.right <= laid.outside.left));
    } else {
      // On a phone it has the screen, as before: the site at its left, Properties, Open in browser, then the ».
      expect(`Properties, then Open in browser, then the », at ${width}: ${JSON.stringify(laid)}`, (laid.properties === null || laid.properties.right <= laid.outside.left) && laid.outside.right <= laid.away.left);
    }
    expect(`the head one line, at ${width}: ${JSON.stringify(laid.head)}`, laid.head.height <= 64);
    expect(`nothing between the head and the page, at ${width}: ${JSON.stringify(laid)}`, laid.siteLine === 0 && laid.between === 0 && Math.abs(laid.frame.top - laid.head.bottom) <= 2 && Math.abs(laid.frame.right - laid.head.right) <= 2);
  };
  /** That the frame fills the drawer, scrolled to its end (card 1137: the drawer scrolls as one, the page as tall as it): its foot within a few pixels of the drawer's. */
  const fills = async (page, width) => {
    await settled(page);
    await page.evaluate(() => {
      const body = document.querySelector('.drawer .drawer-body');
      body.scrollTop = body.scrollHeight;
    });
    const [frame, body] = [await page.locator('.drawer iframe.beside-frame').boundingBox(), await page.locator('.drawer .drawer-body').boundingBox()];
    const gap = body.y + body.height - (frame.y + frame.height);
    expect(`the frame's foot within a few pixels of the drawer's at ${width} (${Math.round(gap)} px apart: ${JSON.stringify([frame, body])})`, gap >= 0 && gap <= 8);
  };
  const shot = async (page, name, width) => {
    // The note keeps its own row beside the link, none of it in the drawer's head (card 1241).
    await pageRowKept(page, `with a link opened beside it (${name}) at ${width}`);
    const box = await page.locator('.drawer').boundingBox();
    await page.screenshot({ path: `${out}/linkrow-${name}-${width}-${scheme}.png`, clip: { x: Math.max(0, box.x), y: Math.max(0, box.y), width: Math.min(box.width, width - Math.max(0, box.x)), height: box.height } });
  };
  /** How many times the row was said changed since `after`, as the owner reads what happened. */
  const changes = async (after) => {
    const said = await (await asking('/events/recent?topics=record.updated&limit=100')).json();
    return said.events.filter((event) => event.seq > after && event.data?.id === row.id).map((event) => event.data.changed ?? []);
  };

  for (const width of [1280, 390]) {
    const ada = await signedIn('ada@example.com', width);
    // ---- the row the link is, over the page framed -------------------------------------------------------------------
    let drawer = await beside(ada, 0);
    const linked = drawer.locator('.linked-row');
    const prop = (name) => linked.locator(`[data-prop="${name}"]`);
    // ---- the drawer's head its one line, the page right under it, Properties closed at first (cards 1212, 1214) -------
    const properties = drawer.locator('.drawer-head').getByRole('button', { name: 'Properties · 2', exact: true });
    await properties.waitFor();
    expect('Properties naming the table in its tip', (await properties.getAttribute('title')).includes('Articles'));
    await headLine(ada, width);
    expect('its properties closed at first', (await linked.count()) === 0 && (await properties.getAttribute('aria-expanded')) === 'false');
    expect('nothing kept of the choice before one is made', (await ada.evaluate(() => localStorage.getItem('client.linked.folded'))) === null);
    await shot(ada, '0-closed', width);
    await properties.click();
    await showing(ada, prop('rating'), `the row's properties once Properties is pressed, at ${width}`);
    expect(`the row's table and name over its properties (${await linked.locator('.linked-head').innerText()})`, (await linked.locator('.linked-head').innerText()).includes('Queues and their tails'));
    expect('Properties open, and kept so in this browser', (await properties.getAttribute('aria-expanded')) === 'true' && (await ada.evaluate(() => localStorage.getItem('client.linked.folded'))) === '0');
    await close(ada);
    await ada.reload();
    await ada.waitForFunction(() => document.querySelectorAll('.ProseMirror .bookmark:not(.plain)').length === 3);
    drawer = await beside(ada, 0);
    await showing(ada, prop('rating'), `the row's properties open again after a reload, at ${width}`);
    expect('still open after a reload', (await properties.getAttribute('aria-expanded')) === 'true');
    const named = (await linked.locator('dt').allInnerTexts()).map((one) => one.trim());
    expect(`its rating and why, and not its link or its name, got ${JSON.stringify(named)}`, JSON.stringify([...named].sort()) === '["Notes","Rating"]');
    expect('what the notes are for, said where it is pointed at', (await prop('notes').locator('dt').getAttribute('title')) === 'Why this rating, for whoever reads it later');
    if (width === 1280) {
      expect('both Empty', (await linked.locator('.doc-prop-empty').count()) === 2);
      await fills(ada, width);
      await shot(ada, '1-row', width);
      // ---- its properties put in another order there (cards 1210, 1211, `grips.mjs`) ----------------------------------
      const list = linked.locator('dl');
      const order = () => linked.locator('[data-prop]').evaluateAll((all) => all.map((one) => one.getAttribute('data-prop')).join(' '));
      const framed = () => ada.evaluate(() => new Promise((then) => requestAnimationFrame(() => requestAnimationFrame(then))));
      const placed = placings(ada);
      let astray = await gripsAstray(list, width, linked);
      expect(`each grip in the side view beside its own line, with room of its own: ${astray.join('; ')}`, astray.length === 0);
      expect(`rating, then notes, got ${await order()}`, (await order()) === 'rating notes');
      const grip = prop('rating').getByRole('button', { name: 'Move Rating' });
      // The drawer was scrolled to its end: its row's properties brought back into sight, as a reader scrolls up to them.
      await prop('rating').locator('dt').scrollIntoViewIfNeeded();
      const held = await middleOf(grip);
      await ada.mouse.move(held.x, held.y);
      await ada.mouse.down();
      await ada.mouse.move(held.x + 1, held.y + 2);
      await ada.mouse.move(held.x, held.y + 1);
      await framed();
      expect(`nothing moved in the side view while the grip is only pressed, got ${await order()}`, (await order()) === 'rating notes');
      await ada.mouse.up();
      await framed();
      expect(`a press alone moving and saving nothing, got ${await order()} and ${placed.count} saved`, (await order()) === 'rating notes' && placed.count === 0);
      const notes = await prop('notes').locator('dt').boundingBox();
      await ada.mouse.move(held.x, held.y);
      await ada.mouse.down();
      for (let step = 1; step <= 6; step += 1) await ada.mouse.move(held.x, held.y + ((notes.y + notes.height + 6 - held.y) * step) / 6);
      await ada.mouse.up();
      await ada.waitForFunction(() => [...document.querySelectorAll('.linked-row [data-prop]')].map((one) => one.getAttribute('data-prop')).join(' ') === 'notes rating');
      expect(`the order saved once, as it was let go, got ${placed.count}`, placed.count === 1);
      await prop('rating').hover();
      await shot(ada, '1b-moved', width);
      astray = await gripsAstray(list, width, linked);
      expect(`each grip in the side view beside its own line once Rating was put last: ${astray.join('; ')}`, astray.length === 0);
      // ---- set there: the rating chosen, why written, each said once --------------------------------------------------
      const before = (await (await asking('/events/recent?topics=record.updated&limit=1')).json()).last_seq ?? 0;
      await prop('rating').getByRole('button', { name: 'Rating: Empty' }).click();
      await prop('rating').getByRole('option', { name: '4', exact: true }).click();
      await prop('rating').locator('dt').click();
      await prop('rating').locator('.doc-prop-value', { hasText: '4' }).waitFor();
      await prop('notes').getByRole('button', { name: 'Notes: Empty' }).click();
      const typing = prop('notes').locator('.doc-prop-pick :is(input, textarea)');
      await typing.fill('Clear on why the tail sets the pace.');
      await typing.press('Enter');
      await prop('notes').locator('.doc-prop-value', { hasText: 'Clear on why' }).waitFor();
      const now = await (await asking(`/records/${row.id}`)).json();
      expect(`the row to hold both, got ${JSON.stringify(now.data)}`, now.data.rating === '4' && now.data.notes === 'Clear on why the tail sets the pace.');
      for (let tries = 0; (await changes(before)).length < 2 && tries < 50; tries += 1) await new Promise((then) => setTimeout(then, 100));
      const said = await changes(before);
      expect(`each change said once, got ${JSON.stringify(said)}`, said.length === 2 && said.flat().sort().join(' ') === 'notes rating');
      await fills(ada, width);
      await shot(ada, '2-set', width);
      // ---- Properties pressed again: closed, the page right under the head; pressed once more, open ----------------------
      await properties.click();
      await linked.waitFor({ state: 'detached' });
      expect('closed, and kept so', (await properties.getAttribute('aria-expanded')) === 'false' && (await ada.evaluate(() => localStorage.getItem('client.linked.folded'))) === '1');
      await ada.evaluate(() => (document.querySelector('.drawer .drawer-body').scrollTop = 0));
      await headLine(ada, width);
      await properties.click();
      await prop('notes').locator('.doc-prop-value', { hasText: 'Clear on why' }).waitFor();
    } else {
      await prop('notes').locator('.doc-prop-value', { hasText: 'Clear on why' }).waitFor();
      await fills(ada, width);
      await shot(ada, '2-set', width);
      const astray = await gripsAstray(linked.locator('dl'), width, linked);
      expect(`each grip in the side view at 390 beside its own line, with room of its own: ${astray.join('; ')}`, astray.length === 0);
    }
    await close(ada);
    // ---- a link that is no row's: nothing over the page; the private table's row to Ada --------------------------------
    drawer = await beside(ada, 2);
    expect('nothing over a page that is no row, and no Properties', (await drawer.locator('.linked-row').count()) === 0 && (await drawer.getByRole('button', { name: /^Properties/ }).count()) === 0);
    await headLine(ada, width);
    await fills(ada, width);
    await close(ada);
    drawer = await beside(ada, 1);
    await showing(ada, drawer.locator('.linked-row', { hasText: 'Kept plans' }), `the row of the private table over the page, to Ada, at ${width}`);
    await close(ada);
    if (width === 1280) {
      // ---- opened again, its row's read dropped twice as the network changed (card 1248): asked again, and the row comes --
      let dropped = 0;
      const reads = /\/rowed\?url=/;
      await ada.route(reads, (route) => {
        if (dropped >= 2 || !new URL(route.request().url()).searchParams.get('url').endsWith('/secret')) return route.continue();
        dropped += 1;
        return route.abort('internetdisconnected');
      });
      drawer = await beside(ada, 1);
      await showing(ada, drawer.locator('.linked-row', { hasText: 'Kept plans' }), `the row over the page once its read, dropped twice, was asked again, at ${width}`);
      expect(`its read dropped twice before it was answered, got ${dropped}`, dropped === 2);
      await ada.unroute(reads);
      await close(ada);
    }
    // ---- Theo, who may not read the private table, sees nothing of its row ------------------------------------------
    const theo = await signedIn('theo@example.com', width);
    drawer = await beside(theo, 1);
    expect('nothing of a row of a table Theo may not read, and no Properties', (await drawer.locator('.linked-row').count()) === 0 && !(await drawer.innerText()).includes('Kept plans') && (await drawer.getByRole('button', { name: /^Properties/ }).count()) === 0);
    await fills(theo, width);
    await shot(theo, '3-kept', width);
    await close(theo);
    // He sees the row of the articles, which he may read.
    drawer = await beside(theo, 0);
    // Closed in his browser, which has said nothing, until he opens them.
    await drawer.locator('.drawer-head').getByRole('button', { name: 'Properties · 2', exact: true }).click();
    await drawer.locator('.linked-row [data-prop="rating"]').waitFor();
    await close(theo);
    await theo.context().close();
    await ada.context().close();
  }
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log("linkrow: the row a link is over the page beside its note, the drawer's head one line with Properties, Open in browser and », Properties closed at first, opening and closing them and kept after a reload, its rating and why set there and said once, nothing for a link that is no row, nothing of a private row to whoever may not read it, the row read again where its read was dropped twice, the frame filling the drawer, at 1280 and 390");
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  site.close();
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
