// The client's frame meter (card 960): off, it runs nothing, the page drawing no frame at rest; turned on from the
// command palette, its readout in the bottom right corner says how far apart the frames come while the pointer moves
// over a table and while nothing happens, and its longest drawing; on, it costs the page less than a hundredth of
// its time at rest; kept so, a minute of it is a row of the application project's Client frames, with the engine and
// the window it ran in (the desktop window, as checks run); turned off from its readout, it runs nothing again.
//
//   DAEMON=../target/debug/factory node scripts/metered.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'metered-data');
const home = join(out, 'metered-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const key = JSON.parse((await cli('key', 'meter', '--json')).stdout).token;
  const asking = (path) => fetch(`${url}/api${path}`, { headers: { authorization: `Bearer ${key}` } }).then((answer) => answer.json());
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  for (let nth = 0; nth < 30; nth += 1) await cli('board', 'add', 'shop', `A card to point at, number ${nth}`);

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
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // The board, laid out as a table.
  await sideSettled(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  await nav.getByText('Shop', { exact: true }).waitFor();
  const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
  if (await twist.count()) await twist.click();
  await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Board', exact: true }).first().click();
  await page.locator('.board .card').first().waitFor();
  await page.getByRole('button', { name: 'Add a view' }).click();
  await page.getByRole('menuitem', { name: /^Table/ }).click();
  await page.locator('table.grid tbody tr[data-row]').first().waitFor();

  // What the page spent over ten seconds of nothing happening, from the browser's own counts and trace.
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Performance.enable');
  const spent = async () => Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map((one) => [one.name, one.value]));
  const atRest = async (name) => {
    await page.mouse.move(5, 895);
    await page.waitForTimeout(2500);
    const path = join(out, `metered-${name}.json`);
    await browser.startTracing(page, { path, screenshots: false, categories: ['devtools.timeline', 'disabled-by-default-devtools.timeline.frame'] });
    const from = await spent();
    const began = Date.now();
    await page.waitForTimeout(10_000);
    const to = await spent();
    const took = Date.now() - began;
    await browser.stopTracing();
    const frames = JSON.parse(await readFile(path, 'utf8')).traceEvents.filter((one) => one.name === 'DrawFrame').length;
    return { frames, task: (to.TaskDuration - from.TaskDuration) * 1000, took };
  };

  // ---- off: nothing runs ---------------------------------------------------------------------------------------
  const off = await atRest('off');
  expect(`no meter running while it is off (${JSON.stringify(off)})`, (await page.evaluate(() => window.__meter === undefined)) && (await page.locator('.meter-readout').count()) === 0);
  expect(`the page drawing no frame at rest with the meter off (${off.frames} in 10 s)`, off.frames <= 5);

  // ---- on, from the command palette: the readout in the corner ---------------------------------------------------
  await page.keyboard.press('F1');
  await page.keyboard.type("Measure this page's frames");
  await page.keyboard.press('Enter');
  const readout = page.locator('.meter-readout');
  await readout.waitFor();
  const box = await readout.boundingBox();
  expect(`the readout in the bottom right corner (${JSON.stringify(box)})`, box.x + box.width <= 1440 && box.x > 1440 / 2 && box.y + box.height <= 900 && box.y > 900 / 2);
  // The pointer down the rows: the readout says the gaps over a table.
  const first = await page.locator('table.grid tbody tr[data-row]').first().boundingBox();
  for (let nth = 0; nth < 60; nth += 1) await page.mouse.move(first.x + 300, first.y + first.height / 2 + (nth % 20) * first.height);
  await page.waitForFunction(() => /\d+(\.\d)? · \d/.test(document.querySelector('.meter-readout [data-meter="pointer"]')?.textContent ?? ''));
  const on = await atRest('on');
  await page.waitForFunction(() => /\d+(\.\d)? · \d/.test(document.querySelector('.meter-readout [data-meter="rest"]')?.textContent ?? ''));
  const cost = (on.task - off.task) / on.took;
  console.log(`at rest, 10 s: off ${Math.round(off.task)} ms of tasks and ${off.frames} frames; on ${Math.round(on.task)} ms and ${on.frames} frames: the meter ${(cost * 100).toFixed(2)}% of the page's time`);
  expect(`the meter costing the page under 1% of its time at rest (${(cost * 100).toFixed(2)}%)`, cost < 0.01);
  await page.screenshot({ path: `${out}/metered-1-readout.png`, clip: { x: box.x - 20, y: box.y - 20, width: box.width + 40, height: box.height + 40 } });

  // ---- kept: a minute of it is a row of Client frames ----------------------------------------------------------
  await readout.getByRole('checkbox', { name: 'Keep a minute at a time in Client frames' }).check();
  // Kept once the factory says so: the box is ticked as it is pressed, before the factory has answered.
  let kept = await asking('/client/frames/kept');
  for (let tries = 0; tries < 100 && !kept.kept; tries += 1) {
    await page.waitForTimeout(100);
    kept = await asking('/client/frames/kept');
  }
  expect(`the application project to keep them (${JSON.stringify(kept)})`, kept.kept === true && typeof kept.project === 'string');
  await page.evaluate(() => window.__meter.report());
  let row = null;
  for (let tries = 0; tries < 100 && !row; tries += 1) {
    const read = await asking(`/collections/${kept.project}/client-frames/records`).catch(() => null);
    row = (read?.records ?? read ?? [])[0] ?? null;
    if (!row) await page.waitForTimeout(100);
  }
  expect(`a row of Client frames (${JSON.stringify(row)})`, row !== null);
  const said = row.data ?? row;
  expect(`the row saying the engine and the window it ran in (${JSON.stringify(said)})`, /^Chromium \d+/.test(said.engine) && said.window === 'desktop' && typeof said.rest_middle === 'number' && /^\d{4}-\d\d-\d\d/.test(said.date));

  // ---- off from the readout: nothing runs again ----------------------------------------------------------------
  await readout.getByRole('button', { name: 'Stop measuring frames' }).click();
  await readout.waitFor({ state: 'detached' });
  const again = await atRest('off-again');
  expect(`nothing running once it is turned off (${JSON.stringify(again)})`, again.frames <= 5 && (await page.evaluate(() => window.__meter === undefined)));
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log('metered: off runs nothing, on shows the readout at under 1% of the page, kept as a row of Client frames');
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
