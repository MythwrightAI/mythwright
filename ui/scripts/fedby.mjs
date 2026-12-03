// A project's pipelines that fill a table, on its Pipelines page and in
// the table's Automations (`views/fills.tsx`, `views/rowsource.tsx` over
// `ui/src/fills.ts`).
//
//   DAEMON=../target/debug/factory node scripts/fedby.mjs [out-dir]
//
// The insights example's Build times and Merge trains set from a terminal,
// a build and two moves of a train said by a script (`--from gate.sh`).
// Held here, on one page that is never read again:
//
//   - the Pipelines page lists both, each a card with what it fills, On, and
//     its four steps: Source saying the event, the key that said it, the
//     script and the device, when it last came and how many today; Reads;
//     Shapes with the contract's version and fields; Writes with what was
//     added and changed; no Sync now for an event;
//   - Merge trains' Diff › shows the latest round: its row changed, each
//     field with what it was and is now; Runs lists both rounds, the first
//     opening what it added;
//   - Pause says Paused, a build said meanwhile writes nothing; Resume;
//   - Edit opens its contract, a wrong one is refused in a sentence in the
//     drawer and nothing changes, Save of a right one makes version 2;
//   - Build-times' Automations says Fed by: Build times first, with what it
//     hears and who said it last, and nothing of other tables; pressed, it
//     opens the Pipelines page with that pipeline marked;
//   - and nothing over anything else nor scrolling sideways at three widths
//     and a phone's.
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { openPart, partOf } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'fedby-data');
const home = join(out, 'fedby-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
let key = '';
/** Something said by a script outside, with a key that may say it; answered once it is said, not once it is filled. */
const said = (topic, body) => run(binary, ['emit', topic, '--from', 'gate.sh', '--data', JSON.stringify({ ...body, project: 'shop' }), '--token', key, '--url', url], { cwd: repo, env });

let failed = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('blueprint', 'load', 'examples/insights/shaping.js');
  await cli('pipeline', 'set', 'shop', 'examples/insights/build-times.toml');
  await cli('pipeline', 'set', 'shop', 'examples/insights/merge-trains.toml');
  key = JSON.parse((await cli('key', 'ci', '--scope', 'emit:build.ran', '--scope', 'emit:train.landed', '--json')).stdout).token;
  await said('build.ran', { kind: 'check', built: 'gate', worktree: 'w1', seconds: 201, result: 'passed' });
  await said('train.landed', { release: 'abcdef0123', landed: 'Dec 1, 5:00 PM', on_main: 'no', commits: 3 });
  await said('train.landed', { release: 'abcdef01', on_main: 'yes', to_main_seconds: 90000 });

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
  const context = await browser.newContext({ viewport: { width: 1360, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  last = page;
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.panes').waitFor();
  let loads = 0;
  page.on('load', () => (loads += 1));

  // ── The Pipelines page: both kinds drawn the same way, each with its steps ──
  await page.evaluate(() => (location.hash = '/pipelines/shop'));
  const list = page.locator('.pipelines-page');
  await list.locator('h1', { hasText: 'Shop pipelines' }).waitFor();
  const card = (name) => list.locator(`.pipeline-card[data-fill="${name}"]`);
  const step = (name, which) => card(name).locator(`.pipeline-step[data-step="${which}"]`);
  // What the script said is filled as its rounds end, and the page follows them as they do.
  await step('Merge trains', 'Writes').filter({ hasText: '+1 added  ~1 changed  −0 removed' }).waitFor();
  await step('Build times', 'Writes').filter({ hasText: '+1 added' }).waitFor();
  const builds = card('Build times');
  expect('it to say what it fills and that it is on', (await builds.locator('.pipeline-card-head').innerText()).includes('fills build-times') && (await builds.locator('[data-state]').getAttribute('data-state')) === 'on');
  const source = await step('Build times', 'Source').innerText();
  expect(`its source to say the event, the key, the script and the device, got "${source}"`, /Event build\.ran, said by the key ci, from gate\.sh on .+ · Last .+ · 1 today/.test(source));
  expect(`its reads, got "${await step('Build times', 'Reads').innerText()}"`, (await step('Build times', 'Reads').innerText()).includes('1 event · 0 values refused'));
  expect(`its shapes, got "${await step('Build times', 'Shapes').innerText()}"`, /Contract v1 · 18 fields · shaped by insights-shaping/.test(await step('Build times', 'Shapes').innerText()));
  expect('no Sync now for an event', (await list.getByRole('button', { name: 'Sync now' }).count()) === 0);
  await page.screenshot({ path: `${out}/fedby-1-page.png` });

  // ── A round's diff, and its rounds ──
  await step('Merge trains', 'Writes').getByRole('button', { name: 'Diff ›' }).click();
  const drawn = page.locator('.drawer');
  await drawn.locator('[data-diff="changed"]').waitFor();
  const changed = await drawn.locator('[data-diff="changed"]').innerText();
  expect(`the train's row changed, each field with was and now, got "${changed}"`, /on_main\s*no → yes/.test(changed) && /to_main\s*not yet on main → 1 d 1 h/.test(changed));
  await drawerAtRest(page);
  await page.screenshot({ path: `${out}/fedby-2-diff.png` });
  const shut = async () => {
    await drawn.getByRole('button', { name: 'Close', exact: true }).first().click();
    await drawn.waitFor({ state: 'hidden' });
  };
  await shut();
  await card('Merge trains').getByRole('button', { name: 'Runs', exact: true }).click();
  await drawn.locator('.pipeline-round').nth(1).waitFor();
  expect('both rounds, the latest first', (await drawn.locator('.pipeline-round').count()) === 2 && (await drawn.locator('.pipeline-round').first().innerText()).includes('~1 changed'));
  await drawn.locator('.pipeline-round').nth(1).getByRole('button', { name: 'Diff ›' }).click();
  await drawn.locator('[data-diff="added"]').filter({ hasText: 'Train landed Dec 1, 5:00 PM' }).waitFor();
  await shut();

  // ── Paused, nothing is filled; resumed ──
  await builds.getByRole('button', { name: 'Pause', exact: true }).click();
  await builds.locator('[data-state="paused"]').waitFor();
  await said('build.ran', { kind: 'check', built: 'gate', worktree: 'w2', seconds: 30, result: 'passed' });
  await builds.getByRole('button', { name: 'Resume', exact: true }).click();
  await builds.locator('[data-state="on"]').waitFor();
  const rows = JSON.parse((await cli('record', 'list', 'shop', 'build-times', '--json')).stdout);
  expect(`one build kept, the one said while paused not, got ${JSON.stringify(rows).slice(0, 200)}`, (rows.records ?? rows).length === 1);

  // ── Edit: refused in a sentence, then its next version ──
  await builds.getByRole('button', { name: 'Edit', exact: true }).click();
  const text = drawn.getByLabel('Contract', { exact: true });
  await text.waitFor();
  const contract = await text.inputValue();
  expect('its contract as it was set', contract === (await readFile(join(repo, 'examples/insights/build-times.toml'), 'utf8')));
  await text.fill(contract.replace('when = "each"', 'when = "every 1h"'));
  await drawn.getByRole('button', { name: 'Save', exact: true }).click();
  await drawn.getByRole('alert').filter({ hasText: 'not yet: a pipeline is filled as each event comes' }).waitFor();
  await page.screenshot({ path: `${out}/fedby-3-refused.png` });
  await text.fill(contract.replace('change = "first:200"', 'change = "first:100"'));
  await drawn.getByRole('button', { name: 'Save', exact: true }).click();
  await step('Build times', 'Shapes').filter({ hasText: 'Contract v2' }).waitFor();
  await drawn.waitFor({ state: 'hidden' });

  // ── The table's Automations: Fed by first, and nothing of other tables ──
  await sideSettled(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Build times', exact: true }).first().click();
  await page.getByText('check gate · w1', { exact: true }).first().waitFor();
  await openPart(page, 'Automations');
  const part = partOf(page).locator('.rows-source');
  const fed = part.locator('[data-fed="Build times"]');
  await fed.waitFor();
  const panel = await part.innerText();
  expect(`Fed by first, got "${panel}"`, panel.trim().split('\n')[1]?.startsWith('Fed by: Build times'));
  expect(`what it hears and who said it last, got "${panel}"`, /Hears build\.ran · last .+, said by the key ci, from gate\.sh on /.test(panel));
  expect(`nothing of what fills other tables, got "${panel}"`, !panel.includes('train.landed') && !panel.includes('release.installed'));
  await page.screenshot({ path: `${out}/fedby-4-fed.png` });
  await fed.click();
  await list.locator('.pipeline-card.current[data-fill="Build times"]').waitFor();

  // ── Its boxes ──
  for (const [width, height] of [
    [1280, 860],
    [1000, 860],
    [820, 860],
    [390, 800],
  ]) {
    await page.setViewportSize({ width, height });
    const crowded = await pageCrowded(page, '.view:not([hidden])');
    expect(`nothing over anything else at ${width} wide: ${crowded.join('; ')}`, crowded.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`nothing scrolling sideways at ${width} wide, by ${sideways}`, sideways <= 0);
  }
  await page.screenshot({ path: `${out}/fedby-5-phone.png` });

  expect(`the page never read again, got ${loads} loads`, loads === 0);
  expect(`no error on a page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
  console.log("fedby: ok");
} catch (err) {
  failed = err;
  await last?.screenshot({ path: `${out}/fedby-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
