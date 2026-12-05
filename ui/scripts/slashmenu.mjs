// The `/` menu of a page's editor, by its boxes (card 841): the line the
// keys choose is always shown whole in it, down, up, Home and End; one line
// is lit at a time, whether the keys or the pointer chose it last; and it
// never scrolls sideways.
//
//   DAEMON=../target/debug/factory node scripts/slashmenu.mjs [out-dir]
//
// Ada's page has one paragraph. At its end she starts a line with `/`: the
// menu opens with its first line chosen and more lines than it shows. Down
// to its last line one press at a time, each chosen line is whole inside the
// menu, and the menu scrolled to show it; up again, the same; End and Home
// go to the last and the first, shown whole. The pointer moved over another
// line chooses it, the line the keys chose no longer lit: one line has the
// lit background. Its lines are no wider than it. Enter turns the line into
// what is chosen. The environment variables are those of walkthrough.mjs.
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
const own = `slashmenu-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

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
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', '--discussion', 'Blocks', '--body', 'The first paragraph.\n');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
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
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/topic/Blocks`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const writer = page.locator('.topic-post .ProseMirror');
  await writer.locator('p', { hasText: 'The first paragraph.' }).waitFor();
  await page.locator('.topic-doc-joining').waitFor({ state: 'detached' });

  // ── The menu, opened by `/` on a line of its own ────────────────────────
  await writer.locator('p', { hasText: 'The first paragraph.' }).click();
  await page.keyboard.press('End');
  await page.keyboard.press('Enter');
  await page.keyboard.type('/');
  const menu = page.locator('.block-menu:not([hidden])');
  await menu.waitFor();
  /** The menu's lines by their boxes, which is chosen and lit, and how the menu stands. */
  const read = () =>
    menu.evaluate((box) => {
      const frame = box.getBoundingClientRect();
      const lines = [...box.querySelectorAll('button')].map((line) => {
        const at = line.getBoundingClientRect();
        return { words: line.querySelector('strong').textContent, top: at.top, bottom: at.bottom, chosen: line.classList.contains('chosen'), lit: getComputedStyle(line).backgroundColor };
      });
      const clear = getComputedStyle(box).backgroundColor;
      return {
        top: frame.top + box.clientTop,
        bottom: frame.top + box.clientTop + box.clientHeight,
        lines,
        chosen: lines.findIndex((one) => one.chosen),
        litCount: lines.filter((one) => one.lit !== 'rgba(0, 0, 0, 0)' && one.lit !== clear).length,
        sideways: box.scrollWidth - box.clientWidth,
        scrollable: box.scrollHeight > box.clientHeight,
      };
    });
  const whole = (at) => {
    const line = at.lines[at.chosen];
    return line && line.top >= at.top - 0.5 && line.bottom <= at.bottom + 0.5;
  };
  const said = (at) => JSON.stringify({ chosen: at.chosen, top: at.top, bottom: at.bottom, line: at.lines[at.chosen], lit: at.litCount });
  let at = await read();
  expect(`more lines than the menu shows, got ${at.lines.length} lines`, at.scrollable);
  expect(`the first line chosen and alone lit, ${said(at)}`, at.chosen === 0 && at.litCount === 1);
  expect(`nothing wider than the menu, got ${at.sideways}`, at.sideways <= 0);
  const count = at.lines.length;

  // ── Down to the last line, and up again ─────────────────────────────────
  for (let nth = 1; nth < count; nth += 1) {
    await page.keyboard.press('ArrowDown');
    at = await read();
    expect(`line ${nth} chosen, whole in the menu and alone lit, ${said(at)}`, at.chosen === nth && whole(at) && at.litCount === 1);
  }
  await page.screenshot({ path: `${out}/slashmenu-1-last-${scheme}.png`, clip: await menu.evaluate((box) => {
    const { left, top, width, height } = box.getBoundingClientRect();
    return { x: left - 8, y: top - 8, width: width + 16, height: height + 16 };
  }) });
  for (let nth = count - 2; nth >= 0; nth -= 1) {
    await page.keyboard.press('ArrowUp');
    at = await read();
    expect(`line ${nth} chosen going up, whole in the menu, ${said(at)}`, at.chosen === nth && whole(at) && at.litCount === 1);
  }
  await page.keyboard.press('End');
  at = await read();
  expect(`End to the last line, whole, ${said(at)}`, at.chosen === count - 1 && whole(at));
  await page.keyboard.press('Home');
  at = await read();
  expect(`Home to the first line, whole, ${said(at)}`, at.chosen === 0 && whole(at));
  expect('the line still `/` and nothing more: Home and End were the menu\'s', (await writer.locator('p').last().textContent()) === '/');

  // ── The pointer chooses the line it moves over, and that alone is lit ──
  await page.keyboard.press('ArrowDown');
  const third = menu.locator('button').nth(2);
  const box = await third.boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 3 });
  at = await read();
  expect(`the line under the pointer chosen and alone lit, ${said(at)}`, at.chosen === 2 && at.litCount === 1);
  await page.keyboard.press('ArrowDown');
  at = await read();
  expect(`the keys going on from it, ${said(at)}`, at.chosen === 3 && at.litCount === 1);
  await page.screenshot({ path: `${out}/slashmenu-2-pointer-${scheme}.png` });

  // ── Enter turns the line into what is chosen ─────────────────────────────
  const chosenWords = at.lines[3].words;
  await page.keyboard.press('Enter');
  await menu.waitFor({ state: 'hidden' });
  expect(`the line turned into ${chosenWords}, nothing of the / left`, !(await writer.innerText()).includes('/'));

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/slashmenu-failed.png` }).catch(() => undefined);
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
