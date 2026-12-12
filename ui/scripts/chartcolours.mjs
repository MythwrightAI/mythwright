// A chart coloured by a text column keeps each value's colour however its rows arrive (card 1198: Metrics' Rows a second,
// a line per Service, swapped blue and green from one look to the next, as the order its rows came in did). Two tables
// hold the same rows of two services, `api` and `web`, at the same moments, one written api first at each moment and
// the other web first; each is laid out by its pipeline's contract as a chart, a line per service. Held here, by the
// colour each line is drawn in (its computed stroke) and each legend key's:
//
//   - each service's line is the same colour in both charts, and the two services' colours differ;
//   - the legend names the services in the same order in both, each key the colour of its line.
//
//   DAEMON=../target/debug/factory node scripts/chartcolours.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs. Several may be run at once, each with a folder of its own
// under `out-dir`.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 1198) a chart coloured by a column of words keeps each value's colour however its rows arrive: two tables
// filled by pipelines whose contracts lay them out as a chart of rows a second over time, a line per service, holding
// the same rows of `api` and `web` at the same four moments, one written api first at each moment and the other web
// first; opened one after the other, each service's line drawn in the same colour in both (by its computed stroke),
// the two services apart, the legend naming them in the same order in both, each key the colour of its line (before,
// the newest row's service took the first colour, so the two swapped) (`chartcolours-1-rows-one-way.png`,
// `chartcolours-2-rows-other-way.png`). Run it with `SCHEME=light` too.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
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
const own = `chartcolours-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

/** A table of rows a second by service, filled from `topic`, laid out as a chart with a line per service. */
const contract = (name, fills, topic) => `name = "${name}"
fills = "${fills}"

[source]
kind = "event"
topic = "${topic}"

[sync]
when = "each"
history = true

[[fields]]
from = "title"
to = "title"
kind = "text"

[[fields]]
from = "date"
to = "date"
kind = "date"

[[fields]]
from = "service"
to = "service"
kind = "text"

[[fields]]
from = "rows_a_second"
to = "rows_a_second"
kind = "number"

[[views]]
name = "Over time"
layout = "chart"
chart = { kind = "lines", x = "date", y = ["rows_a_second"], colour = "service" }
`;

/** The two ways the same rows arrive: at each moment api first, or web first. */
const WAYS = [
  { table: 'Rows one way', fills: 'rows-one-way', topic: 'rows.one', first: ['api', 'web'] },
  { table: 'Rows other way', fills: 'rows-other-way', topic: 'rows.other', first: ['web', 'api'] },
];
const MOMENTS = [0, 1, 2, 3].map((nth) => `2026-12-0${5 + nth}T09:00:00+01:00`);
const RATE = { api: (nth) => 120 + nth * 10, web: (nth) => 60 + (nth % 2) * 15 };

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that nothing here reads or writes what a factory
// already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failure = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  for (const way of WAYS) {
    const file = join(home, `${way.fills}.toml`);
    await writeFile(file, contract(way.table, way.fills, way.topic));
    await cli('pipeline', 'set', 'shop', file);
    const key = JSON.parse((await cli('key', way.fills, '--scope', `emit:${way.topic}`, '--json')).stdout).token;
    for (const [nth, date] of MOMENTS.entries()) {
      for (const service of way.first) {
        const row = { title: `${service} at ${date}`, date, service, rows_a_second: RATE[service](nth) };
        const answer = await fetch(`${url}/api/emit/${way.topic}?from=meter`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify(row) });
        if (!answer.ok) throw new Error(`${way.topic} was refused: ${answer.status} ${await answer.text()}`);
      }
    }
  }

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
  if (await page.getByLabel('Email').count()) {
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  }
  await page.locator('.panes').waitFor();

  const chart = page.locator('.table-main .chart-layout');
  /** Opens a table from the side panel at its chart, and reads each line's colour and each legend key's. */
  const looked = async (way, nth) => {
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Shop', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await twist.click();
    await nav.locator('[data-project="shop"]').getByRole('button', { name: way.table, exact: true }).first().click();
    await page.getByRole('heading', { name: way.table, level: 1 }).waitFor();
    await chart.locator('.chart-legend[aria-label="Coloured by Service"]').waitFor();
    await page.waitForFunction(() => document.querySelectorAll('.table-main .chart-layout path.chart-line').length === 2);
    await page.screenshot({ path: `${out}/chartcolours-${nth}-${way.fills}.png` });
    const lines = Object.fromEntries(await chart.locator('path.chart-line').evaluateAll((all) => all.map((one) => [one.getAttribute('data-series'), getComputedStyle(one).stroke])));
    const legend = await chart.locator('.chart-legend li:not(.chart-legend-head)').evaluateAll((all) => all.map((one) => [one.textContent.trim(), getComputedStyle(one.querySelector('.chart-point')).fill]));
    return { lines, legend };
  };

  const seen = [];
  for (const [nth, way] of WAYS.entries()) seen.push(await looked(way, nth + 1));
  const [one, other] = seen;
  const said = JSON.stringify(seen);
  expect(`a line for api and for web in both charts, got ${said}`, seen.every((each) => each.lines.api && each.lines.web));
  expect(`the two services in colours of their own, got ${said}`, seen.every((each) => each.lines.api !== each.lines.web));
  expect(`each service's line the same colour however its rows arrived, got ${said}`, one.lines.api === other.lines.api && one.lines.web === other.lines.web);
  expect(`the legend the same in both, got ${said}`, JSON.stringify(one.legend) === JSON.stringify(other.legend));
  expect(`each legend key the colour of its line, got ${said}`, seen.every((each) => each.legend.every(([name, fill]) => each.lines[name] === fill)));

  await context.close();
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`chartcolours: two services charted from rows that arrived in opposite orders keep their colours, the legend alike; pictures are in ${out}`);
