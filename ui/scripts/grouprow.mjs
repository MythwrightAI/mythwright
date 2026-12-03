// A channel group's name lines up with the channels above it (card 846): in
// the side panel's Channels, a group's name begins where the `#` of a channel
// in no group begins, and its fold box is where the channels' fold boxes are,
// at every size of text and density (`grouped.tsx`, `grouped.css`).
//
//   DAEMON=../target/debug/factory node scripts/grouprow.mjs [out-dir]
//
// Ada has two channels in no group and a group, LifeOS, with a third in it.
// Held by the boxes of the text itself (a range over the `#` and over the
// group's name, not their elements), at each size and density a look may say.
// Run it with `SCHEME=light` too. The environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'grouprow-data');
const home = join(out, 'grouprow-home');
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  for (const name of ['lane-test', 'self-education', 'lifeos']) await cli('channel', 'create', name);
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
  page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme })).newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const rail = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  const panel = page.getByRole('navigation', { name: 'Channels' });
  await panel.waitFor();
  await unfoldChannels(page);

  // LifeOS, made from the panel's head, and #lifeos put in it by the button at the end of its row.
  await page.getByRole('button', { name: 'New group' }).click();
  await page.getByLabel('Name').fill('LifeOS');
  await page.getByRole('button', { name: 'Create', exact: true }).click();
  await page.getByRole('dialog').waitFor({ state: 'detached' });
  const row = (name) => panel.locator('.grouped-channel', { has: page.getByRole('button', { name: `# ${name}`, exact: true }) });
  await row('lifeos').hover();
  await page.getByRole('button', { name: 'More for #lifeos' }).click();
  const menu = page.getByRole('menu');
  await menu.getByText('LifeOS', { exact: true }).click();
  await menu.waitFor({ state: 'detached' });
  const unfold = panel.getByRole('button', { name: 'Unfold LifeOS' });
  if ((await unfold.count()) > 0) await unfold.click();
  await panel.locator('.grouped .grouped-channel').waitFor();

  /** Where the text begins: of each `#` of a channel in no group, of the group's name, and the fold boxes of both. */
  const lines = () =>
    panel.evaluate((nav) => {
      const textAt = (element) => {
        const text = [...element.childNodes].find((one) => one.nodeType === Node.TEXT_NODE && one.textContent.trim());
        if (!text) return null;
        const range = document.createRange();
        range.selectNodeContents(text);
        return range.getBoundingClientRect().left;
      };
      const loose = [...nav.querySelectorAll('.grouped-loose .grouped-channel > div > .nav-row')];
      const group = nav.querySelector('.grouped:not(.pinned) > .group-row');
      return {
        hashes: loose.map((one) => textAt(one.querySelector('.nav-item > .glyph'))),
        twists: loose.map((one) => one.querySelector('.nav-twist').getBoundingClientRect().left),
        name: textAt(group.querySelector('.group-name .truncate')),
        twist: group.querySelector('.nav-twist').getBoundingClientRect().left,
      };
    });
  const SIZES = ['0.9', '1', '1.1', '1.2'];
  const DENSITIES = ['0.8', '1', '1.25'];
  for (const size of SIZES) {
    for (const density of DENSITIES) {
      await page.evaluate(([size, density]) => {
        document.documentElement.style.setProperty('--size', size);
        document.documentElement.style.setProperty('--density', density);
      }, [size, density]);
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
      const at = await lines();
      const said = `at size ${size} and density ${density}, got ${JSON.stringify(at)}`;
      expect(`two channels in no group, each with its #, ${said}`, at.hashes.length === 2 && at.hashes.every((one) => one !== null));
      expect(`LifeOS to begin where the # of the channels above it begins, ${said}`, at.hashes.every((one) => Math.abs(one - at.name) <= 0.5));
      expect(`its fold box where theirs are, ${said}`, at.twists.every((one) => Math.abs(one - at.twist) <= 0.5));
      if (size === '1' && density === '1') await panel.screenshot({ path: `${out}/grouprow-1-lined-up-${scheme}.png` });
    }
  }
  console.log('grouprow: a group’s name begins where the # of the channels above it does, at every size and density');
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/grouprow-0-failed.png` }).catch(() => {});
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
