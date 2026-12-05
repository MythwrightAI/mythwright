// What a run's step gave, shown Raw or as a tree (`views/jsonview.tsx`, `jsontree.ts`, card 973).
//
//   DAEMON=../target/debug/factory node scripts/jsonview.mjs [out-dir]
//
// Ada applies from a terminal a blueprint of her own that waits for a word, and says the word
// from a terminal with a contract in it, nested deep. Its step opened from the run's graph shows what it gave
// Raw, with a switch Raw | Tree above it. Tree draws it with the side panel's lines and boxes: the top's entries and
// theirs unfolded, deeper ones folded, each object and list with its count; each line across meets its row at the
// row's middle, and each line down stands under the box that unfolded it, by element boxes. A long string is cut on
// its line with its whole on hover. Folding a branch hides what is in it; the keys fold, unfold and move as the side
// panel's do. Copy gives the JSON. The choice is kept across a reload, and Raw goes back
// (`jsonview-*-<scheme>.png`). The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `jsonview-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const LONG = 'a contract’s note, said at length. '.repeat(30).trim();
const CONTRACT = {
  contract: {
    name: 'shop',
    fields: [
      { name: 'title', type: 'text', checks: { required: true } },
      { name: 'price', type: 'number', checks: { least: 0 } },
    ],
    note: LONG,
  },
  approved: true,
  by: null,
};
const BLUEPRINT = blueprint({ name: 'nested', description: 'A wait for a word.', steps: [{ key: 'heard', do: 'wait', with: { event: 'nested.go' } }] });

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await loaded(cli, home, BLUEPRINT);
  const applied = JSON.parse((await cli('api', 'POST', '/api/apply', '--body', JSON.stringify({ blueprint: 'nested', wait: false }))).stdout);
  if (!applied.run) throw new Error(`expected a run, got ${JSON.stringify(applied)}`);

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
  const context = await browser.newContext({ viewport: { width: 1440, height: 960 }, colorScheme: scheme });
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: url });
  const page = await context.newPage();
  pages.push(page);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/run/${applied.run}`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const graph = page.locator('.view:not([hidden]) .run-graph');
  await graph.locator('.run-node[data-node="heard"][data-lit="running"]').waitFor();
  await cli('emit', 'nested.go', '--data', JSON.stringify(CONTRACT));
  await graph.locator('.run-node[data-node="heard"][data-lit="ok"]').waitFor();
  const gave = JSON.parse((await cli('api', 'GET', `/api/runs/${applied.run}`)).stdout).steps.find((one) => one.step === 'heard').output;

  // ── Raw, as it was, with the switch above it ───────────────────────────
  await graph.locator('.run-node[data-node="heard"]').click();
  const drawer = drawerAtRest(page);
  const view = drawer.locator('.step-part-gave .json-view');
  await view.locator('pre.step-gave').waitFor();
  expect('the switch says Raw', (await view.getByRole('radio', { name: 'Raw' }).getAttribute('aria-checked')) === 'true');
  const head = await view.locator('.jv-bar .step-part-head').boundingBox();
  const ways = await view.locator('.jv-ways').boundingBox();
  expect(`the switch on the head's line, at its right, got ${JSON.stringify({ head, ways })}`, Math.abs(head.y + head.height / 2 - (ways.y + ways.height / 2)) < 2 && ways.x > head.x + head.width);
  await page.screenshot({ path: `${out}/jsonview-1-raw-${scheme}.png` });

  // ── Tree: the first two levels open, by element boxes ──────────────────
  await view.getByRole('radio', { name: 'Tree' }).click();
  const tree = view.locator('.jv-tree');
  await tree.waitFor();
  /** Every line of the tree as drawn: its key, how deep, whether it folds and is unfolded, and its box. */
  const lines = () =>
    tree.evaluate((root) =>
      [...root.querySelectorAll('.jv-line')].map((row) => {
        const box = row.getBoundingClientRect();
        const twist = row.querySelector(':scope > button.nav-twist');
        return { key: row.querySelector('.jv-key')?.textContent, level: Number(row.querySelector('.nav-item').getAttribute('aria-level')), open: twist ? twist.getAttribute('aria-expanded') === 'true' : null, top: box.top, bottom: box.bottom, words: row.textContent };
      }),
    );
  const drawn = await lines();
  const said = drawn.map((one) => `${'  '.repeat(one.level - 1)}${one.key}${one.open === null ? '' : one.open ? ' -' : ' +'}`).join('\n');
  // What the wait gave: the event it heard, with the word's data in it, and where and whether it timed out. Its keys come
  // back in order by name.
  const OUTLINE = ['event -', '  data -', '    approved', '    by', '    contract +', '  seq', '  source -', '    actor', '    device', '  topic', '  ts', 'place -', '  in', '  seq', 'timed_out'];
  expect(`the top's entries and theirs unfolded and the third level folded, got\n${said}`, said === OUTLINE.join('\n'));
  const words = (key) => drawn.find((one) => one.key === key).words;
  expect(`each object with its count, got ${JSON.stringify(drawn.map((one) => one.words))}`, words('event').includes('{5}') && words('data').includes('{3}') && words('contract').includes('{3}'));
  expect('every line one under the other', drawn.every((one, at) => at === 0 || one.top >= drawn[at - 1].bottom - 0.5));
  const lined = await tree.evaluate((root) =>
    [...root.querySelectorAll('.tree > *')].map((child) => {
      const box = child.getBoundingClientRect();
      const row = child.matches('.nav-row') ? child : child.querySelector(':scope > .nav-row');
      const rowBox = row.getBoundingClientRect();
      const across = getComputedStyle(child, '::after');
      const down = getComputedStyle(child, '::before');
      const parentTwist = child.parentElement.previousElementSibling.querySelector('.twist').getBoundingClientRect();
      return { key: row.querySelector('.jv-key').textContent, acrossY: box.top + parseFloat(across.top), rowMiddle: rowBox.top + rowBox.height / 2, downX: box.left + parseFloat(down.left), twistMiddle: parentTwist.left + parentTwist.width / 2 };
    }),
  );
  const off = lined.filter((one) => Math.abs(one.acrossY - one.rowMiddle) > 1 || Math.abs(one.downX - one.twistMiddle) > 1);
  expect(`each line across at its row's middle and each line down under the box that unfolded it, got ${JSON.stringify(off)}`, lined.length === OUTLINE.filter((one) => one.startsWith(' ')).length && off.length === 0);
  await page.screenshot({ path: `${out}/jsonview-2-tree-${scheme}.png` });

  // ── A fold hides its branch ────────────────────────────────────────────
  const tall = (await tree.boundingBox()).height;
  await tree.getByRole('button', { name: 'Fold event' }).click();
  const folded = await lines();
  expect(`nothing of event once it is folded, got ${JSON.stringify(folded.map((one) => one.key))}`, folded.map((one) => one.key).join() === 'event,place,in,seq,timed_out');
  expect('the tree shorter once folded', (await tree.boundingBox()).height < tall);
  await tree.getByRole('button', { name: 'Unfold event' }).click();
  await tree.getByRole('button', { name: 'Unfold contract' }).click();
  const deeper = await lines();
  const under = deeper.slice(5, 8).map((one) => `${one.key} ${one.level}${one.open === null ? '' : one.open ? ' -' : ' +'}`);
  expect(`the contract's lines under it once unfolded, the list in it folded, got ${JSON.stringify(under)}`, under.join() === 'fields 4 +,name 4,note 4' && deeper[5].words.includes('[2]'));
  const note = tree.locator('.jv-leaf', { has: page.locator('.jv-key', { hasText: /^note$/ }) }).locator('.nav-item');
  expect('the long note whole on hover', (await note.getAttribute('title')) === LONG);
  expect('the long note cut on its line', await note.locator('.truncate').evaluate((one) => one.scrollWidth > one.clientWidth));
  await page.screenshot({ path: `${out}/jsonview-3-unfolded-${scheme}.png` });

  // ── The keys, as the side panel's ──────────────────────────────────────
  const line = (key) => tree.locator('.jv-line', { has: page.locator('.jv-key', { hasText: new RegExp(`^${key}$`) }) }).first().locator('.nav-item');
  await line('contract').focus();
  await page.keyboard.press('ArrowDown');
  expect('Down to the next line', await line('fields').evaluate((one) => one === document.activeElement));
  await page.keyboard.press('ArrowRight');
  await tree.getByRole('button', { name: 'Fold fields' }).waitFor();
  await page.keyboard.press('ArrowLeft');
  await tree.getByRole('button', { name: 'Unfold fields' }).waitFor();

  // ── Copy gives the JSON ────────────────────────────────────────────────
  await view.getByRole('button', { name: 'Copy What it gave as JSON' }).click();
  await view.locator('.jv-copy[data-copied="copied"]').waitFor();
  const copied = await page.evaluate(() => navigator.clipboard.readText());
  expect(`the JSON of what it gave copied, got ${copied.slice(0, 200)}`, copied === JSON.stringify(gave, null, 2));

  // ── Kept across a reload, and Raw again ────────────────────────────────
  await page.reload();
  await graph.locator('.run-node[data-node="heard"]').click();
  await drawerAtRest(page).locator('.step-part-gave .jv-tree').waitFor();
  await drawerAtRest(page).locator('.step-part-gave').getByRole('radio', { name: 'Raw' }).click();
  await drawerAtRest(page).locator('.step-part-gave pre.step-gave').waitFor();
  const raw = await drawerAtRest(page).locator('.step-part-gave pre.step-gave').innerText();
  expect(`Raw shows the text as before, got ${raw.slice(0, 120)}`, raw.includes('"contract"') && raw.includes('"approved": true'));

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/jsonview-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
