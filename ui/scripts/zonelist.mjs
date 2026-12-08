// System › Time's list of zones (card 1117): the zone chosen marked by its ground alone, with no rule down its left,
// and the mark of the keyboard on a zone square, drawn inside the list where nothing cuts it off (`clocked.css`).
//
//   DAEMON=../target/debug/factory node scripts/zonelist.mjs [out-dir]
//
// Ada opens System › Time and finds zones by typing america. The chosen zone's line has its ground and no left border
// or rule; Tab from the box puts the keyboard on the first zone, whose mark is square, inside its line and inside the
// list. The same at a phone's 390. Pictures are `zonelist-*-<width>.png`. The environment variables are those of
// walkthrough.mjs.
import { spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `zonelist-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const { execFile } = await import('node:child_process');
const cli = (...args) => new Promise((done, failed) => execFile(binary, [...args, '--url', url], { cwd: repo, env }, (err, stdout) => (err ? failed(err) : done(stdout))));

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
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
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 } });
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  const look = async (on, width) => {
    const panel = on.locator('.clock-setting');
    await panel.waitFor();
    await panel.getByLabel('Find a zone').fill('america');
    await panel.locator('[data-zone]').first().waitFor();
    // The zone chosen (the browser's own, Ada having chosen none) among those found: Denver is one of america's.
    await panel.getByLabel('Find a zone').fill('denver');
    await panel.locator('[data-zone="America/Denver"]').click();
    await panel.getByLabel('Find a zone').fill('america');
    const chosen = panel.locator('li[aria-selected="true"] [data-zone]');
    await chosen.waitFor();
    const marked = await chosen.evaluate((one) => {
      const style = getComputedStyle(one);
      return { shadow: style.boxShadow, left: style.borderLeftWidth, leftStyle: style.borderLeftStyle, ground: style.backgroundColor };
    });
    expect(`no rule down the chosen zone's left at ${width}, got ${JSON.stringify(marked)}`, marked.shadow === 'none' && (marked.left === '0px' || marked.leftStyle === 'none'));
    expect(`the chosen zone marked by its ground at ${width}, got ${JSON.stringify(marked)}`, marked.ground !== 'rgba(0, 0, 0, 0)');
    // The keyboard on the first zone, from the box.
    await panel.getByLabel('Find a zone').focus();
    await on.keyboard.press('Tab');
    const focused = await on.evaluate(() => {
      const one = document.activeElement;
      const style = getComputedStyle(one);
      const box = one.getBoundingClientRect();
      const list = one.closest('.clock-zone-list').getBoundingClientRect();
      const offset = parseFloat(style.outlineOffset);
      const width = parseFloat(style.outlineWidth);
      // Where the mark is drawn: the line's box grown by the offset and the mark's width.
      const out = offset + width;
      return { zone: one.dataset.zone ?? null, visible: one.matches(':focus-visible'), outline: style.outlineStyle, radius: style.borderTopLeftRadius, corners: [style.borderTopRightRadius, style.borderBottomLeftRadius, style.borderBottomRightRadius], offset, width, inside: box.left - out >= list.left && box.right + out <= list.right };
    });
    expect(`the keyboard on a zone at ${width}, got ${JSON.stringify(focused)}`, focused.zone && focused.visible && focused.outline !== 'none');
    expect(`its mark square at ${width}, got ${JSON.stringify(focused)}`, focused.radius === '0px' && focused.corners.every((one) => one === '0px'));
    expect(`its mark inside the list, where nothing cuts it off, at ${width}, got ${JSON.stringify(focused)}`, focused.inside);
    await panel.scrollIntoViewIfNeeded();
    await on.screenshot({ path: `${out}/zonelist-${width}.png` });
  };

  await page.goto(`${url}/system/time`);
  await look(page, 1280);
  const phone = await browser.newContext({ storageState: await page.context().storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const small = await phone.newPage();
  small.on('pageerror', (err) => problems.push(err.message));
  await small.goto(`${url}/system/time`);
  await look(small, 390);
  await phone.close();

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`The zone chosen marked by its ground, no rule at its left, and the keyboard's mark square; pictures are in ${out}`);
