// A card's path, at the top of its Stages tab.
//
//   DAEMON=../target/debug/factory node scripts/cardpath.mjs [out-dir]
//
// The shop's board has a column between review and done, Staging, that
// no rule moves cards out of. Its fleet works a card with stand-ins for
// its worker and its reviewer: the reviewer sends the work back the
// first time it looks, and the second time holds the card in review until
// the check lets it approve. So the card goes Backlog, Ready, Doing,
// Review, sent back, Doing, Review, where it is held. Its Stages tab,
// after Details, draws where it has been (each stay solid, the review
// that sent it back marked so, with who held it), where it is now
// (marked, with its reviewer at work there, and its council of one
// reviewer said on it: where it is and what is to happen there are one
// node), and where it is expected to go (dashed): Staging, waiting for a
// person, then Done, and sent back to Doing on fail from where it is. Its review policy is there and
// not in Details. Two seats typed in, the expected review is redrawn as
// it would be (waiting for a person: the role has one reviewer) before
// anything is saved, and the card is as it was; emptied, it is as before.
// The node of the review that sent it back opens what happened there,
// whose round of what it cost opens that round, marked and in view. Nothing of the drawing lies over anything
// else or leaves its width, at the drawer's width and a phone's, where it
// is laid out down the screen with its branches under the node they
// leave; in the dark theme and the light. Let approve, the card is in
// Staging, its review passed, waiting there for a person, and only Done
// is ahead; `mw board path`
// says the same. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { closeSync, constants, openSync, writeSync } from 'node:fs';
import { chmod, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'cardpath-data');
const home = join(out, 'cardpath-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };

const said = (text) => `printf '%s\\n' '${JSON.stringify({ text })}'`;
const maker = join(home, 'maker.sh');
await writeFile(maker, `#!/bin/sh\ncat >/dev/null\necho changed >> CHANGES.md\n${said('I changed a file.')}\n`);
// The reviewer sends it back the first time; the second it waits on a pipe the check writes to, and approves.
const looked = join(home, 'looked');
const held = join(home, 'held');
await run('mkfifo', [held]);
const looker = join(home, 'looker.sh');
await writeFile(
  looker,
  `#!/bin/sh
cat >/dev/null
if [ -e '${looked}' ]; then read go < '${held}'; ${said('It does what the card asks.\nDECISION: approve')}; exit 0; fi
touch '${looked}'
${said('The total is wrong when the cart is empty.\nDECISION: send_back')}
`,
);
for (const file of [maker, looker]) await chmod(file, 0o755);
/** Lets the reviewer approve: a pipe opened to read and write is never waited on to open. */
const letGo = () => {
  const pipe = openSync(held, constants.O_RDWR | constants.O_NONBLOCK);
  writeSync(pipe, 'go\n');
  closeSync(pipe);
};
const PACKAGE = (name, program) => `extension: ${name}
title: ${name}
description: A stand-in.
agent:
  program: ${program}
  input: \${ turn.prompt }
  output:
    - when: \${ event.text != null }
      reply: \${ event.text }
`;

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let released = false;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  for (const [name, program] of [
    ['maker', maker],
    ['looker', looker],
  ]) {
    await mkdir(join(home, name), { recursive: true });
    await writeFile(join(home, name, 'extension.yaml'), PACKAGE(name, program));
    await cli('package', 'add', join(home, name));
  }
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop', '--param', 'columns=["backlog","ready","doing","review","staging","done"]');
  await cli('fleet', 'init', 'shop');
  await cli('apply', 'fleet', '--project', 'shop');
  await cli('record', 'set', 'shop-agents-2', 'adapter=maker');
  await cli('record', 'set', 'shop-agents-3', 'adapter=looker', 'count=1');
  const stages = JSON.parse((await cli('record', 'list', 'shop', 'stages', '--json')).stdout);
  const review = (stages.records ?? stages).find((row) => (row.data?.title ?? '') === 'review');
  if (!review) throw new Error(`expected a review stage, got ${JSON.stringify(stages)}`);
  await cli('record', 'set', review.id, 'pass=staging');
  await cli('board', 'add', 'shop', 'Add a cart', '--body', 'Customers need one.');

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
  const signedIn = async (how, scheme = process.env.SCHEME ?? 'dark') => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  const board = async (on, touch = false) => {
    const press = (locator) => (touch ? locator.tap() : locator.click());
    if (touch) await press(on.getByRole('button', { name: 'Expand the side panel', exact: true }));
    await sideSettled(on);
    const resources = on.getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await press(resources);
    await unfoldAll(on);
    await press(on.locator('.nav [data-project="shop"]').getByText('Board', { exact: true }));
  };
  /** The card's drawer, on its Stages tab, once its path says it is in review the second time. */
  const openProcess = async (on, touch = false) => {
    const card = on.locator('.column', { hasText: 'review' }).locator('.card', { hasText: 'Add a cart' });
    await card.waitFor({ timeout: 90000 });
    await (touch ? card.tap() : card.click());
    const drawer = drawerAtRest(on);
    const tab = drawer.locator('[role="tab"][data-tab="@process"]');
    await (touch ? tab.tap() : tab.click());
    return drawer;
  };
  const nodes = (drawer) =>
    drawer.locator('.card-path-drawn .path-node').evaluateAll((all) =>
      all.map((one) => ({ key: one.getAttribute('data-node'), tense: one.getAttribute('data-tense'), kind: one.getAttribute('data-kind'), title: one.querySelector('.path-title')?.textContent ?? '', sub: one.querySelector('.path-sub')?.textContent ?? '', said: one.querySelector('.path-said')?.textContent ?? '' })),
    );

  const page = await signedIn({ viewport: { width: 1280, height: 900 } });
  await board(page);
  await cli('board', 'move', 'shop-1', 'ready');
  const drawer = await openProcess(page);
  // Sent back once and in review again: its sixth stay is where it is now.
  await drawer.locator('.path-node[data-node="stay-5"][data-tense="now"]').waitFor({ timeout: 90000 });
  await drawer.locator('.path-node[data-node="stay-3"][data-kind="back"]').waitFor({ timeout: 20000 });
  const tabs = await drawer.locator('[role="tab"]').evaluateAll((all) => all.map((one) => one.getAttribute('data-name')));
  expect(`Stages right after Details, got ${tabs}`, tabs[0] === 'Details' && tabs[1] === 'Stages');
  const drawn = await nodes(drawer);
  const stays = drawn.filter((one) => one.tense === 'past' || one.tense === 'now');
  expect(`where it has been, got ${JSON.stringify(stays)}`, stays.map((one) => one.title).join() === 'Backlog,Ready,Doing,Review,Doing,Review');
  expect(`the review that sent it back marked so, with its reviewer, got ${JSON.stringify(stays[3])}`, stays[3].sub.includes('shop-reviewer-1') && stays[3].sub.includes('sent back'));
  expect(`its worker on each stay where it was worked, got ${JSON.stringify(stays)}`, stays[2].sub.includes('shop-worker-1') && stays[4].sub.includes('shop-worker-1'));
  expect(`where it is now marked with who has it at work, got ${JSON.stringify(stays[5])}`, stays[5].tense === 'now' && stays[5].sub.startsWith('shop-reviewer-1 reviewing · '));
  expect(`its council said where it is now, got ${JSON.stringify(stays[5])}`, stays[5].said === '1 reviewer looks it over, 1 to pass');
  const ahead = drawn.filter((one) => one.tense === 'ahead');
  expect(`no second node of the review it is in, got ${JSON.stringify(ahead)}`, !ahead.some((one) => one.title === 'Review'));
  expect(`Staging waiting for a person and then Done ahead, got ${JSON.stringify(ahead)}`, ahead.some((one) => one.title === 'Staging' && one.kind === 'person') && ahead.some((one) => one.title === 'Done' && one.kind === 'end'));
  expect(`sent back to Doing on fail ahead, got ${JSON.stringify(ahead)}`, ahead.some((one) => one.title === '↺ Doing'));
  const labels = await drawer.locator('.path-edge.ahead .path-when').allTextContents();
  expect(`each branch's condition on its edge, got ${labels}`, labels.some((one) => one.startsWith('on fail')) && labels.some((one) => one.startsWith('on pass')) && labels.some((one) => one.includes('a person moves it')));
  // Dashed where it is expected, solid where it has been.
  const dashes = await drawer.locator('.path-edge path').evaluateAll((all) => all.map((one) => ({ ahead: one.parentElement.classList.contains('ahead'), dash: getComputedStyle(one).strokeDasharray })));
  expect(`dashed ahead and solid behind, got ${JSON.stringify(dashes)}`, dashes.every((one) => (one.ahead ? one.dash !== 'none' : one.dash === 'none')));
  // Its review policy is here, and not in Details.
  const processTab = drawer.locator('.card-process');
  const seats = processTab.getByRole('textbox', { name: 'Seats', exact: true });
  expect('Seats in Stages', (await seats.count()) === 1);
  await page.screenshot({ path: `${out}/cardpath-1-drawer.png` });

  // ── Two seats typed in: the expected review redrawn before saving ──
  await seats.fill('2');
  const council = drawer.locator('.path-node[data-node="stay-5"] .path-said');
  await drawer.locator('.path-node[data-node="stay-5"] .path-said', { hasText: 'waits for a person' }).waitFor({ timeout: 10000 });
  const redrawn = await council.textContent();
  expect(`the expected review redrawn as it would be, got ${redrawn}`, redrawn.startsWith('waits for a person: 2 seats'));
  await page.screenshot({ path: `${out}/cardpath-2-tried.png` });
  const kept = JSON.parse((await cli('record', 'show', 'shop-1', '--json')).stdout);
  expect(`nothing saved by trying, got seats ${JSON.stringify(kept.data?.seats)}`, kept.data?.seats == null);
  await seats.fill('');
  await drawer.locator('.path-node[data-node="stay-5"] .path-said', { hasText: '1 reviewer looks it over' }).waitFor({ timeout: 10000 });
  expect('the expected review as before once emptied', (await council.textContent()) === '1 reviewer looks it over, 1 to pass');
  const details = drawer.locator('[role="tab"][data-tab="details"]');
  await details.click();
  expect('no Seats in Details', (await drawer.locator('[role="tabpanel"][aria-label="Details"]').getByRole('textbox', { name: 'Seats', exact: true }).count()) === 0);
  await drawer.locator('[role="tab"][data-tab="@process"]').click();

  // ── A node opens its round of what it cost ──
  await drawer.locator('.card-cost .cost-round[data-round="1"]').waitFor({ timeout: 20000 });
  await drawer.locator('.path-node[data-node="stay-3"]').click();
  await drawer.locator('.stage-detail').getByRole('button', { name: 'Round 1 of what it cost' }).click();
  const marked = drawer.locator('.cost-round.cost-round-at');
  await marked.waitFor({ timeout: 5000 });
  expect(`round 1 marked, got ${await marked.getAttribute('data-round')}`, (await marked.getAttribute('data-round')) === '1');
  const inView = await marked.evaluate((one) => {
    const box = one.getBoundingClientRect();
    return box.top >= 0 && box.bottom <= window.innerHeight + 1;
  });
  expect('the round brought into view', inView);
  await page.screenshot({ path: `${out}/cardpath-3-round.png` });

  // ── Nothing over anything else, and within its width ──
  const laid = async (on, what) => {
    const wrong = await on.evaluate(() => {
      const said = [];
      const svg = document.querySelector('.drawer .card-path-drawn');
      if (!svg) return ['no path drawn'];
      const edge = svg.getBoundingClientRect();
      const holder = svg.parentElement.getBoundingClientRect();
      if (edge.right > holder.right + 0.5) said.push(`the drawing is ${edge.right - holder.right}px wider than its place`);
      const boxes = [...svg.querySelectorAll('.path-node')].map((one) => ({ one, box: one.querySelector('rect').getBoundingClientRect() }));
      const words = [...svg.querySelectorAll('text')].map((one) => ({ one, box: one.getBoundingClientRect() })).filter((one) => one.box.width > 0);
      for (const [index, { one, box }] of boxes.entries()) {
        if (box.left < edge.left - 0.5 || box.right > edge.right + 0.5) said.push(`${one.dataset.node} leaves the drawing`);
        for (const other of boxes.slice(index + 1)) {
          const over = Math.min(box.right, other.box.right) - Math.max(box.left, other.box.left) > 0.5 && Math.min(box.bottom, other.box.bottom) - Math.max(box.top, other.box.top) > 0.5;
          if (over) said.push(`${one.dataset.node} lies over ${other.one.dataset.node}`);
        }
      }
      for (const { one, box } of words) {
        const node = one.closest('.path-node');
        const within = node ? node.querySelector('rect').getBoundingClientRect() : edge;
        if (box.right > within.right + 1 || box.left < within.left - 1) said.push(`"${one.textContent}" runs out of ${node ? node.dataset.node : 'the drawing'}`);
        if (!node) for (const { one: other, box: at } of boxes) if (Math.min(box.right, at.right) - Math.max(box.left, at.left) > 1 && Math.min(box.bottom, at.bottom) - Math.max(box.top, at.top) > 1) said.push(`"${one.textContent}" lies over ${other.dataset.node}`);
      }
      const scroller = svg.closest('.drawer-body') ?? svg.closest('.drawer');
      if (scroller && scroller.scrollWidth > scroller.clientWidth) said.push(`the drawer scrolls ${scroller.scrollWidth - scroller.clientWidth}px sideways`);
      return said;
    });
    expect(`nothing of the path over anything else ${what}, got ${wrong.join('; ')}`, wrong.length === 0);
  };
  await drawer.locator('.card-path').scrollIntoViewIfNeeded();
  for (const width of [1280, 900]) {
    await page.setViewportSize({ width, height: 900 });
    await laid(page, `at ${width} wide`);
  }
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await board(phone, true);
  const small = await openProcess(phone, true);
  await small.locator('.path-node[data-node="stay-5"][data-tense="now"]').waitFor({ timeout: 20000 });
  expect('laid out down the screen on a phone', (await small.locator('.card-path-drawn.narrow').count()) === 1);
  const fail = await small.locator('.path-node[data-node="e2"] rect').boundingBox();
  const here = await small.locator('.path-node[data-node="stay-5"] rect').boundingBox();
  expect(`the branch on fail under the node it leaves, got ${JSON.stringify({ fail, here })}`, fail.y >= here.y + here.height && fail.x > here.x);
  await laid(phone, "at a phone's width");
  await phone.screenshot({ path: `${out}/cardpath-4-phone.png` });
  const light = await signedIn({ viewport: { width: 1280, height: 900 } }, 'light');
  await board(light);
  await openProcess(light);
  await drawerAtRest(light).locator('.path-node[data-node="stay-5"][data-tense="now"]').waitFor({ timeout: 20000 });
  await light.screenshot({ path: `${out}/cardpath-5-light.png` });

  // ── Let approve: in Staging, passed, and only Done ahead ──
  letGo();
  released = true;
  await drawer.locator('.path-node[data-node="stay-6"][data-tense="now"]').waitFor({ timeout: 60000 });
  const after = await nodes(drawer);
  expect(`its review passed, got ${JSON.stringify(after)}`, after.find((one) => one.key === 'stay-5')?.sub.includes('passed'));
  const now = after.find((one) => one.tense === 'now');
  expect(`in Staging now, got ${JSON.stringify(now)}`, now?.title === 'Staging');
  expect(`waiting there for a person, got ${JSON.stringify(now)}`, now?.said === 'waits for a person to move it on');
  const left = after.filter((one) => one.tense === 'ahead').map((one) => `${one.title}:${one.kind}`);
  expect(`only Done ahead, got ${left}`, left.join() === 'Done:end');
  await page.screenshot({ path: `${out}/cardpath-6-staging.png` });
  const printed = (await cli('board', 'path', 'shop-1')).stdout;
  expect(`the terminal to say the same, got ${printed}`, printed.includes('Review') && printed.includes('sent back') && printed.includes('passed') && printed.includes('Staging: waits for a person to move it on') && printed.includes('a person moves it to Done → Done: finished'));

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  // The reviewer let go however the check ends, so that nothing waits on the pipe once the daemon is gone.
  if (!released) letGo();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
