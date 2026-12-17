// System, the page the rail's gear opens (card 1116; the owner: "instead of settings call it system and move question
// mark to a settings group called version which shows all the details of the current install"): `views/settings.tsx`.
//
//   DAEMON=../target/debug/factory node scripts/system.mjs [out-dir]
//
// Ada opens the rail's gear: its tip says System, the page's title and its tab say System, and the address is
// `/system`. Its groups are Account, Workspace, Security, This machine, Developer and Version. Version shows what the install is:
// its version, where it runs, its data folder, the extensions installed, what's new in each release and the guides,
// each guide opening the page about the program at it. There is no ? at the top right any more; the palette's Open
// System at Version opens it. An address from before (`/settings`, `/settings/devices`) still opens System, and the
// address bar then says `/system/devices`. At a phone's 390 the Version section is whole, inside the screen, nothing
// over anything, and still no ?. Pictures are `system-*-<width>.png`. The environment variables are those of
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
const own = `system-${process.pid}`;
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

  // ── The rail's gear says System, and opens System at /system ──
  const gear = page.locator('.rail').getByRole('button', { name: 'System', exact: true });
  await gear.waitFor();
  expect(`the gear's tip to say System, got ${await gear.getAttribute('data-tip')}`, (await gear.getAttribute('data-tip')) === 'System');
  await gear.click();
  await page.getByRole('heading', { name: 'System', level: 1 }).waitFor();
  await page.waitForFunction(() => location.pathname.startsWith('/system'));
  const tabTitle = await page.locator('.panes > .tabs .tab[aria-selected="true"] .truncate').first().innerText();
  expect(`the tab called System, got ${tabTitle}`, tabTitle.trim() === 'System');

  // ── No ? at the top right ──
  expect('no Help button at the top right', (await page.locator('.tabs-help').count()) === 0);

  // ── Its groups, Version last ──
  const nav = page.locator('.settings-nav');
  const headings = await nav.locator('.settings-nav-heading').allInnerTexts();
  expect(`the groups Account, Workspace, Security, This machine, Developer and Version, got ${headings}`, JSON.stringify(headings) === JSON.stringify(['Account', 'Workspace', 'Security', 'This machine', 'Developer', 'Version']));

  // ── Version: what the install is ──
  await nav.locator('[data-section="version"]').click();
  const version = page.locator('.settings-shown[data-section="version"]');
  await version.waitFor();
  await page.waitForFunction(() => location.pathname === '/system/version');
  const meta = await page.evaluate(() => fetch('/api/meta').then((answer) => answer.json()));
  await version.locator('[data-fact="Version"]').waitFor();
  const said = await version.locator('[data-fact="Version"] dd').innerText();
  expect(`the version said, got ${said} for ${meta.version}`, said === meta.version);
  for (const fact of ['Runs from', 'Data folder']) await version.locator(`[data-fact="${fact}"]`).waitFor();
  await version.locator('[data-part="packages"]').waitFor();
  await version.getByRole('heading', { name: "What's new", level: 2 }).waitFor();
  await version.getByRole('button', { name: 'View all releases' }).waitFor();
  await version.getByRole('heading', { name: 'Guides', level: 2 }).waitFor();
  const guides = version.locator('[data-part="guides"] [data-guide]');
  await guides.first().waitFor();
  expect('the guides listed', (await guides.count()) > 2);
  await version.locator('[data-part="report"]').getByRole('button', { name: 'Copy' }).waitFor();
  const crowded = await pageCrowded(page, '.settings-page');
  expect(`nothing over anything at 1280: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/system-1-version-1280.png` });

  // A guide opens the page about the program at it.
  const guide = await guides.first().getAttribute('data-guide');
  await guides.first().click();
  await page.waitForFunction((name) => location.pathname === '/about' && location.hash === `#docs/${name}`, guide);
  await page.locator(`.about-read[data-reading="${guide}"]`).waitFor();

  // ── The palette's Open System at Version ──
  await page.mouse.click(1200, 120);
  await page.keyboard.press('Control+Shift+P');
  const palette = page.locator('.commands-dialog');
  await palette.waitFor();
  await palette.locator('.palette-input').fill('Open System at Version');
  await palette.locator('.command-line[data-command="system.version"]').waitFor();
  await page.keyboard.press('Enter');
  await page.locator('.settings-shown[data-section="version"]').waitFor();
  await page.waitForFunction(() => location.pathname === '/system/version');

  // ── An address from before still opens System, and the bar then says /system ──
  await page.goto(`${url}/settings`);
  await page.getByRole('heading', { name: 'System', level: 1 }).waitFor();
  await page.goto(`${url}/settings/devices`);
  await page.locator('.settings-shown[data-section="devices"]').waitFor();
  await page.waitForFunction(() => location.pathname === '/system/devices');
  await page.goto(`${url}/system/version`);
  await page.locator('.settings-shown[data-section="version"]').waitFor();

  // ── A phone's 390: Version whole, inside the screen, nothing over anything, no ? ──
  const phone = await browser.newContext({ storageState: await page.context().storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const small = await phone.newPage();
  small.on('pageerror', (err) => problems.push(err.message));
  await small.goto(`${url}/system/version`);
  const shownSmall = small.locator('.settings-shown[data-section="version"]');
  await shownSmall.locator('[data-fact="Version"]').waitFor();
  await small.getByRole('heading', { name: 'System', level: 1 }).waitFor();
  expect('the menu says Version', (await small.locator('.settings-menu select').inputValue()) === 'version');
  expect('no Help button on a phone', (await small.locator('.tabs-help').count()) === 0);
  const wide = await small.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing scrolling sideways at 390, got ${wide}`, wide <= 0);
  for (const at of [0, 400, 800, 1600]) {
    await shownSmall.evaluate((box, to) => (box.scrollTop = to), at);
    const crowdedSmall = await pageCrowded(small, '.settings-page');
    expect(`nothing over anything at 390 (scrolled ${at}): ${crowdedSmall.join('; ')}`, crowdedSmall.length === 0);
  }
  await shownSmall.evaluate((box) => (box.scrollTop = 0));
  await small.screenshot({ path: `${out}/system-2-version-390.png` });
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
console.log(`System at /system, its Version group with what the install is, and no ? at the top right; pictures are in ${out}`);
