// What is being done with a card now, said on the stage it is in at the top of its Stages tab (`cardnow.ts`).
//
//   DAEMON=../target/debug/factory node scripts/cardnow.mjs [out-dir]
//
// The shop's fleet works a card with a stand-in worker whose program says the step it is on, a line of JSON at
// a time, and waits at a gate the check opens after each: reading the card, editing src/sim/engine.js, running
// the tests. While it waits, the card's Stages tab says on the stage it is in (Doing, one node: no second node
// of what is to happen there) that the worker is working on it and for how long, the time going on by the page's
// own clock, the last step it said, and a pulse while the turn is live. The next step said is on the node as it
// comes, nothing read again. Pressed, the node opens what is being done there, whose Its log opens the turn's log in the drawer: every step said so far, the
// next one put under them as it comes, and the way back to the card. Another card, given to Ada, who said
// something on it, says on its stage that she holds it and the last thing she said. At a phone's width and in
// the light theme nothing of the drawing lies over anything else or leaves its width. The gates opened, the
// card goes on and its stage says nothing is live. `mw board path` says the same, and `--log` prints the log.
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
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
const data = join(out, 'cardnow-data');
const home = join(out, 'cardnow-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };

const gate = (n) => join(home, `go-${n}`);
const open = (n) => writeFile(gate(n), 'go\n');
const line = (value) => `printf '%s\\n' '${JSON.stringify(value)}'`;
// Each gate waited for at most two minutes: a worker the check left behind ends by itself.
const waits = (n) => `n=0; while [ ! -f '${gate(n)}' ] && [ $n -lt 1200 ]; do sleep 0.1; n=$((n + 1)); done`;
const maker = join(home, 'maker.sh');
await writeFile(
  maker,
  `#!/bin/sh
cat >/dev/null
${line({ step: 'reading the card' })}
${waits(1)}
${line({ step: 'editing src/sim/engine.js' })}
${waits(2)}
${line({ step: 'running the tests' })}
${waits(3)}
echo changed >> CHANGES.md
${line({ text: 'I changed a file.' })}
`,
);
const looker = join(home, 'looker.sh');
await writeFile(looker, `#!/bin/sh\ncat >/dev/null\n${line({ text: 'It does what the card asks.\nDECISION: approve' })}\n`);
for (const file of [maker, looker]) await chmod(file, 0o755);
const PACKAGE = (name, program) => `extension: ${name}
title: ${name}
description: A stand-in that says the step it is on.
agent:
  program: ${program}
  input: \${ turn.prompt }
  output:
    - when: \${ event.step != null }
      show: \${ event.step }
    - when: \${ event.text != null }
      reply: \${ event.text }
`;

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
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
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('fleet', 'init', 'shop');
  await cli('apply', 'fleet', '--project', 'shop');
  await cli('record', 'set', 'shop-agents-2', 'adapter=maker');
  await cli('record', 'set', 'shop-agents-3', 'adapter=looker', 'count=1');
  await cli('board', 'add', 'shop', 'Speed up the simulation', '--body', 'It is slow.');
  await cli('board', 'add', 'shop', 'Paint the sign');
  const me = JSON.parse((await cli('whoami', '--json')).stdout);
  await cli('board', 'give', 'shop-2', me.handle ?? me.name ?? 'Ada');
  await cli('record', 'comment', 'shop-2', 'The first coat is on.');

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
  /** A card's drawer on its Stages tab. */
  const stages = async (on, title, touch = false) => {
    const card = on.locator('.board .card', { hasText: title });
    await card.waitFor({ timeout: 60000 });
    await (touch ? card.tap() : card.click());
    const drawer = drawerAtRest(on);
    const tab = drawer.locator('[role="tab"][data-tab="@process"]');
    await (touch ? tab.tap() : tab.click());
    return drawer;
  };
  const nowNode = (drawer) => drawer.locator('.card-path-drawn .path-node[data-tense="now"]');
  const saysNow = (drawer) =>
    nowNode(drawer).evaluate((one) => ({
      title: one.querySelector('.path-title')?.textContent ?? '',
      sub: one.querySelector('.path-sub')?.textContent ?? '',
      said: one.querySelector('.path-said')?.textContent ?? '',
      live: one.classList.contains('live'),
      pulse: one.querySelector('.path-pulse') !== null,
      opens: one.getAttribute('role') === 'tab',
    }));
  const laid = async (on, what) => {
    const wrong = await on.evaluate(() => {
      const said = [];
      const svg = document.querySelector('.drawer .card-path-drawn');
      if (!svg) return ['no path drawn'];
      const edge = svg.getBoundingClientRect();
      const boxes = [...svg.querySelectorAll('.path-node')].map((one) => ({ one, box: one.querySelector('rect').getBoundingClientRect() }));
      for (const [index, { one, box }] of boxes.entries()) {
        if (box.left < edge.left - 0.5 || box.right > edge.right + 0.5) said.push(`${one.dataset.node} leaves the drawing`);
        for (const other of boxes.slice(index + 1)) {
          const over = Math.min(box.right, other.box.right) - Math.max(box.left, other.box.left) > 0.5 && Math.min(box.bottom, other.box.bottom) - Math.max(box.top, other.box.top) > 0.5;
          if (over) said.push(`${one.dataset.node} lies over ${other.one.dataset.node}`);
        }
      }
      for (const text of svg.querySelectorAll('.path-node text, .path-node circle')) {
        const box = text.getBoundingClientRect();
        const within = text.closest('.path-node').querySelector('rect').getBoundingClientRect();
        if (box.width > 0 && (box.right > within.right + 1 || box.left < within.left - 1 || box.bottom > within.bottom + 1)) said.push(`"${text.textContent}" runs out of its node`);
      }
      const scroller = svg.closest('.drawer-body') ?? svg.closest('.drawer');
      if (scroller && scroller.scrollWidth > scroller.clientWidth) said.push(`the drawer scrolls ${scroller.scrollWidth - scroller.clientWidth}px sideways`);
      return said;
    });
    expect(`nothing of the path over anything else ${what}, got ${wrong.join('; ')}`, wrong.length === 0);
  };

  const page = await signedIn({ viewport: { width: 1280, height: 900 } });
  await board(page);
  await cli('board', 'move', 'shop-1', 'ready');
  const drawer = await stages(page, 'Speed up the simulation');
  // ── In hand: who, for how long, the last step it said, and a pulse ──
  await nowNode(drawer).locator('.path-said', { hasText: 'reading the card' }).waitFor({ timeout: 60000 });
  const first = await saysNow(drawer);
  expect(`the worker at work on Doing, live, got ${JSON.stringify(first)}`, first.title === 'Doing' && /^shop-worker-1 working · \d+s$/.test(first.sub) && first.live && first.pulse && first.opens);
  const ahead = await drawer.locator('.card-path-drawn .path-node[data-tense="ahead"] .path-title').allTextContents();
  expect(`no second node of Doing, got ${ahead}`, !ahead.includes('Doing'));
  const pulsing = await nowNode(drawer).locator('.path-pulse').evaluate((one) => getComputedStyle(one).animationName);
  expect(`the pulse moving, got ${pulsing}`, pulsing === 'path-pulse');
  // The time in hand goes on by the page's own clock.
  await page.waitForFunction((was) => document.querySelector('.drawer .path-node[data-tense="now"] .path-sub')?.textContent !== was, first.sub, { timeout: 5000 });
  await page.screenshot({ path: `${out}/cardnow-1-working.png` });

  // ── The next step said is on the node as it comes ──
  await open(1);
  await nowNode(drawer).locator('.path-said', { hasText: 'editing src/sim/engine.js' }).waitFor({ timeout: 20000 });

  // ── Pressed, it opens what is being done there, whose log follows what is said ──
  await nowNode(drawer).click();
  await drawer.locator('.stage-detail .stage-doing').getByRole('button', { name: 'Its log' }).click();
  const log = drawerAtRest(page).locator('.turn-log');
  await log.waitFor({ timeout: 10000 });
  const lines = () => log.locator('.log > div').allTextContents();
  await log.locator('.log > div', { hasText: 'editing src/sim/engine.js' }).waitFor({ timeout: 10000 });
  expect(`every step said so far, got ${await lines()}`, (await lines()).join('|') === 'reading the card|editing src/sim/engine.js');
  await open(2);
  await log.locator('.log > div', { hasText: 'running the tests' }).waitFor({ timeout: 20000 });
  expect(`the next step put under them, got ${await lines()}`, (await lines()).join('|') === 'reading the card|editing src/sim/engine.js|running the tests');
  await page.screenshot({ path: `${out}/cardnow-2-log.png` });
  const printedLog = (await cli('board', 'path', 'shop-1', '--log')).stdout;
  expect(`the terminal's log the same, got ${printedLog}`, printedLog.trim() === 'reading the card\nediting src/sim/engine.js\nrunning the tests');
  const printed = (await cli('board', 'path', 'shop-1')).stdout;
  expect(`the terminal to say who has it in hand and the last step, got ${printed}`, /now: shop-worker-1 has it in hand, for .*: running the tests/.test(printed));
  await drawerAtRest(page).getByRole('button', { name: /^Back/ }).first().click();
  const back = drawerAtRest(page);
  await back.locator('[role="tab"][data-tab="@process"][aria-selected="true"]').waitFor({ timeout: 10000 });
  await nowNode(back).locator('.path-said', { hasText: 'running the tests' }).waitFor({ timeout: 10000 });

  // ── At a phone's width, and in the light theme ──
  await laid(page, 'at 1280 wide');
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await board(phone, true);
  const small = await stages(phone, 'Speed up the simulation', true);
  await nowNode(small).locator('.path-said', { hasText: 'running the tests' }).waitFor({ timeout: 20000 });
  expect('laid out down the screen on a phone', (await small.locator('.card-path-drawn.narrow').count()) === 1);
  await laid(phone, "at a phone's width");
  await phone.screenshot({ path: `${out}/cardnow-3-phone.png` });
  const light = await signedIn({ viewport: { width: 1280, height: 900 } }, 'light');
  await board(light);
  const lit = await stages(light, 'Speed up the simulation');
  await nowNode(lit).locator('.path-said', { hasText: 'running the tests' }).waitFor({ timeout: 20000 });
  const colours = await nowNode(lit).evaluate((one) => [getComputedStyle(one.querySelector('.path-said')).fill, getComputedStyle(one.querySelector('rect')).fill]);
  expect(`the step's words apart from the node in the light theme, got ${colours}`, colours[0] !== colours[1]);
  await laid(light, 'in the light theme');
  await light.screenshot({ path: `${out}/cardnow-4-light.png` });

  // ── Given to a person: who holds it and the last thing they said ──
  await page.keyboard.press('Escape');
  const held = await stages(page, 'Paint the sign');
  await nowNode(held).locator('.path-sub', { hasText: 'held by Ada' }).waitFor({ timeout: 20000 });
  const holds = await saysNow(held);
  expect(`Ada and the last she said, not live, got ${JSON.stringify(holds)}`, holds.said.startsWith('“The first coat is on.”') && !holds.live && !holds.pulse);
  await page.screenshot({ path: `${out}/cardnow-5-held.png` });

  // ── The gates opened, it goes on, and nothing is live where it is ──
  await open(3);
  await page.keyboard.press('Escape');
  const done = await stages(page, 'Speed up the simulation');
  await done.locator('.card-path-drawn .path-node[data-tense="now"]:not(.live) .path-title', { hasText: /^(Review|Done)$/ }).waitFor({ timeout: 60000 });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  for (const n of [1, 2, 3]) await open(n).catch(() => undefined);
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
