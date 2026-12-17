// A channel's messages never scroll sideways (the owner: "getting a weird horizontal scroll here", the
// list wider than its pane, and with the side panel open its messages cut off on the left). An agent's message that
// holds a table of files wider than the channel, and one with a document attached by a long name, made each message's
// column as wide as what it held, and the list scrolled across. Each message is now as wide as the list, a table
// wider than that scrolling in its own box (`prosetables.css`).
//
// A channel of a few dozen messages with the Tools panel open, at 1280: the side panel open, closed and opened again,
// and at each the list as wide as what it holds, scrolled nowhere across, each message inside it, the table's own box
// inside it and scrolling across instead, and nothing of the page scrolled sideways. Then at a phone's 390.
// Pictures `channelsideways-1-side-open-1280.png`, `-2-side-closed-1280.png`, `-3-phone-390.png`.
//
//   DAEMON=../target/debug/factory node scripts/channelsideways.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'channelsideways-data');
const home = join(out, 'channelsideways-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** A table of files as an agent writes one in a channel: each cell a path or a word no line may break. */
const TABLE = [
  'The files for the change:',
  '',
  '| file | what it holds | its test | where it runs |',
  '| --- | --- | --- | --- |',
  '| crates/host/src/protocol.rs | crates/host/src/serve.rs | crates/host/tests/host.rs | web/src/audio/worklet-adapter.ts |',
  '| crates/audio/src/player-boundary.rs | crates/mix/src/measurement-window.rs | crates/mix/tests/measured.rs | web/src/audio/page-adapter.ts |',
].join('\n');
const LONG_NAME = 'next-audio-commit5-bounded-player-boundary-and-browser-output-design.md';

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('channel', 'create', 'general');
  const general = JSON.parse((await cli('channel', 'list', '--json')).stdout).channels.find((one) => one.name === 'general').id;
  const file = join(home, LONG_NAME);
  await writeFile(file, `# Design\n\n${'What it pays and what it refuses. '.repeat(40)}\n`);
  for (let at = 0; at < 12; at += 1) await cli('post', 'general', `Earlier ${at}: ${'words of a message that wraps across its line as it should '.repeat(3)}`);
  await cli('post', 'general', TABLE);
  await cli('post', 'general', 'The design, attached.', '--attach', file);
  for (let at = 0; at < 6; at += 1) await cli('post', 'general', `Later ${at}: ${'a short reply '.repeat(2 + at)}`);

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
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await page.goto(`${url}/channels/${encodeURIComponent(general)}`);
  const list = page.locator('.channel > .split .messages');
  await list.locator('.message', { hasText: 'Later 5' }).waitFor();
  await list.locator('.message .prose-table').waitFor();
  await list.locator('.message', { hasText: LONG_NAME }).waitFor();
  const frames = () => page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));

  // The Tools panel open beside the channel, as the owner had it.
  const gear = page.locator('.context-fold');
  if ((await gear.getAttribute('aria-expanded')) !== 'true') await gear.click();
  await page.locator('.channel > .context[data-rest]').waitFor();

  /** What is across the list and the page: each overflow, each scroll across, and each message's box against the list's. */
  const across = () =>
    page.evaluate(() => {
      const list = document.querySelector('.channel > .split .messages');
      const box = list.getBoundingClientRect();
      const scrolled = [];
      for (let el = list; el; el = el.parentElement) if (el.scrollLeft !== 0) scrolled.push(`${el.tagName.toLowerCase()}.${[...el.classList].join('.')} ${el.scrollLeft}`);
      const outside = [...list.querySelectorAll(':scope > .message')]
        .map((one) => ({ one, at: one.getBoundingClientRect(), wide: one.scrollWidth - one.clientWidth }))
        .filter(({ at, wide }) => at.left < box.left - 0.5 || at.right > box.right + 0.5 || wide > 1)
        .map(({ one, at, wide }) => `${one.textContent.slice(0, 30)} ${Math.round(at.left)}..${Math.round(at.right)} over by ${wide}`);
      const table = list.querySelector('.message .prose-table-box');
      const tableAt = table.getBoundingClientRect();
      const page = document.scrollingElement;
      return {
        list: { left: Math.round(box.left), right: Math.round(box.right), client: list.clientWidth, scroll: list.scrollWidth },
        page: { client: page.clientWidth, scroll: page.scrollWidth },
        scrolled,
        outside,
        table: { left: Math.round(tableAt.left), right: Math.round(tableAt.right), client: table.clientWidth, scroll: table.scrollWidth },
      };
    });
  const inPane = async (when) => {
    await frames();
    const seen = await across();
    const said = `${when}: ${JSON.stringify(seen)}`;
    expect(`the list scrolling nowhere across, ${said}`, seen.list.scroll <= seen.list.client);
    expect(`nothing of the page scrolled sideways, ${said}`, seen.scrolled.length === 0 && seen.page.scroll <= seen.page.client);
    expect(`each message within the list, ${said}`, seen.outside.length === 0);
    expect(`the table's box within the list, ${said}`, seen.table.left >= seen.list.left - 0.5 && seen.table.right <= seen.list.right + 0.5);
    return seen;
  };
  const shot = async (name) => {
    await list.evaluate((one) => (one.scrollTop = one.scrollHeight));
    await frames();
    await page.screenshot({ path: `${out}/channelsideways-${name}.png` });
  };

  // ---- the side panel open, as it is at the first start -----------------------------------------------------------
  await sideSettled(page);
  expect('the side panel open', (await page.locator('.shell > .sidebar').count()) === 1);
  await shot('1-side-open-1280');
  const open = await inPane('the side panel open at 1280');
  expect(`the table wider than its room scrolling across in its own box (${JSON.stringify(open.table)})`, open.table.scroll > open.table.client);

  // ---- closed, then open again ------------------------------------------------------------------------------------
  await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).first().click();
  await sideSettled(page);
  await page.locator('.shell.side-closed').waitFor();
  await shot('2-side-closed-1280');
  await inPane('the side panel closed at 1280');
  await page.getByRole('button', { name: 'Expand the side panel', exact: true }).first().click();
  await sideSettled(page);
  await inPane('the side panel opened again at 1280');

  // ---- the newest message reached by the keyboard's End: nothing moves across -------------------------------------
  await list.focus();
  await page.keyboard.press('End');
  await page.keyboard.press('ArrowRight');
  await inPane('End and the right arrow pressed in the list');

  // ---- on a phone, where the Tools panel lies over the channel: put away first -------------------------------------
  await page.getByRole('button', { name: 'Collapse the tools panel', exact: true }).click();
  await page.locator('.channel > .context').waitFor({ state: 'detached' });
  await page.setViewportSize({ width: 390, height: 844 });
  await sideSettled(page);
  const fold = page.getByRole('button', { name: 'Collapse the side panel', exact: true });
  if (await fold.first().isVisible().catch(() => false)) {
    await fold.first().click();
    await sideSettled(page);
  }
  await list.locator('.message', { hasText: 'Later 5' }).waitFor();
  await shot('3-phone-390');
  const phone = await across();
  const said = JSON.stringify(phone);
  expect(`the list scrolling nowhere across on a phone, ${said}`, phone.list.scroll <= phone.list.client);
  expect(`each message within the list on a phone, ${said}`, phone.outside.length === 0);
  expect(`nothing of the page scrolled sideways on a phone, ${said}`, phone.scrolled.length === 0 && phone.page.scroll <= phone.page.client);
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log('channelsideways: the list as wide as its pane with the side panel open, closed and opened again and on a phone, each message inside it, a wide table scrolling in its own box');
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
