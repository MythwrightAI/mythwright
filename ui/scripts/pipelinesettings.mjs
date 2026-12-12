// The Pipelines page's head: its link, its pin and its gear, and what it made and how it is laid out in the panel its
// gear opens (card 883; the owner, 2026-12-03: "the two buttons on the left and the layout should be in the settings
// button and that should open a drawer"), by what the page shows and element boxes.
//
//   DAEMON=../target/debug/factory node scripts/pipelinesettings.mjs [out-dir]
//
// Ada's shop fills Build times and Merge trains from what a script says, and has a channel. The page's head holds its
// title, Copy link, Pin and the gear, called Settings to whoever points at it, and nothing else: no Smart connect…, no
// Layout, no switch; New is the table's, at the right of its row of filter, sort and search (card 1100). The gear opens the Tools panel beside the page, headed Settings as a
// table's is, the gear pressed while it is open: View settings first (Layout first among them, and nothing that is a
// table's of the daemon alone: no Dependencies, no Copy link to view), then Pipelines (New pipeline that fills a table,
// Smart connect…, and the ready-made Builds, tests and deploys while they are off, as New offers them), Project settings
// (Telemetry, Off: card 1191), Pin, and Activity last. Its Layout laid out as a graph draws the graph, and as a table again the
// table. New pipeline that fills a table opens its contract in the drawer, and the panel gives way to it (one at a
// time, card 881); Smart connect… does the same with its form; and a pipeline's row opened while the panel is open
// does too. And a channel's Tools panel is opened by the same gear, with no word beside it, called Settings to whoever
// points at it and Close settings while its panel is open. Pictures of the head and the panel, dark and (`SCHEME=light`) light. The environment variables are those
// of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { DRAWER_AT_REST } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { closeTools, detailGroups, detailLine, headButtons, openDetails, openLayout, toolsOf } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `pipelinesettings-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('blueprint', 'load', 'examples/insights/shaping.js');
  await cli('pipeline', 'set', 'shop', 'examples/insights/build-times.toml');
  await cli('pipeline', 'set', 'shop', 'examples/insights/merge-trains.toml');
  await cli('channel', 'create', 'yard', '--project', 'shop');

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
  const context = await browser.newContext({ viewport: { width: 1360, height: 900 }, colorScheme: scheme });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/#/pipelines/shop`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const list = page.locator('.view:not([hidden]) .pipelines-page');
  await list.locator('tr[data-row="fill:Build times"]').waitFor();
  const drawer = page.locator('.main > .drawer');

  // ── The head: its link, its pin and its gear, and nothing else ──
  const head = await headButtons(page);
  const acts = await page.locator('.view:not([hidden]) .view-head .head-acts button').evaluateAll((all) => all.map((one) => one.getAttribute('aria-label') ?? one.textContent.trim()));
  expect(`the head's right to hold Copy link, Pin and the gear alone, got ${acts.join(' | ')}`, acts.join(' | ') === 'Copy link | Pin | Page settings');
  expect(`no button of the head for Smart connect, the layout or a switch, got ${head.join(' | ')}`, !head.some((one) => /^(Smart connect|Layout|Builds, tests and deploys|Telemetry)/.test(one)));
  const news = await page.locator('.view:not([hidden]) .pipelines-page .view-new').evaluateAll((all) => all.map((one) => one.closest('.view-head') !== null && one.closest('.head-acts') === null));
  expect(`one New, the table's, beside its filter, sort and search, got ${JSON.stringify(news)}`, news.length === 1 && news[0]);
  // In the page's head, or over the drawer while the drawer is open beside it (card 1013).
  const gear = page.locator('.view:not([hidden]) .view-head .head-acts').getByRole('button', { name: 'Page settings', exact: true });
  expect(`the gear called Settings to whoever points at it, got ${await gear.getAttribute('title')}`, (await gear.getAttribute('title')) === 'Settings');
  await page.locator('.view:not([hidden]) .view-head').first().screenshot({ path: `${out}/pipelinesettings-1-head-${scheme}.png` });

  // ── The panel: the view's settings, then what the page makes, its pins and its project's Activity ──
  await openDetails(page);
  expect('the gear pressed while its panel is open', (await gear.getAttribute('aria-pressed')) === 'true');
  expect(`the panel headed Settings, got ${await toolsOf(page).locator('.tools-title').innerText()}`, (await toolsOf(page).locator('.tools-title').innerText()).trim() === 'Settings');
  // Telemetry is listed once the project's is read.
  await toolsOf(page).locator('.tools-group[data-heading="Project settings"]').waitFor();
  const groups = await detailGroups(page);
  const said = JSON.stringify(groups);
  const headings = groups.map((one) => one.heading);
  expect(`View settings, then Pipelines, then Project settings, then Pin, and Activity last, got ${headings.join(' | ')}`, headings.join(' | ') === 'View settings | Pipelines | Project settings | Pin | Activity');
  const view = groups[0].lines;
  expect(`Layout first among the view's settings, and nothing of a table of the daemon's alone, got ${said}`, view[0].startsWith('Layout') && !view.some((one) => /^(Dependencies|Copy link to view)/.test(one)));
  expect(`New pipeline that fills a table and Smart connect… under Pipelines, got ${said}`, groups[1].lines.join(' | ') === 'New pipeline that fills a table | Keep a table to its last days… | Smart connect… | Builds, tests and deploys');
  expect(`Telemetry, Off, under Project settings, got ${said}`, groups[2].lines.join(' | ') === 'Telemetry Off');
  expect(`the project's Activity and Measurements under Activity, got ${said}`, groups[4].lines.join(' | ') === 'Activity of Shop | Measurements of Shop');
  await page.mouse.move(0, 0);
  await page.screenshot({ path: `${out}/pipelinesettings-2-panel-${scheme}.png` });

  // ── Laid out from it: as a graph, and as a table again ──
  const layout = await openLayout(page);
  await layout.getByRole('radiogroup', { name: 'Laid out as' }).getByRole('radio', { name: /Graph/ }).click();
  await list.locator('.graph-stage').waitFor();
  await page.screenshot({ path: `${out}/pipelinesettings-3-graph-${scheme}.png` });
  await layout.getByRole('radiogroup', { name: 'Laid out as' }).getByRole('radio', { name: /Table/ }).click();
  await list.locator('tr[data-row="fill:Build times"]').waitFor();

  // ── What it makes opens in the drawer, the panel giving way to it ──
  await detailLine(page, 'New pipeline that fills a table');
  await page.locator(DRAWER_AT_REST).waitFor();
  await toolsOf(page).waitFor({ state: 'detached' });
  expect(`the drawer to say what it is, got ${await drawer.getAttribute('aria-label')}`, (await drawer.getAttribute('aria-label')) === 'New pipeline that fills a table');
  expect('the gear no longer pressed once the drawer took the panel’s place', (await gear.getAttribute('aria-pressed')) === 'false');
  await detailLine(page, 'Smart connect…');
  await drawer.locator('.connect-form, .connect-view').first().waitFor();
  await toolsOf(page).waitFor({ state: 'detached' });
  expect('one drawer, the panel put away', (await drawer.count()) === 1 && (await toolsOf(page).count()) === 0);
  // A pipeline's row opened while the panel is open, likewise.
  await openDetails(page);
  await drawer.waitFor({ state: 'detached' });
  await list.locator('tr[data-row="fill:Build times"] .cell-opens').click();
  await drawer.locator('.pipeline-about[data-fill="Build times"]').waitFor();
  await toolsOf(page).waitFor({ state: 'detached' });
  await page.mouse.move(0, 0);
  await page.screenshot({ path: `${out}/pipelinesettings-4-row-${scheme}.png` });
  await page.locator('.drawer .drawer-fold').click();
  await drawer.waitFor({ state: 'detached' });
  await openDetails(page);
  await closeTools(page);

  // ── A channel's Tools panel is opened by the same gear, with no word beside it ──
  await page.evaluate(() => (location.hash = ''));
  await unfoldChannels(page);
  const channels = page.getByRole('navigation', { name: 'Channels' });
  if ((await channels.count()) === 0) await page.locator('.rail').getByRole('button', { name: 'Channels', exact: true }).click();
  await channels.getByText('yard', { exact: true }).click();
  await page.getByRole('heading', { name: '# yard' }).waitFor();
  const channelGear = page.locator('.context-fold');
  const drawn = async () => ({ words: (await channelGear.innerText()).trim(), tip: await channelGear.getAttribute('title'), pressed: await channelGear.getAttribute('aria-pressed') });
  if ((await drawn()).pressed === 'true') await channelGear.click();
  await page.locator('.channel > .context').waitFor({ state: 'detached' });
  const closed = await drawn();
  expect(`the channel's gear, no word beside it, called Settings to whoever points at it, got ${JSON.stringify(closed)}`, closed.words === '' && closed.tip.startsWith('Settings'));
  await channelGear.click();
  await page.locator('.channel > .context[data-rest]').waitFor();
  expect(`the channel's gear, pressed while its panel is open, saying it closes it, got ${JSON.stringify(await drawn())}`, (await drawn()).tip === 'Close settings' && (await drawn()).pressed === 'true');
  await page.locator('.view:not([hidden]) .channel .view-head').first().screenshot({ path: `${out}/pipelinesettings-5-channel-gear-${scheme}.png` });

  if (problems.length) throw new Error(`the page reported errors: ${problems.join(' | ')}`);
  console.log(`pipelinesettings: the Pipelines page's head holds its link, pin and gear, and its settings are in the panel the gear opens (${scheme})`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill();
  await rm(data, { recursive: true, force: true });
  await rm(home, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
