// A card added to a board by the board's own action, Add card, at the right
// of the row its views are on (`.view-bar`, `.board-acts`):
//
//   DAEMON=../target/debug/factory node scripts/addcard.mjs [out-dir]
//
// With few views, Add card is at the right of their row and the views at its
// left, on one line; no column has a `+`. With more views than fit beside it,
// the views go under it on a line of their own, as wide as the row, and Add
// card is where it was, to the pixel; the views' tabs scroll sideways there,
// by a wheel and by a trackpad, with the button that adds a view in sight at
// their end, and the view being looked at is kept in sight there: when the
// board opens, when another is chosen and when one is added (gliding there,
// at once where less motion is asked for), with nothing but the row moving.
// On a phone's width the views are under it however few they are.
// A picture of the head is taken each way (`addcard-few.png`,
// `addcard-many.png`), and of the form filled in (`addcard-form.png`). Pressed, it opens a new card's form in the drawer,
// standing in the board's first column with its title having the keyboard;
// filled in and put in another column, Add puts the card at the foot of that
// column with what was written, drawn from what adding answered before the
// board is read again, and the drawer away; moved from a terminal, it then
// slides as any card does. Added to Ready on a board whose stand-in fleet
// takes a card on to Doing the moment it is added, it is drawn in Ready and
// slides on, never appearing in Doing. The Details' Add a card opens the same
// form, and Cancel adds nothing. Somebody who may not change a card is offered no Add
// card. Plainly, and with `LOOK="size=largest density=compact"`.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { detailLine } from './gear.mjs';
import { sized } from './looked.ts';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'addcard-data');
const home = join(out, 'addcard-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  // A board and nothing that works its cards.
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  for (const title of ['Sweep the yard', 'Mend the gate']) await cli('board', 'add', 'shop', title, '--status', 'backlog');
  for (const title of ['Paint the fence', 'Count the till']) await cli('board', 'add', 'shop', title, '--status', 'review');
  // A second board, left with the one view, for a phone's width.
  await cli('project', 'create', '--bare', 'Depot');
  await cli('apply', 'std/board', '--project', 'depot');
  await cli('board', 'add', 'depot', 'Stack the crates', '--status', 'backlog');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** A page signed in as Ada, holding `holds` where it is said, on `project`'s board, `width` wide. */
  const signedIn = async ({ holds = null, project = 'shop', width = sized(1440) } = {}) => {
    const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    if (holds) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = holds;
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.evaluate((project) => (location.hash = `#/board/${project}`), project);
    await page.locator('.board [data-card]').first().waitFor();
    return page;
  };
  const page = await signedIn();

  const round = (box) => box && { x: Math.round(box.x), y: Math.round(box.y), width: Math.round(box.width), height: Math.round(box.height) };
  /** What the head of the board on `page` is made of: its row, the views, Add card and the button that adds a view. */
  const headOf = (page) => {
    const head = page.locator('.view-head');
    const bar = head.locator('.view-bar');
    const parts = { head, bar, act: head.locator('.board-acts').getByRole('button', { name: 'Add card', exact: true }), tabs: bar.locator('.view-tabs'), list: bar.locator('.view-tabs-list'), addView: bar.getByRole('button', { name: 'Add a view', exact: true }) };
    const boxes = async () => ({ bar: round(await parts.bar.boundingBox()), tabs: round(await parts.tabs.boundingBox()), act: round(await parts.act.boundingBox()), addView: round(await parts.addView.boundingBox()) });
    return { ...parts, boxes };
  };
  const { head, act, list, addView, boxes } = headOf(page);
  const said = (all) => JSON.stringify(all);
  const same = (one, other) => Math.abs(one.x - other.x) <= 1 && Math.abs(one.y - other.y) <= 1 && Math.abs(one.width - other.width) <= 1;
  const right = (box) => box.x + box.width;
  const bottom = (box) => box.y + box.height;
  /** The head, and the top of the board under it, as a picture. */
  const pictured = async (name) => {
    const at = await head.boundingBox();
    await page.screenshot({ path: `${out}/${name}`, clip: { x: at.x, y: at.y, width: at.width, height: Math.min(at.height + 160, 900 - at.y) } });
  };

  // ---- few views: Add card on their line, at its right ----------------------------------
  const plusses = () =>
    page.locator('.board .column-head button').evaluateAll((all) => all.filter((one) => /^Add a card/.test(one.getAttribute('aria-label') ?? '') || one.textContent.trim() === '+').length);
  expect(`no column of the board to have a + that adds a card, got ${await plusses()}`, (await plusses()) === 0);
  const few = await boxes();
  expect(`Add card to be at the right of the views' row and the views at its left: ${said(few)}`, Math.abs(right(few.bar) - right(few.act)) <= 1 && Math.abs(few.tabs.x - few.bar.x) <= 1 && few.act.x >= right(few.tabs));
  expect(`Add card to be on the views' line while they fit beside it: ${said(few)}`, few.act.y < bottom(few.tabs) && few.tabs.y < bottom(few.act));
  await pictured('addcard-few.png');

  // ---- many views: they go under it, and it stays where it was --------------------------
  const ways = ['Table', 'List', 'Gallery', 'Calendar'];
  for (let n = 0; n < 20; n += 1) {
    const had = await list.getByRole('tab').count();
    await addView.click();
    await page.getByRole('menu').getByRole('menuitem', { name: new RegExp(`^${ways[n % ways.length]}`) }).click();
    await page.waitForFunction((had) => document.querySelectorAll('.view-head .view-tabs-list [role="tab"]').length > had, had);
  }
  // The view just added, which is then looked at, is in sight in the row, at its end.
  const inSight = () =>
    page.waitForFunction(() => {
      const row = document.querySelector('.view-head .view-tabs-list');
      const [tab, frame] = [row.querySelector('[aria-selected="true"]').getBoundingClientRect(), row.getBoundingClientRect()];
      return tab.left >= frame.left - 1 && tab.right <= frame.right + 1;
    });
  await inSight();
  expect('the view just added to be the one looked at', (await list.getByRole('tab').last().getAttribute('aria-selected')) === 'true');
  const many = await boxes();
  const scrolls = await list.evaluate((one) => ({ wide: one.scrollWidth, shown: one.clientWidth }));
  expect(`the views not to fit on the row with ${await list.getByRole('tab').count()} of them: ${said(scrolls)}`, scrolls.wide > scrolls.shown);
  expect(`with more views than fit, the views to be under Add card, as wide as the row: ${said(many)}`, many.tabs.y >= bottom(many.act) - 1 && Math.abs(many.tabs.x - many.bar.x) <= 1 && right(many.tabs) <= right(many.bar) + 1);
  expect(`Add card not to move as the views go under it: ${said(few.act)} then ${said(many.act)}`, same(few.act, many.act));
  expect(`the button that adds a view to be in sight at the end of the views, in the row: ${said(many)}`, many.addView.x >= many.bar.x && right(many.addView) <= right(many.bar) + 1 && right(many.addView) <= sized(1440));
  // The tabs scroll sideways where they are: by a wheel, and by a trackpad's sideways stroke.
  const listAt = await list.boundingBox();
  await page.mouse.move(listAt.x + listAt.width / 2, listAt.y + listAt.height / 2);
  for (const [dx, dy, how] of [[0, 400, 'a wheel'], [400, 0, 'a trackpad']]) {
    await list.evaluate((one) => (one.scrollLeft = 0));
    await page.mouse.wheel(dx, dy);
    await page.waitForFunction(() => document.querySelector('.view-head .view-tabs-list').scrollLeft > 0, null, { timeout: 5000 }).catch(() => undefined);
    const left = await list.evaluate((one) => one.scrollLeft);
    expect(`the views' tabs to scroll sideways by ${how}, got ${left}`, left > 0);
  }
  await list.evaluate((one) => (one.scrollLeft = 0));
  expect(`the tabs to scroll by touch too: overflow-x ${await list.evaluate((one) => getComputedStyle(one).overflowX)}`, ['auto', 'scroll'].includes(await list.evaluate((one) => getComputedStyle(one).overflowX)));
  await pictured('addcard-many.png');

  // ---- the view being looked at is kept in sight in the row ---------------------------------
  // Each place the row is at, frame by frame, from now until the chosen view's tab is whole in it and the row has held
  // still for three frames; and where everything that holds the row, and the page, is scrolled meanwhile. Where a tab
  // is to be pressed (`press`, its place among the tabs, from the end where it is less than nought), it is pressed here,
  // as the following begins, and the row is at rest only once that tab is the one chosen: pressed by a call of its own
  // after the following began, a busy machine drew three still frames of the tab chosen before, in sight at the row's
  // start, between the two, and the following ended there before the press was made.
  const followRow = (press = null) =>
    page.evaluate((press) => {
      const row = document.querySelector('.view-head .view-tabs-list');
      const holders = () => {
        const all = [document.scrollingElement.scrollLeft, document.scrollingElement.scrollTop];
        for (let at = row.parentElement; at; at = at.parentElement) all.push(at.scrollLeft, at.scrollTop);
        return all.join(',');
      };
      window.row = { at: [row.scrollLeft], held: holders(), moved: false, done: false, gap: 0 };
      let still = 0;
      let drawn = performance.now();
      const step = () => {
        // The longest wait between two frames: a glide is seen only in the frames that are drawn.
        const time = performance.now();
        window.row.gap = Math.max(window.row.gap, time - drawn);
        drawn = time;
        const now = row.scrollLeft;
        if (now === window.row.at.at(-1)) still += 1;
        else [still, window.row.at] = [0, [...window.row.at, now]];
        if (holders() !== window.row.held) window.row.moved = true;
        const chosen = row.querySelector('[aria-selected="true"]');
        const [tab, frame] = [chosen.getBoundingClientRect(), row.getBoundingClientRect()];
        if ((pressed === null || chosen === pressed) && tab.left >= frame.left - 1 && tab.right <= frame.right + 1 && still >= 3) window.row.done = true;
        else requestAnimationFrame(step);
      };
      const tabs = [...row.querySelectorAll('[role="tab"]')];
      const pressed = press === null ? null : tabs.at(press);
      // Pressed where it is, out of sight: a press by the page's own means would bring it into sight first.
      pressed?.click();
      requestAnimationFrame(step);
    }, press);
  const rowFollowed = async (what) => {
    const done = await page.waitForFunction(() => window.row.done, null, { timeout: 10000 }).then(() => true, () => false);
    const row = await page.evaluate(() => window.row);
    const sizes = await list.evaluate((one) => ({ left: one.scrollLeft, wide: one.scrollWidth, shown: one.clientWidth }));
    if (!done) throw new Error(`expected the row to come to rest with the chosen view in sight ${what}, got ${said(row)} with ${said(await chosenInRow())}, ${said(sizes)}, ${await list.locator('[aria-selected="true"]').textContent()} chosen`);
    return row;
  };
  const chosenInRow = async () => {
    const [tab, row] = [round(await list.locator('[aria-selected="true"]').boundingBox()), round(await list.boundingBox())];
    return { tab, row, whole: tab.x >= row.x - 1 && right(tab) <= right(row) + 1 };
  };
  // Chosen while the row is moved back to its start: the row glides on to it, and nothing else moves.
  const choose = async (nth, what) => {
    await list.evaluate((one) => (one.scrollLeft = 0));
    await followRow(nth);
    return rowFollowed(what);
  };
  // The first looked at, the row at its start; then the last chosen.
  await list.getByRole('tab').first().evaluate((one) => one.click());
  await page.waitForFunction(() => document.querySelector('.view-head .view-tabs-list [role="tab"]').getAttribute('aria-selected') === 'true');
  const glided = await choose(-1, 'gliding');
  // Seen on its way where frames came often enough to see it: a machine that drew none for a quarter of a second, about
  // as long as the browser's glide over a row takes, shows it begun and over, and nothing between (once in 30 runs, five
  // at once on two processors beside a build).
  const seenOnItsWay = glided.at.length >= 3 || (glided.at.length === 2 && glided.gap > 250);
  expect(`the last view, chosen while out of sight, to be brought into sight by gliding there, the page not moving: ${said(glided)}`, seenOnItsWay && glided.at[0] === 0 && !glided.moved && (await chosenInRow()).whole);
  // Where less motion is asked for, at once.
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await list.getByRole('tab').first().evaluate((one) => one.click());
  await page.waitForFunction(() => document.querySelector('.view-head .view-tabs-list [role="tab"]').getAttribute('aria-selected') === 'true');
  const atOnce = await choose(-1, 'at once');
  // At once, never part of the way: where less motion is asked for, every change of style is made over 0.01ms
  // (`style.css`), so the tab chosen is drawn bolder a frame after it was measured, and the row is put a few pixels on
  // then, with nothing in between.
  const settled = atOnce.at.at(-1);
  expect(`where less motion is asked for, the chosen view to be brought into sight at once: ${said(atOnce)}`, atOnce.at[0] === 0 && settled > 100 && atOnce.at.slice(1).every((one) => Math.abs(one - settled) <= 8) && !atOnce.moved);
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  // One more view added, which is then looked at, at the very end.
  const tabsHad = await list.getByRole('tab').count();
  await list.evaluate((one) => (one.scrollLeft = 0));
  await followRow();
  await addView.click();
  await page.getByRole('menu').getByRole('menuitem', { name: /^Table/ }).click();
  await page.waitForFunction((had) => document.querySelectorAll('.view-head .view-tabs-list [role="tab"]').length > had, tabsHad);
  const addedTo = await rowFollowed('as a view is added');
  expect(`a view added past the end, and looked at, to be brought into sight, the page not moving: ${said(addedTo)} ${said(await chosenInRow())}`, (await list.getByRole('tab').last().getAttribute('aria-selected')) === 'true' && !addedTo.moved && (await chosenInRow()).whole);
  // A board opened at a view far along its row has it in sight.
  await page.reload();
  await list.locator('[aria-selected="true"]').waitFor();
  await inSight();
  expect(`the board opened at its last view to have it in sight: ${said(await chosenInRow())}`, (await list.getByRole('tab').last().getAttribute('aria-selected')) === 'true' && (await chosenInRow()).whole && (await page.evaluate(() => document.scrollingElement.scrollTop + document.scrollingElement.scrollLeft)) === 0);

  await list.getByRole('tab', { name: 'Board', exact: true }).click();
  await page.locator('.board [data-card]').first().waitFor();

  // ---- the drawer: a card added to the column chosen, at its foot ------------------------
  const drawer = drawerAtRest(page);
  const form = drawer.getByRole('form', { name: 'New card', exact: true });
  const title = form.getByLabel('Title', { exact: true });
  const column = (name) => page.locator(`.board > .column[data-column="${name}"]`);
  const firstColumn = await page.locator('.board > .column').first().getAttribute('data-column');
  await act.click();
  await title.waitFor();
  expect(`the new card's form to stand in the board's first column, ${firstColumn}; got ${await form.getByRole('combobox', { name: /^Column/ }).inputValue()}`, (await form.getByRole('combobox', { name: /^Column/ }).inputValue()) === firstColumn);
  expect('the title of a new card to have the keyboard', await title.evaluate((one) => one === document.activeElement));
  // A card's details have room for a description as it is usually written, and its inputs stand a little apart.
  const room = await form.evaluate((one) => {
    // The box written in, under the tools along its top (`writebox.tsx`).
    const details = one.querySelector('.card-details .write-box-host');
    const line = Number.parseFloat(getComputedStyle(details).lineHeight) || 18;
    const boxes = [...one.querySelectorAll('.card-fields > label, .card-fields > .field-many, .card-fields > .write-field')].map((el) => el.getBoundingClientRect());
    const gaps = boxes.slice(1).map((box, at) => box.top - boxes[at].bottom);
    return { lines: details.getBoundingClientRect().height / line, gap: gaps.length > 3 ? Math.min(...gaps) : -1 };
  });
  expect(`a card's details at least 18 lines tall as the form opens, got ${room.lines.toFixed(1)}`, room.lines >= 18);
  expect(`a card's inputs at least 18 px apart, got ${room.gap}`, room.gap >= 18);
  await title.fill('Oil the hinges');
  await form.getByLabel('Details', { exact: true }).fill('Both of them, and the shed door.');
  await form.getByRole('combobox', { name: /^Column/ }).selectOption('review');
  const labels = form.getByRole('combobox', { name: 'Labels' });
  await labels.fill('yard');
  await page.getByRole('option', { name: /yard/ }).first().waitFor();
  await labels.press('Enter');
  await form.locator('.field-many .tag', { hasText: 'yard' }).first().waitFor();
  await page.screenshot({ path: `${out}/addcard-form.png` });
  // The board is not read again until the card is drawn: what adding answered is what draws it.
  let release;
  const held = new Promise((go) => (release = go));
  await page.route(`**/api/board/shop`, async (route) => {
    if (route.request().method() !== 'GET') return route.fallback();
    await held;
    await route.fallback();
  });
  await form.getByRole('button', { name: 'Add', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  const added = column('review').locator('[data-card]').last();
  await added.filter({ hasText: 'Oil the hinges' }).waitFor();
  const id = await added.getAttribute('data-card');
  release();
  await page.unroute(`**/api/board/shop`);
  expect(`the card to be at the foot of review after its two, got ${await column('review').locator('.card-name').allTextContents()}`, (await column('review').locator('.card-name').allTextContents()).join(' | ') === 'Paint the fence | Count the till | Oil the hinges');
  const { stdout: shown } = await cli('record', 'show', id);
  expect(`the card to hold what was written, got ${shown}`, /status: review/.test(shown) && /labels: yard/.test(shown) && /Both of them, and the shed door\./.test(shown));

  // Moved from a terminal, it slides to its new column as any card does.
  await page.evaluate(() => {
    window.slides = [];
    new MutationObserver(() => {
      for (const one of document.getAnimations()) {
        if (one.animationName !== 'card-slid') continue;
        const of = one.effect.target.dataset.slides ?? one.effect.target.dataset.of;
        if (!window.slides.includes(of)) window.slides.push(of);
      }
    }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['class', 'style'] });
  });
  await page.mouse.move(2, 2);
  await cli('board', 'move', id, 'done');
  await column('done').locator(`[data-card="${id}"]`).waitFor();
  await page.waitForFunction(() => !document.querySelector('.card-flying, .card-sliding, .card-landing'));
  expect(`the card added to slide to done as it was moved there, got ${await page.evaluate(() => window.slides)}`, (await page.evaluate(() => window.slides)).includes(id));
  await page.screenshot({ path: `${out}/addcard-added.png` });

  // The line of the board's Details opens the same form; Cancel adds nothing.
  const had = await page.locator('.board [data-card]').count();
  await detailLine(page, /^Add a card/);
  await title.waitFor();
  expect('the Details to open the same form, in the first column', (await form.getByRole('combobox', { name: /^Column/ }).inputValue()) === firstColumn && (await title.inputValue()) === '');
  await title.fill('Never added');
  await form.getByRole('button', { name: 'Cancel', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  expect(`Cancel to add nothing: ${had} cards before it, ${await page.locator('.board [data-card]').count()} after`, (await page.locator('.board [data-card]').count()) === had);

  // ---- added where the fleet takes it on at once: seen there, then on its way -------------
  // A stand-in for a fleet that takes a card on to Doing the moment it is added to Ready.
  await loaded(
    cli,
    home,
    blueprint({
      name: 'taker',
      description: 'Takes a card on to doing the moment it is added to ready.',
      holds: ['projects', 'board'],
      on: {
        added: {
          hears: { on: 'board.item.created' },
          steps: [{ key: 'take', do: 'board.move', when: ({ heard }) => heard.data.status === 'ready', with: ({ heard }) => ({ id: heard.data.id, to: 'doing' }) }],
        },
      },
    }),
  );
  await cli('apply', 'taker', '--project', 'shop');
  await page.evaluate(() => (window.slides = []));
  await act.click();
  await title.waitFor();
  await title.fill('Fetch the ladder');
  await form.getByRole('combobox', { name: /^Column/ }).selectOption('ready');
  await form.getByRole('button', { name: 'Add', exact: true }).click();
  const fetched = column('doing').locator('.card', { hasText: 'Fetch the ladder' });
  await fetched.waitFor();
  await page.waitForFunction(() => !document.querySelector('.card-flying, .card-sliding, .card-landing'));
  // A card drawn first where it was taken to would have had no box before it, and nothing to slide from.
  const fetchedId = await fetched.getAttribute('data-card');
  expect(`a card added to Ready and taken on at once to be drawn in Ready and slide on to Doing, got ${await page.evaluate(() => window.slides)}`, (await page.evaluate(() => window.slides)).includes(fetchedId));
  expect('it to be at the foot of Doing', (await column('doing').locator('[data-card]').last().getAttribute('data-card')) === fetchedId);

  // ---- a phone's width: Add card at the top right, the views under it however few they are ----
  for (const [project, how] of [['depot', 'with the one view'], ['shop', 'with many views']]) {
    const small = await signedIn({ project, width: 390 });
    const at = headOf(small);
    await at.act.waitFor();
    const phone = await at.boxes();
    expect(`on a phone ${how}, Add card to be at the right of the row with the views under it: ${said(phone)}`, Math.abs(right(phone.bar) - right(phone.act)) <= 1 && phone.tabs.y >= bottom(phone.act) - 1 && right(phone.act) <= 390 && right(phone.addView) <= 390);
    await small.screenshot({ path: `${out}/addcard-phone-${project}.png` });
    await small.context().close();
  }

  // ---- somebody who may not change a card is offered none to add --------------------------
  const reader = await signedIn({ holds: ['projects:read', 'records:read', 'board:read', 'channels', 'search', 'blueprints:read', 'fleet:read', 'agents:read'] });
  await reader.locator('.view-head .view-bar .view-tabs').waitFor();
  // The view's search, Filter and Sort are everybody's, under its tabs (`views/viewfind.tsx`); Add card is only for whoever may change a card.
  await reader.locator('.view-head .view-tools').getByRole('button', { name: 'Search cards' }).waitFor();
  expect('somebody who may not change a card to be offered no Add card', (await reader.locator('.view-head .board-acts').getByRole('button', { name: /Add card/ }).count()) === 0);
  await reader.context().close();

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
