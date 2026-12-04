// The » at the start of a channel's Tools panel's row of tabs, which folds the panel away (card 873,
// `views/context.tsx`), by element boxes and the styles the page computes.
//
//   DAEMON=../target/debug/factory node scripts/toolsaway.mjs [out-dir]
//
// Beside the channel yard at a desk's width, the panel's row begins with a »: before its first tab, whichever it is, on the
// tabs' line, inside the panel at its left, as big and as grey as the drawer's » and never the accent, its tip saying
// what it does with its keys. Pressed, the panel is folded away and the channel's Tools button says so; the keys bring
// it back, the » where it was. At a phone's width the panel lies over the channel and its row begins with the way back
// instead, with no ». The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `toolsaway-${process.pid}`;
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

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const yardId = JSON.parse((await cli('channel', 'create', 'yard', '--project', 'shop', '--json')).stdout).id;
  await cli('page', 'make', '--discussion', 'Palette', '--body', 'A paragraph.', '--json');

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
  const signedIn = async (how) => {
    const context = await browser.newContext({ colorScheme: scheme, ...how });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.shell').waitFor();
    return page;
  };
  /** How a button is drawn: its box, its words' colour, the accent's. */
  const drawnOf = (locator) =>
    locator.evaluate((one) => {
      const probe = document.createElement('span');
      probe.style.color = 'var(--accent)';
      document.body.append(probe);
      const accent = getComputedStyle(probe).color;
      probe.remove();
      const box = one.getBoundingClientRect();
      return { left: box.left, top: box.top, right: box.right, bottom: box.bottom, width: box.width, height: box.height, colour: getComputedStyle(one).color, ground: getComputedStyle(one).backgroundColor, accent, tip: one.getAttribute('title') };
    });

  // The drawer's », to be matched.
  const page = await signedIn({ viewport: { width: 1280, height: 860 } });
  await page.goto(`${url}/topic/Palette`);
  await page.locator('.topic-post .ProseMirror p', { hasText: 'A paragraph.' }).waitFor();
  await page.locator('.topic-top .topic-drawer-open').click();
  await page.mouse.move(0, 0);
  const drawers = await drawnOf(drawerAtRest(page).locator('.drawer-fold'));
  await page.locator('.drawer .drawer-fold').click();
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ── Beside yard: the » at the row's start ──────────────────────────────
  await page.goto(url);
  await page.locator('.rail').waitFor();
  await unfoldChannels(page);
  const yard = page.locator('.nav').getByText('yard', { exact: true });
  if ((await yard.count()) === 0) await page.locator('.rail').getByRole('button', { name: 'Channels', exact: true }).click();
  await yard.click();
  await page.getByRole('heading', { name: '# yard' }).waitFor();
  if ((await page.getByRole('complementary', { name: 'Tools' }).count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
  const tools = toolsAtRest(page);
  await tools.waitFor();
  const away = tools.locator('.context-tabs > button.context-fold-away');
  await away.waitFor();
  await page.mouse.move(0, 0);
  const fold = await drawnOf(away);
  const panel = await tools.evaluate((one) => one.getBoundingClientRect().toJSON());
  const first = await drawnOf(tools.locator('[role="tablist"] [role="tab"]').first());
  const firstName = (await tools.locator('[role="tablist"] [role="tab"]').first().innerText()).trim();
  const said = JSON.stringify({ fold, first, panel });
  expect(`the » before the first tab (${firstName}): ${said}`, firstName.length > 0 && fold.right <= first.left + 0.5);
  expect(`the » on the tabs' line: ${said}`, Math.abs((fold.top + fold.bottom) / 2 - (first.top + first.bottom) / 2) <= 2);
  expect(`the » inside the panel, at its left: ${said}`, fold.left >= panel.left && fold.left - panel.left <= 16 && fold.top >= panel.top && fold.bottom <= panel.bottom);
  expect(`the » as big and as grey as the drawer's, never the accent: ${JSON.stringify({ fold, drawers })}`, Math.abs(fold.width - drawers.width) <= 0.5 && Math.abs(fold.height - drawers.height) <= 0.5 && fold.colour === drawers.colour && fold.colour !== fold.accent && fold.ground === drawers.ground);
  expect(`its tip saying what it does and its keys, got ${fold.tip}`, /^Close the tools panel \(Ctrl Shift \\\)$/.test(fold.tip ?? ''));
  await page.screenshot({ path: `${out}/toolsaway-1-row-${scheme}.png`, clip: { x: Math.max(0, panel.left - 20), y: 30, width: Math.min(1280 - Math.max(0, panel.left - 20), 420), height: 90 } });

  // Pressed: folded away, the head's Tools button saying so; the keys bring it back with the » where it was.
  await away.click();
  await page.getByRole('complementary', { name: 'Tools' }).waitFor({ state: 'detached' });
  expect("the channel's Tools button not pressed once the panel is folded away", (await page.locator('.context-fold').getAttribute('aria-pressed')) === 'false');
  await page.locator('.composer textarea, .composer [contenteditable="true"]').first().click();
  await page.keyboard.press('Control+Shift+Backslash');
  await toolsAtRest(page).waitFor();
  const again = await drawnOf(toolsAtRest(page).locator('.context-tabs > button.context-fold-away'));
  expect(`the » where it was once the keys bring the panel back: ${JSON.stringify([fold, again])}`, Math.abs(again.left - fold.left) <= 0.5 && Math.abs(again.top - fold.top) <= 0.5);

  // ── A phone: the way back, and no » ────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await phone.goto(`${url}/channels/${encodeURIComponent(yardId)}`);
  await phone.getByRole('heading', { name: '# yard' }).waitFor();
  await phone.getByRole('button', { name: 'Expand the tools panel' }).tap();
  await toolsAtRest(phone).waitFor();
  expect('the way back at the row\'s start on a phone, and no »', (await toolsAtRest(phone).locator('.context-tabs > .context-away').count()) === 1 && (await toolsAtRest(phone).locator('.context-fold-away').count()) === 0);

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/toolsaway-failed-${nth}.png` }).catch(() => undefined);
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
