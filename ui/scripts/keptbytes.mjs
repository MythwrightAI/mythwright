// A topic's page written in place keeps every line nobody changed as it
// was, byte for byte, and saves nothing where nothing was typed
// (`write/kept.ts`, `views/topicdoc.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/keptbytes.mjs [out-dir]
//
// Ada's page says `~` here and there, a list begun with stars, a table, a
// backslash and an underscore in a word. She has it open in the editor and
// types nothing; from a terminal (`mw record set`) one line of it is given
// a link. The change comes into the editor, and the page saves nothing for
// it: no save is sent at all, there or as she leaves the tab and comes back,
// and the daemon keeps exactly what was set. She then types one word at the
// end of a paragraph, and another in the line with a `~` in it: what is
// saved is what was set with those words alone changed, every `~` as it
// was, not marked. The environment variables are those of walkthrough.mjs
// (`SCHEME`, `LOOK` among them).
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
const data = join(out, 'keptbytes-data');
const home = join(out, 'keptbytes-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const BODY = [
  '# The ledger',
  '',
  'About ~5 crates a day, ~6 at most, from the north_shed.',
  '',
  '* weighed in',
  '* weighed out',
  '',
  '| shed | crates |',
  '|---|---|',
  '| north | ~40 |',
  '',
  'Kept in C:\\sheds\\ledger, and nowhere else.',
  '',
  'See the shed log for the week.',
  '',
  'The ledger is closed.',
  '',
].join('\n');
const SET = BODY.replace('See the shed log for the week.', 'See the [shed log](https://example.org/log) for the week.');

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const ledger = JSON.parse((await cli('page', 'make', '--discussion', 'The ledger', '--body', BODY, '--json')).stdout).id;
  const other = JSON.parse((await cli('page', 'make', '--discussion', 'The sheds', '--body', 'Two sheds.\n', '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('page', 'show', ledger, '--json')).stdout).page?.data?.body ?? '';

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
  const shown = async (locator, what) => {
    await locator.waitFor({ timeout: 15000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  // Every save the page sends, as it sends it.
  const saves = [];
  page.on('request', (request) => {
    if (request.method() === 'PATCH' && /\/api\/topics\//.test(request.url())) saves.push(request.postData() ?? '');
  });
  await page.goto(`${url}/topic/The sheds`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'Two sheds' }), 'the other page, written in place');
  await page.evaluate((to) => (location.hash = to), `#/topic/${encodeURIComponent(ledger)}`);
  const writer = page.locator(`.topic-page[data-topic="${ledger}"] .topic-post .ProseMirror`);
  await shown(writer.locator('p', { hasText: 'The ledger is closed.' }), 'the ledger, written in place');
  const tab = (id) => page.locator(`.tab[data-key="topic:${id}"], .tab[data-key*="${id}"]`).first();

  // ── Changed from a terminal while nothing is typed ──────────────────────
  await cli('record', 'set', ledger, `body=${SET}`);
  await shown(writer.locator('a', { hasText: 'shed log' }), 'the link set from the terminal, in the editor');
  // Away to the other tab and back again.
  await tab(other).click();
  await shown(page.locator(`.topic-page[data-topic="${other}"] .topic-post .ProseMirror p`, { hasText: 'Two sheds' }), 'the other tab');
  await tab(ledger).click();
  await shown(writer.locator('a', { hasText: 'shed log' }), 'the ledger again, with the link');
  expect(`no save sent where nothing was typed, got ${JSON.stringify(saves)}`, saves.length === 0);
  expect(`the daemon to keep exactly what was set, got ${JSON.stringify(await bodyNow())}`, (await bodyNow()) === SET);
  await page.screenshot({ path: `${out}/keptbytes-01-set${looked}.png` });

  // ── One word typed: that word alone changes ─────────────────────────────
  /** The cursor at the end of the paragraph saying `words`, put there as she would: a press on it, then End. */
  const after = async (words) => {
    await writer.locator('p', { hasText: words }).click();
    await page.keyboard.press('End');
    // Typed once the cursor is there: an editor given the keyboard first puts its own cursor where it had it.
    await page.waitForFunction((words) => {
      const at = document.getSelection();
      const paragraph = at?.anchorNode?.parentElement?.closest('p');
      return at?.isCollapsed && paragraph?.textContent.includes(words) && at.anchorOffset === (at.anchorNode.textContent ?? '').length;
    }, words);
  };
  const kept = async (wanted, what) => {
    let body = '';
    for (let asked = 0; asked < 75; asked += 1) {
      body = await bodyNow();
      if (body === wanted) return;
      await page.evaluate(() => new Promise((then) => setTimeout(then, 200)));
    }
    const head = await page.locator('.topic-page-head').first().innerText().catch(() => '');
    throw new Error(`expected the daemon to keep ${what}:\n${JSON.stringify(wanted)}\ngot\n${JSON.stringify(body)}\n(saves sent ${saves.length}: ${saves.map((one) => one.slice(0, 80)).join(' | ')}; the head says ${JSON.stringify(head)})`);
  };
  // Typed once the room is joined: the editor drawn while it joins takes nothing typed.
  await page.locator('.topic-doc-joining').waitFor({ state: 'detached' });
  await after('The ledger is closed.');
  await page.keyboard.press('Backspace');
  await page.keyboard.type(' today.');
  const closed = SET.replace('The ledger is closed.', 'The ledger is closed today.');
  await kept(closed, 'what was set, with one word typed at the end of a paragraph');
  // In the line with a `~` in it: the line written again keeps its `~` as it was.
  await after('from the north_shed.');
  await page.keyboard.press('Backspace');
  await page.keyboard.type(', and back.');
  await kept(closed.replace('from the north_shed.', 'from the north_shed, and back.'), 'a `~` kept as it was in a line written again');
  expect('nothing marked that was not', !(await bodyNow()).includes('\\~'));
  await page.screenshot({ path: `${out}/keptbytes-02-typed${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/keptbytes-failed${looked}.png` }).catch(() => undefined);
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
