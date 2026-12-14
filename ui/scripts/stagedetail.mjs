// What a stage of a card's path opens, in its Stages tab (card 1294).
//
//   DAEMON=../target/debug/factory node scripts/stagedetail.mjs [out-dir]
//
// The shop's board is Backlog, Doing and Done, its fleet's one stage taking cards from Backlog and working them on to
// Done with a stand-in worker that says what its turn took. Ada adds a card; it is worked and done; she says something
// on it there and sends it back to Backlog with a long reason, as a gate that hands work off does; it is taken and
// worked again (for less) and done. In its Stages tab every node of its path is a tab of one list, none with a tooltip of
// its own: pressed, the stage opens what happened there under the drawing (in place on a phone): when it came and
// left and how long, who brought it there and the note given, how it left with the whole reason it was sent back and
// its round, the turns taken there with what each cost and what they came to (a turn opening its log, the round
// opening that round of what it cost), and the comments and history lines of that stretch, each opening where it is
// in Comments or History, marked. The arrow keys move between the stages, Home and End to the first and last, Enter
// and Space open one, Escape closes it. Under the path its Times draws a bar for each column, as long as the time in
// it against the longest. Nothing of it lies over anything else, past the drawer's sides or scrolls sideways at
// 1280, 900 and a phone's 390, in the dark theme and the light. `mw board path` says the whole reason and the turns.
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 1294) what a stage of a card's path opens, in its Stages tab: a card worked from Backlog to Done by a
// stand-in worker that says what its turn took, said something on in Done and sent back to Backlog with a reason
// longer than a line, worked again and done; every node a tab of one list (vertical, one reached by Tab) with no
// tooltip of its own; Done pressed opens under the drawing when it came and left and how long, the whole reason it
// was sent back with round 1, what was said there, and its line marked in History; the first Doing who brought it
// there, its turn with its tokens and cost, what its turns came to, Round 1 of what it cost marked, and the turn's
// log; by the keyboard the arrows, Home and End moving without opening, Enter and Space opening, Escape closing with
// the keyboard left on the stage; what was said opened marked in Comments; Times drawn with a bar for each column,
// the longest the whole track; nothing of what a stage opens over the drawing, past the drawer or scrolled sideways
// at 1280 and 900 (under the drawing) and 390 (in place under the stage pressed, over the next), in the dark theme
// and the light; `mw board path` saying the whole reason and each stay's turns. `SHOTS=before ONLY_SHOTS=1` takes the
// pictures of the path at each width and theme and holds nothing, for the code before (`stagedetail-*.png`).
import { execFile, spawn } from 'node:child_process';
import { chmod, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'stagedetail-data');
const home = join(out, 'stagedetail-home');
/** What the pictures are called, so that a run on the code before keeps its own beside those after. */
const shot = (name) => join(out, `stagedetail-${process.env.SHOTS ?? 'after'}-${name}.png`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };

/** The reason it is sent back with: longer than any line of the drawer, as a gate's are. */
const REASON =
  'Sent back by the hand-off gate: the build failed on an empty cart, where the total reads NaN instead of 0.00. ' +
  'Fix the sum so that an empty cart totals nought, add a test for it, and run the whole suite again before handing it on.';
const said = (text, [read, wrote, cost]) => `printf '%s\\n' '${JSON.stringify({ text, cost, in: read, out: wrote })}'`;
const worked = join(home, 'worked');
const maker = join(home, 'maker.sh');
await writeFile(
  maker,
  `#!/bin/sh
cat >/dev/null
echo changed >> CHANGES.md
if [ -e '${worked}' ]; then ${said('I fixed the sum.', [600, 100, 0.12])}; exit 0; fi
touch '${worked}'
${said('I changed a file.', [1000, 200, 0.25])}
`,
);
await chmod(maker, 0o755);
const PACKAGE = (name, program) => `extension: ${name}
title: ${name}
description: A stand-in that says what its turn took.
agent:
  program: ${program}
  input: \${ turn.prompt }
  output:
    - when: \${ event.text != null }
      reply: \${ event.text }
      cost_usd: \${ event.cost }
      input_tokens: \${ event.in ?? 0 }
      output_tokens: \${ event.out ?? 0 }
`;

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const path = async () => JSON.parse((await cli('api', 'GET', '/api/board/items/shop-1/path')).stdout);
/** Waits, by what the daemon says, until the card is in `column` for the `nth` time. */
const reached = async (column, nth) => {
  for (let tries = 0; tries < 600; tries += 1) {
    const past = (await path()).past;
    if (past.filter((stay) => stay.column === column).length >= nth && past.at(-1).column === column) return;
    await new Promise((later) => setTimeout(later, 100));
  }
  throw new Error(`expected shop-1 to come to ${column} a ${nth}th time, but it has been:\n${(await cli('board', 'path', 'shop-1')).stdout}${process.env.EVENTS ? (await cli('events', '--limit', '60')).stdout : ''}`);
};

/** Thrown where only the pictures were asked for, once they are taken. */
const ONLY_SHOTS = new Error('only the pictures were asked for');
let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await mkdir(join(home, 'maker'), { recursive: true });
  await writeFile(join(home, 'maker', 'extension.yaml'), PACKAGE('maker', maker));
  await cli('package', 'add', join(home, 'maker'));
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop', '--param', 'columns=["backlog","doing","done"]');
  await cli('fleet', 'init', 'shop');
  await cli('apply', 'fleet', '--project', 'shop');
  await cli('record', 'set', 'shop-agents-2', 'adapter=maker');
  // One stage: cards in Backlog are taken, worked in Doing, and go on to Done.
  const stages = JSON.parse((await cli('record', 'list', 'shop', 'stages', '--json')).stdout);
  const rows = stages.records ?? stages;
  const work = rows.find((row) => row.data?.does === 'work');
  for (const row of rows.filter((one) => one !== work)) await cli('record', 'remove', row.id);
  await cli('record', 'set', work.id, 'column=backlog', 'pass=done');
  await cli('board', 'add', 'shop', 'Add a cart', '--body', 'Customers need one.');
  await reached('done', 1);
  await cli('record', 'comment', 'shop-1', 'Mind the empty cart.');
  await cli('board', 'move', 'shop-1', 'backlog', '--note', REASON);
  await reached('done', 2);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  /** Once what moves on the page as a tab or a stage is chosen has come to rest: no animation that ends is running. */
  const still = (on) =>
    on.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running' || one.effect?.getTiming().iterations === Infinity), null, { timeout: 5000 });
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const signedIn = async (how, scheme = process.env.SCHEME ?? 'dark', wide = 0) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    // A drawer dragged wider, as this browser keeps it.
    if (wide) await context.addInitScript((width) => localStorage.setItem('client.drawer.width', String(width)), wide);
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  /** The card's Stages tab in its drawer, from the board, once its path is drawn whole. */
  const stagesOf = async (on, touch = false) => {
    const press = (locator) => (touch ? locator.tap() : locator.click());
    if (touch) await press(on.getByRole('button', { name: 'Expand the side panel', exact: true }));
    await sideSettled(on);
    const resources = on.getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await press(resources);
    await unfoldAll(on);
    await press(on.locator('.nav [data-project="shop"]').getByText('Board', { exact: true }));
    const card = on.locator('.column[data-column="done"] .card', { hasText: 'Add a cart' });
    await card.waitFor({ timeout: 30000 });
    await press(card);
    const drawer = drawerAtRest(on);
    await press(drawer.locator('[role="tab"][data-tab="@process"]'));
    await drawer.locator('.path-node[data-node="stay-5"][data-tense="now"]').waitFor({ timeout: 20000 });
    await drawer.locator('[role="tabpanel"][aria-label="Details"]').waitFor({ state: 'hidden' });
    await still(on);
    return drawer;
  };
  const detail = (drawer) => drawer.locator('.stage-detail');
  const shoot = async (on, name) => {
    await still(on);
    await on.screenshot({ path: shot(name) });
  };

  const page = await signedIn({ viewport: { width: 1280, height: 900 } });
  const drawer = await stagesOf(page);
  const titles = await drawer.locator('.card-path-drawn .path-node').evaluateAll((all) => all.filter((one) => one.dataset.tense !== 'ahead').map((one) => one.querySelector('.path-title')?.textContent));
  expect(`its path Backlog, Doing, Done, Backlog, Doing, Done, got ${titles}`, titles.join() === 'Backlog,Doing,Done,Backlog,Doing,Done');
  await shoot(page, '1-path');
  if (process.env.ONLY_SHOTS) {
    // The pictures only, at every width and in both themes, for the code before beside after; nothing held.
    await page.setViewportSize({ width: 900, height: 900 });
    await shoot(page, '1-path-900');
    const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
    await stagesOf(phone, true);
    await shoot(phone, '1-path-phone');
    const light = await signedIn({ viewport: { width: 1280, height: 900 } }, 'light');
    const lit = await stagesOf(light);
    await lit.locator('.card-times').scrollIntoViewIfNeeded();
    await shoot(light, '1-path-light');
    await browser.close();
    throw ONLY_SHOTS;
  }

  // ── Every stage a tab of one list, and no tooltip of its own ──
  expect('no node with a tooltip of its own', (await drawer.locator('.card-path-drawn .path-node title').count()) === 0);
  const list = drawer.locator('.card-path-drawn [role="tablist"]');
  expect('the stages one list of tabs', (await list.count()) === 1 && (await list.getAttribute('aria-orientation')) === 'vertical');
  const tabs = list.locator('[role="tab"]');
  expect(`a tab for each stage, got ${await tabs.count()}`, (await tabs.count()) >= 6);
  const focusable = await tabs.evaluateAll((all) => all.filter((one) => one.getAttribute('tabindex') === '0').length);
  expect(`one stage reached by Tab, got ${focusable}`, focusable === 1);

  // ── The Done it was sent back from: the whole reason, its round, and the line that says so ──
  const sent = drawer.locator('.path-node[data-node="stay-2"]');
  await sent.click();
  await detail(drawer).waitFor({ timeout: 5000 });
  expect('the stage pressed chosen', (await sent.getAttribute('aria-selected')) === 'true');
  const sentSays = await detail(drawer).innerText();
  expect(`its heading, got ${sentSays}`, sentSays.startsWith('Done'));
  expect(`the whole reason it was sent back, got ${sentSays}`, sentSays.replace(/\s+/g, ' ').includes(REASON));
  // Its round as the daemon numbers its stays (the round its sending back began).
  const sentRound = (await path()).past[2].round;
  expect(`that it was sent back, and its round ${sentRound}, got ${sentSays}`, /Sent back/.test(sentSays) && sentRound > 0 && new RegExp(`Round\\s+${sentRound}\\b`).test(sentSays));
  expect(`what was said there before it was sent back, got ${sentSays}`, sentSays.includes('Mind the empty cart.'));
  expect(`when it came and left and how long, got ${sentSays}`, /Came/.test(sentSays) && /Left/.test(sentSays) && /For/.test(sentSays));
  await shoot(page, '2-sent-back');
  // Its line in History, marked.
  await detail(drawer).getByRole('button', { name: 'See it in History' }).first().click();
  const marked = drawer.locator('[role="tabpanel"][aria-label="History"] li.journey-at');
  await marked.waitFor({ timeout: 5000 });
  expect(`the line it was sent back by marked in History, got ${await marked.innerText()}`, (await marked.innerText()).includes('moved it from done to backlog'));
  await drawer.locator('[role="tab"][data-tab="@process"]').click();

  // ── The Doing it was worked in first: its turn with what it cost, its log, its round ──
  await drawer.locator('.path-node[data-node="stay-1"]').click();
  await detail(drawer).waitFor({ timeout: 5000 });
  const doingSays = await detail(drawer).innerText();
  expect(`who brought it there, got ${doingSays}`, doingSays.includes('Moved here by'));
  expect(`its turn with what it cost, got ${doingSays}`, doingSays.includes('shop-worker-1 worked') && doingSays.includes('$0.25') && doingSays.includes('1.2k tokens'));
  expect(`what its turns came to, got ${doingSays}`, /1 turn/.test(doingSays));
  const turn = detail(drawer).locator('.stage-turn');
  expect('one turn there', (await turn.count()) === 1);
  await shoot(page, '3-turns');
  await detail(drawer).getByRole('button', { name: 'Round 1 of what it cost' }).click();
  const round = drawer.locator('.cost-round.cost-round-at');
  await round.waitFor({ timeout: 5000 });
  expect(`round 1 marked, got ${await round.getAttribute('data-round')}`, (await round.getAttribute('data-round')) === '1');
  await drawer.locator('.path-node[data-node="stay-1"]').scrollIntoViewIfNeeded();
  await turn.getByRole('button', { name: 'Its log' }).click();
  await page.locator('.turn-log').waitFor({ timeout: 5000 });
  await page.keyboard.press('Escape');

  // ── By the keyboard: arrows move, Enter and Space open, Escape closes ──
  const back = await stagesOf(page);
  await back.locator('.path-node[data-node="stay-0"]').focus();
  await page.keyboard.press('ArrowDown');
  expect('ArrowDown to the next stage', await back.locator('.path-node[data-node="stay-1"]').evaluate((one) => one === document.activeElement));
  await page.keyboard.press('End');
  const last = await page.evaluate(() => document.activeElement?.getAttribute('data-node'));
  expect(`End to the last stage, got ${last}`, last !== 'stay-1' && last !== null);
  await page.keyboard.press('Home');
  expect('Home to the first', await back.locator('.path-node[data-node="stay-0"]').evaluate((one) => one === document.activeElement));
  expect('nothing opened by moving', (await detail(back).count()) === 0);
  await page.keyboard.press('Enter');
  await detail(back).waitFor({ timeout: 5000 });
  const backlogSays = await detail(back).innerText();
  expect(`Backlog's, who added it, got ${backlogSays}`, backlogSays.startsWith('Backlog') && backlogSays.includes('Added here by Ada'));
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press(' ');
  await back.locator('.stage-detail[data-node="stay-2"]').waitFor({ timeout: 5000 });
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('Enter');
  await back.locator('.stage-detail[data-node="stay-1"]').waitFor({ timeout: 5000 });
  await page.keyboard.press('Escape');
  await back.locator('.stage-detail').waitFor({ state: 'detached', timeout: 5000 });
  expect('Escape leaves the keyboard on the stage', await back.locator('.path-node[data-node="stay-1"]').evaluate((one) => one === document.activeElement));
  // What was said in Done before it was sent back, opened where it is in Comments.
  await back.locator('.path-node[data-node="stay-2"]').click();
  expect(`what was said there, got ${await detail(back).innerText()}`, (await detail(back).innerText()).includes('Mind the empty cart.'));
  await detail(back).locator('.stage-line', { hasText: 'Mind the empty cart.' }).getByRole('button', { name: 'See it in Comments' }).click();
  const comment = back.locator('[role="tabpanel"][aria-label="Comments"] li.journey-at');
  await comment.waitFor({ timeout: 5000 });
  expect(`the comment marked, got ${await comment.innerText()}`, (await comment.innerText()).includes('Mind the empty cart.'));
  await back.locator('[role="tab"][data-tab="@process"]').click();

  // ── Times: a bar for each column ──
  await back.locator('.card-times-columns tr').first().waitFor({ timeout: 10000 });
  const bars = await back.locator('.card-times-columns tr').evaluateAll((all) =>
    all.map((row) => ({ column: row.getAttribute('data-column'), width: row.querySelector('.card-times-bar')?.getBoundingClientRect().width ?? 0, track: row.querySelector('.card-times-track')?.getBoundingClientRect().width ?? 0 })),
  );
  expect(`a bar for each column it was in, got ${JSON.stringify(bars)}`, bars.length === 3 && bars.every((one) => one.width >= 2 && one.width <= one.track + 0.5));
  const longest = bars.reduce((most, one) => Math.max(most, one.width), 0);
  expect(`the longest bar the whole track, got ${JSON.stringify(bars)}`, bars.some((one) => one.width === longest && Math.abs(one.width - one.track) < 1));

  // ── Nothing over anything else, nor past the drawer ──
  const laid = async (on, what) => {
    const wrong = await on.evaluate(() => {
      const said = [];
      const svg = document.querySelector('.drawer .card-path-drawn');
      const open = document.querySelector('.drawer .stage-detail');
      if (!svg || !open) return ['no path or no stage open'];
      const panel = svg.closest('.drawer').getBoundingClientRect();
      const box = open.getBoundingClientRect();
      if (box.left < panel.left - 0.5 || box.right > panel.right + 0.5) said.push(`the stage's detail runs ${Math.max(panel.left - box.left, box.right - panel.right)}px past the drawer`);
      for (const one of open.querySelectorAll('*')) {
        if (one.scrollWidth > one.clientWidth + 1 && getComputedStyle(one).overflowX === 'visible' && one.clientWidth > 0 && !['svg', 'path'].includes(one.tagName)) said.push(`${one.className || one.tagName} is cut at its side`);
      }
      for (const node of svg.querySelectorAll('.path-node rect')) {
        const at = node.getBoundingClientRect();
        if (Math.min(at.right, box.right) - Math.max(at.left, box.left) > 1 && Math.min(at.bottom, box.bottom) - Math.max(at.top, box.top) > 1) said.push(`the detail lies over ${node.parentElement.dataset.node}`);
      }
      const scroller = svg.closest('.drawer-body') ?? svg.closest('.drawer');
      if (scroller.scrollWidth > scroller.clientWidth) said.push(`the drawer scrolls ${scroller.scrollWidth - scroller.clientWidth}px sideways`);
      return said;
    });
    const crowded = await pageCrowded(on, '.drawer .stage-detail');
    expect(`nothing out of place ${what}, got ${[...wrong, ...crowded].join('; ')}`, wrong.length + crowded.length === 0);
  };
  await back.locator('.path-node[data-node="stay-2"]').click();
  await detail(back).waitFor();
  for (const width of [1280, 900]) {
    await page.setViewportSize({ width, height: 900 });
    await detail(back).scrollIntoViewIfNeeded();
    await laid(page, `at ${width} wide`);
    // Under the drawing where the drawer is wide; in place under the stage where it is narrow.
    const placed = await page.evaluate(() => {
      const svg = document.querySelector('.drawer .card-path-drawn');
      const open = document.querySelector('.drawer .stage-detail').getBoundingClientRect();
      const node = (key) => svg.querySelector(`.path-node[data-node="${key}"] rect`).getBoundingClientRect();
      return svg.classList.contains('narrow') ? open.top >= node('stay-2').bottom - 0.5 && open.bottom <= node('stay-3').top + 0.5 : open.top >= svg.getBoundingClientRect().bottom - 1;
    });
    expect(`the detail under the drawing, or in place on a narrow drawer, at ${width}`, placed);
    await shoot(page, `4-${width}`);
  }

  // ── A drawer dragged wide: under the drawing ──
  const roomy = await signedIn({ viewport: { width: 1280, height: 900 } }, process.env.SCHEME ?? 'dark', 720);
  const wide = await stagesOf(roomy);
  expect('the drawing laid out wide', (await wide.locator('.card-path-drawn.narrow').count()) === 0);
  await wide.locator('.path-node[data-node="stay-2"]').click();
  await detail(wide).waitFor({ timeout: 5000 });
  const beneath = await roomy.evaluate(() => document.querySelector('.drawer .stage-detail').getBoundingClientRect().top >= document.querySelector('.drawer .card-path-drawn').getBoundingClientRect().bottom - 1);
  expect('the detail under the drawing on a wide drawer', beneath);
  await laid(roomy, 'in a wide drawer');
  await shoot(roomy, '4-wide');

  // ── On a phone: in place, under the stage pressed and over the next ──
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const small = await stagesOf(phone, true);
  await small.locator('.path-node[data-node="stay-2"]').tap();
  await detail(small).waitFor({ timeout: 5000 });
  const inPlace = await phone.evaluate(() => {
    const box = (one) => document.querySelector(`.drawer .path-node[data-node="${one}"] rect`).getBoundingClientRect();
    const open = document.querySelector('.drawer .stage-detail').getBoundingClientRect();
    return { open: [open.top, open.bottom], pressed: box('stay-2').bottom, next: box('stay-3').top };
  });
  expect(`the detail in place on a phone, got ${JSON.stringify(inPlace)}`, inPlace.open[0] >= inPlace.pressed - 0.5 && inPlace.open[1] <= inPlace.next + 0.5);
  await detail(small).scrollIntoViewIfNeeded();
  await laid(phone, "at a phone's width");
  await shoot(phone, '5-phone');

  const light = await signedIn({ viewport: { width: 1280, height: 900 } }, 'light');
  const lit = await stagesOf(light);
  await lit.locator('.path-node[data-node="stay-3"]').click();
  await detail(lit).waitFor({ timeout: 5000 });
  await laid(light, 'in the light theme');
  await shoot(light, '6-light');
  const lightPhone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 'light');
  const litSmall = await stagesOf(lightPhone, true);
  await litSmall.locator('.path-node[data-node="stay-1"]').tap();
  await detail(litSmall).waitFor({ timeout: 5000 });
  await laid(lightPhone, "in the light theme at a phone's width");
  await detail(litSmall).scrollIntoViewIfNeeded();
  await shoot(lightPhone, '7-light-phone');

  // ── The terminal says the whole reason and the turns ──
  const printed = (await cli('board', 'path', 'shop-1')).stdout;
  const flat = printed.replace(/\s+/g, ' ');
  expect(`the whole reason in mw board path, got ${printed}`, flat.includes('Fix the sum so that an empty cart totals nought'));
  expect(`the turns under their stays in mw board path, got ${printed}`, (printed.match(/shop-worker-1\s+works/g) ?? []).length === 2 && printed.includes('$0.25') && printed.includes('$0.12'));

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed && failed !== ONLY_SHOTS) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
