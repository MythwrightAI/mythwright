// System's Hotkeys (card 1118; the owner: "change keys to hotkeys"): the section of every command and its keys,
// `views/keys.tsx`, called Keys until then.
//
//   DAEMON=../target/debug/factory node scripts/hotkeys.mjs [out-dir]
//
// Ada opens System: the list names Hotkeys (and no Keys), pressed it shows its head Hotkeys with its line, and the
// address says `/system/hotkeys`. The addresses from before (`/settings/keys`, `/system/keys`) open it, the bar then
// saying `/system/hotkeys`. The palette's Open System at Hotkeys opens it. At a phone's 390 the menu says Hotkeys and
// the section is inside the screen, nothing over anything. Pictures are `hotkeys-*-<width>.png`. The environment
// variables are those of walkthrough.mjs.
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
const own = `hotkeys-${process.pid}`;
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

  // ── System's list names Hotkeys, and no Keys ──
  await page.locator('.rail').getByRole('button', { name: 'System', exact: true }).click();
  const nav = page.locator('.settings-nav');
  await nav.waitFor();
  const items = (await nav.locator('.settings-nav-item').allInnerTexts()).map((one) => one.trim());
  expect(`Hotkeys listed and Keys not, got ${items}`, items.includes('Hotkeys') && !items.includes('Keys'));
  await nav.getByRole('button', { name: 'Hotkeys', exact: true }).click();
  const shown = page.locator('.settings-shown[data-section="hotkeys"]');
  await shown.waitFor();
  await page.waitForFunction(() => location.pathname === '/system/hotkeys');
  const head = shown.locator('.keys-panel > .panel-head');
  expect(`its head to say Hotkeys, got ${await head.locator('h2').innerText()}`, (await head.locator('h2').innerText()).trim() === 'Hotkeys');
  const line = (await head.locator('.muted').innerText()).trim();
  expect(`its line to say hotkeys, got ${line}`, /hotkeys/i.test(line));
  const crowded = await pageCrowded(page, '.settings-page');
  expect(`nothing over anything at 1280: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/hotkeys-1-1280.png` });

  // ── The addresses from before open it, and the bar then says /system/hotkeys ──
  for (const from of ['/settings/keys', '/system/keys']) {
    await page.goto(`${url}${from}`);
    await page.locator('.settings-shown[data-section="hotkeys"]').waitFor();
    await page.waitForFunction(() => location.pathname === '/system/hotkeys');
  }

  // ── The palette's Open System at Hotkeys ──
  await page.locator('.rail').getByRole('button', { name: 'System', exact: true }).click();
  await nav.locator('[data-section="appearance"]').click();
  await page.locator('.settings-shown[data-section="appearance"]').waitFor();
  await page.mouse.click(1200, 120);
  await page.keyboard.press('Control+Shift+P');
  const palette = page.locator('.commands-dialog');
  await palette.waitFor();
  await palette.locator('.palette-input').fill('Open System at Hotkeys');
  const command = palette.locator('.command-line[data-command="settings.keys"]');
  await command.waitFor();
  expect(`the command called Open System at Hotkeys, got ${await command.innerText()}`, (await command.innerText()).includes('Open System at Hotkeys'));
  await page.keyboard.press('Enter');
  await page.locator('.settings-shown[data-section="hotkeys"]').waitFor();

  // ── A phone's 390: the menu says Hotkeys, the section inside the screen ──
  const phone = await browser.newContext({ storageState: await page.context().storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const small = await phone.newPage();
  small.on('pageerror', (err) => problems.push(err.message));
  await small.goto(`${url}/system/hotkeys`);
  await small.locator('.settings-shown[data-section="hotkeys"] .keys-panel').waitFor();
  const option = await small.locator('.settings-menu select option:checked').innerText();
  expect(`the menu says Hotkeys, got ${option}`, option.trim() === 'Hotkeys');
  const wide = await small.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing scrolling sideways at 390, got ${wide}`, wide <= 0);
  const crowdedSmall = await pageCrowded(small, '.settings-page');
  expect(`nothing over anything at 390: ${crowdedSmall.join('; ')}`, crowdedSmall.length === 0);
  await small.screenshot({ path: `${out}/hotkeys-2-390.png` });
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
console.log(`System's Hotkeys, at /system/hotkeys and from the addresses before; pictures are in ${out}`);
