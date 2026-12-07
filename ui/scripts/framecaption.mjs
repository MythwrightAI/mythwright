// A line of a document that is only a link to a project's page is drawn as that page in a frame, with the link's words
// as its caption over it (card 1016). The caption is underlined and looks like a link where it is pointed at, so pressed
// it opens what it links to: the page, run, in a tab of its own, as the frame's own Open in a tab does; and with Ctrl, in
// a tab of the browser's own. The note is LifeOS's daily note, a document of a project's library written by a blueprint,
// its weather a page of the project run in a frame (`?h=150`). At 1280 and at a phone's 390 across.
//
//   DAEMON=../target/debug/factory node scripts/framecaption.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'framecaption-data');
const home = join(out, 'framecaption-home');

/** The blueprint that writes the day's weather page and the note, as LifeOS's does: through the runner's file action. */
const DAILY = `
var meta = { name: "daily", takes: [{ name: "note", kind: "text" }, { name: "weather", kind: "text" }], does: ["fs.write"], ends: ["written"] };
function next(view) {
  if ((view.done || []).length) return { end: "written" };
  return { do: [
    { key: "weather", do: "fs.write", with: { path: "web/weather/2026-12-06.html", content: view.about.weather } },
    { key: "note", do: "fs.write", with: { path: "docs/days/sunday.md", content: view.about.note } },
  ] };
}
`;
const WEATHER = '<!doctype html><html><body style="margin:0;font:14px sans-serif;background:#123;color:#fff"><h1 style="margin:8px">Denver</h1><p style="margin:8px">High 41°F, low 19°F</p></body></html>';
const CAPTION = 'Weather: Denver, high 41°F, low 19°F';
const RUN = '/lifeos/run/web/weather/2026-12-06.html';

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
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const key = JSON.parse((await cli('key', 'caption', '--json')).stdout).token;
  const sent = async (path, body) => {
    const answer = await fetch(`${url}/api${path}`, { method: 'POST', body: JSON.stringify(body), headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' } });
    const said = await answer.json();
    if (!answer.ok) throw new Error(`POST ${path}: ${JSON.stringify(said)}`);
    return said;
  };
  await cli('project', 'create', '--bare', 'Lifeos');
  await cli('apply', 'std/docs', '--project', 'lifeos');
  const loaded = await sent('/blueprints', { source: DAILY, file: 'daily.js' });
  const note = ['# Sunday', '', `[${CAPTION}](${RUN}?h=150)`, '', 'Read: nothing yet.', ''].join('\n');
  const applied = await sent('/apply', { blueprint: `daily@${loaded.version}`, project: 'lifeos', params: { note, weather: WEATHER }, wait: true });
  if (applied.finished?.status !== 'ok') throw new Error(`the note was not written: ${JSON.stringify(applied)}`);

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const settled = () => page.waitForFunction(() => document.getAnimations().every((one) => one.effect?.getTiming().iterations === Infinity || one.playState !== 'running'));
  const writer = page.locator('.topic-page .ProseMirror');
  const caption = writer.locator('a[href]', { hasText: CAPTION });

  const atWidth = async (width) => {
    await page.goto(`${url}/lifeos/docs/days/sunday.md`);
    await writer.locator('p', { hasText: 'Read: nothing yet.' }).waitFor();
    // ---- the page in its frame, the link's words its caption over it --------------------------------------------------
    const among = writer.locator('.live-among');
    await among.locator('iframe').waitFor();
    await page.frameLocator('.ProseMirror .live-among iframe').locator('h1', { hasText: 'Denver' }).waitFor({ timeout: 15000 });
    await caption.waitFor();
    const [words, frame] = [await caption.boundingBox(), await among.boundingBox()];
    expect(`the caption over the frame (${JSON.stringify([words, frame])})`, words.y + words.height <= frame.y + 2);
    await caption.hover();
    await settled();
    expect('the caption drawn as a link where it is pointed at', (await caption.evaluate((link) => getComputedStyle(link).textDecorationLine)).includes('underline'));
    const shotOf = async (name) => {
      const box = await among.boundingBox();
      const top = Math.max(0, words.y - 40);
      await page.screenshot({ path: `${out}/framecaption-${name}-${width}.png`, clip: { x: 0, y: top, width, height: Math.min(860 - top, box.y + box.height - top + 30) } });
    };
    await shotOf('1-pointed');

    // ---- pressed, it opens the page it links to, run, in a tab of its own ----------------------------------------------
    const where = await caption.boundingBox();
    await page.mouse.click(where.x + 12, where.y + where.height / 2);
    await page.waitForFunction((run) => location.pathname === run, RUN, { timeout: 5000 }).catch(() => {
      throw new Error(`expected the caption pressed to open ${RUN}; the address stayed ${page.url()}`);
    });
    const shown = page.locator('.live-page');
    await shown.waitFor();
    await page.frameLocator('.live-page iframe').first().locator('h1', { hasText: 'Denver' }).waitFor({ timeout: 15000 });
    expect('no menu of an outside link for a page of the project', (await page.getByRole('menu').count()) === 0);
    await settled();
    await page.screenshot({ path: `${out}/framecaption-2-opened-${width}.png` });

    // ---- with Ctrl, in a tab of the browser's own -----------------------------------------------------------------------
    await page.goto(`${url}/lifeos/docs/days/sunday.md`);
    await caption.waitFor();
    const tab = context.waitForEvent('page');
    await page.keyboard.down('Control');
    await caption.click({ position: { x: 12, y: 6 } });
    await page.keyboard.up('Control');
    const apart = await tab;
    await apart.waitForLoadState();
    const at = new URL(apart.url()).pathname;
    await apart.close();
    expect(`Ctrl with a press opening the page in a browser tab (${at})`, at === RUN);
  };
  await atWidth(1280);
  await page.setViewportSize({ width: 390, height: 844 });
  await atWidth(390);
  if (problems.length) throw new Error(`the page said: ${problems.join(' | ')}`);
  console.log("framecaption: a note's line that is only a link to a project's page drawn as its frame with the caption over it, the caption a link, pressed opening the page run in a tab, with Ctrl in a browser tab, at 1280 and 390");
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
