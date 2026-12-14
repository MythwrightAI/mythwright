// A block's hidden tests (`views/ranblock.tsx`, `coderun.ts`, the daemon's `ran::tested`): a challenge whose fence
// names them (```` ```python tests=rate ````).
//
// Running blocks turned on from the terminal, the owner, who may change the page, finds under the block its tests
// folded as Tests (hidden), none kept yet; writes them there and saves them; Run says one of three passed and what
// the two that failed said, and nothing of the tests' source; the block made right and run again by its command
// says all three passed; tests that print nothing of their own, failed, say the assertion's message with the
// traceback's line of the tests hidden. Somebody who may only read the page is shown no tests, and their page never
// asks for them. Dark, light, and at 390 px each block's place inside the window. Where the system holds no wall,
// the check says so and stops.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a block's hidden tests (card 750): a challenge whose fence says `tests=rate`, running blocks on from the
// terminal; for whoever may change the page its tests folded under the block as Tests (hidden), none kept yet,
// written and saved there; Run saying one of three hidden tests passed with what the two that failed said and
// nothing of the tests' source under it; the block made right as it is written and run by Ctrl, Shift and Enter,
// all three; tests that print nothing of their own failed with the assertion's message, the traceback's line of
// them said as hidden; somebody who may only read shown no tests, their page never asking for them; light, and at
// 390 px dark and light, the block's tests and run inside the window. Skips, saying so, where the system holds no
// wall.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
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
const data = join(out, 'hiddentests-data');
const home = join(out, 'hiddentests-home');
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

/** What only the tests say: never on a page whoever may only read it is shown, nor under a run. */
const MARK = 'kept-from-readers-5521';
const BODY = ['Write `rate(d)`, twice `d`.', '```python tests=rate\ndef rate(d):\n    return 0\n```'].join('\n\n');
const COUNTED = [
  'def check(name, got, want):',
  "    print(('ok - ' if got == want else 'not ok - ') + name + ('' if got == want else f': got {got}, want {want}'))",
  '',
  `print('1..3')  # ${MARK}`,
  "check('rate(1) is 2', rate(1), 2)",
  "check('rate(2) is 4', rate(2), 4)",
  "check('rate(0) is 0', rate(0), 0)",
].join('\n');
const ASSERTED = `assert rate(5) == 11, 'rate(5) should be 11'  # ${MARK}`;

const place = (page) => page.locator('.topic-post .code-run[data-block="0"]');
/** Writes `tests` into the block's folded tests and saves them, once they are saved. */
const keep = async (page, tests) => {
  const folded = place(page).locator('details.code-tests');
  if (!(await folded.evaluate((one) => one.open))) await folded.locator('summary').click();
  await folded.locator('textarea').fill(tests);
  await folded.getByRole('button', { name: 'Save tests' }).click();
  await folded.getByRole('button', { name: 'Save tests' }).and(page.locator('[disabled]')).waitFor();
  await folded.locator('summary', { hasText: 'Ada' }).waitFor();
};
/** Runs the block by its Run, and waits for what its tests came to to say `words`. */
const ran = async (page, words, press = true) => {
  const was = await place(page).locator('.code-run-ended').textContent().catch(() => '');
  if (press) await place(page).getByRole('button', { name: 'Run', exact: true }).click();
  // A run is the daemon's, behind the wall, as long as that takes; a new run says another moment it ended.
  await place(page).locator('.code-run-tests-said', { hasText: words }).waitFor({ timeout: 60_000 });
  return was;
};

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'Rates', '--body', BODY);
  await cli('code', 'on');
  const status = JSON.parse((await cli('code', '--json')).stdout);
  if (status.wall?.held !== true) {
    console.log(`hiddentests: skipped, this system holds no wall (${status.wall?.why})`);
    process.exit(0);
  }

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const asked = [];
  /** A page signed in as Ada; one that `reads` is told she holds no `records:write`, as one who may only read. */
  const signedIn = async (viewport, scheme = 'dark', reads = false, more = {}) => {
    const page = await (await browser.newContext({ viewport, colorScheme: scheme, ...more })).newPage();
    page.on('pageerror', (err) => problems.push(`${err.message} ${process.env.STACKS ? err.stack : ''}`));
    if (reads) {
      page.on('request', (request) => request.url().includes('/api/code/tests') && asked.push(request.url()));
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read', 'themes:read']);
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  const openPage = async (page, phone = false) => {
    if (phone) await page.keyboard.press('Alt+2');
    else {
      const rail = page.locator('.rail').getByRole('button', { name: 'Pages', exact: true });
      if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
    }
    await page.getByRole('navigation', { name: 'Pages', exact: true }).getByText('Rates', { exact: true }).click();
    if (phone) {
      if ((await page.locator('.sidebar').count()) > 0) await page.keyboard.press('Control+\\');
      await page.locator('.sidebar').waitFor({ state: 'detached' });
      await sideSettled(page);
    }
  };
  const page = await signedIn({ width: 1280, height: 860 });
  globalThis.lastPage = page;

  // ── Whoever may change the page finds its tests folded under the block, none kept yet ──
  await openPage(page);
  const folded = place(page).locator('details.code-tests');
  await folded.waitFor();
  expect('the tests folded at first', !(await folded.evaluate((one) => one.open)));
  const summary = await folded.locator('summary').textContent();
  expect(`the fold called Tests (hidden), none kept yet, got ${summary}`, summary.startsWith('Tests (hidden)') && summary.includes('none kept yet'));

  // ── Written there and saved, then Run: one of three, and what the two said ──
  await keep(page, COUNTED);
  await ran(page, '1 of 3 hidden tests passed');
  const failures = await place(page).locator('.code-run-tests-failed li').allTextContents();
  expect(`what the two that failed said, got ${JSON.stringify(failures)}`, JSON.stringify(failures) === JSON.stringify(['rate(1) is 2: got 0, want 2', 'rate(2) is 4: got 0, want 4']));
  const under = await place(page).locator('.code-run-out').textContent();
  expect(`nothing of the tests' source under the run, got ${under}`, !under.includes(MARK) && !under.includes('def check'));
  // Folded again, the tests are out of sight.
  await folded.locator('summary').click();
  await page.screenshot({ path: `${out}/hiddentests-1-failed-dark.png` });

  // ── Made right as it is written, and run by its command: all three ──
  // The caret put at the end of the block, the last of the page, by a press in it and Ctrl and End, as a person does;
  // typed only once the caret stands after the block's last letter.
  const code = page.locator('.topic-post .ProseMirror pre').first();
  await code.click();
  await page.keyboard.press('Control+End');
  await page.waitForFunction(() => {
    const pre = document.querySelector('.topic-post .ProseMirror pre');
    const at = document.getSelection();
    if (!pre || !at?.isCollapsed || !at.focusNode || !pre.contains(at.focusNode)) return false;
    const before = document.createRange();
    before.setStart(pre, 0);
    before.setEnd(at.focusNode, at.focusOffset);
    return before.toString().trimEnd().length === pre.textContent.trimEnd().length;
  });
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  await page.keyboard.press('Enter');
  await page.keyboard.type('rate = lambda d: 2 * d');
  await place(page).locator('.code-run-stale').waitFor();
  await page.keyboard.press('Control+Shift+Enter');
  await ran(page, 'All 3 hidden tests passed', false);
  expect('nothing failed', (await place(page).locator('.code-run-tests-failed').count()) === 0);
  await page.screenshot({ path: `${out}/hiddentests-2-passed-dark.png` });

  // ── Tests that print nothing of their own: failed, the assertion's message, the traceback's line of them hidden ──
  await keep(page, ASSERTED);
  await ran(page, 'The hidden tests failed');
  const message = await place(page).locator('.code-run-tests-failed li').allTextContents();
  expect(`the assertion's message, got ${JSON.stringify(message)}`, JSON.stringify(message) === JSON.stringify(['AssertionError: rate(5) should be 11']));
  const errors = await place(page).locator('.code-run-errors').textContent();
  expect(`the traceback's line of the tests hidden, got ${errors}`, errors.includes('(a line of the hidden tests)') && !errors.includes(MARK));

  // ── Somebody who may only read: no tests, and never asked for ──
  const reader = await signedIn({ width: 1280, height: 860 }, 'dark', true);
  await openPage(reader);
  await reader.locator('.topic-post .topic-doc-read', { hasText: 'Write' }).waitFor();
  await reader.locator('.topic-post .topic-doc-read pre').first().waitFor();
  expect('no tests shown to a reader', (await reader.locator('.code-tests').count()) === 0);
  expect('nothing of the tests on the reader’s page', !(await reader.evaluate(() => document.body.innerText)).includes(MARK));
  expect(`the reader's page never asking for the tests, got ${asked.join(', ')}`, asked.length === 0);
  await reader.screenshot({ path: `${out}/hiddentests-3-reader-dark.png` });
  await reader.context().close();

  // ── Light, and at 390 px dark and light: the block's place, its tests and its run inside the window ──
  for (const [viewport, scheme, name] of [
    [{ width: 1280, height: 860 }, 'light', 'hiddentests-4-light'],
    [{ width: 390, height: 844 }, 'dark', 'hiddentests-5-phone-dark'],
    [{ width: 390, height: 844 }, 'light', 'hiddentests-6-phone-light'],
  ]) {
    const phone = viewport.width < 600;
    const other = await signedIn(viewport, scheme, false, phone ? { hasTouch: true, isMobile: true } : {});
    await openPage(other, phone);
    await place(other).locator('.code-run-tests-said', { hasText: 'The hidden tests failed' }).waitFor({ timeout: 60_000 });
    await place(other).locator('details.code-tests summary').click();
    await place(other).locator('details.code-tests textarea').waitFor();
    await place(other).scrollIntoViewIfNeeded();
    const fits = await other.evaluate(() => {
      const width = document.documentElement.clientWidth;
      const boxes = ['.code-run', '.code-tests', '.code-tests textarea', '.code-run-tests'].map((one) => document.querySelector(`.topic-post ${one}`)?.getBoundingClientRect());
      return boxes.every((box) => box && box.width > 0 && box.left >= 0 && box.right <= width) && document.documentElement.scrollWidth <= width + 1;
    });
    expect(`the block's tests and run inside the window (${name})`, fits);
    await other.screenshot({ path: `${out}/${name}.png` });
    await other.context().close();
  }
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
  await globalThis.lastPage?.screenshot({ path: `${out}/hiddentests-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('hiddentests: folded under the block for whoever may change the page, written and saved there; one of three passed with what failed and no line of the tests; made right, all three; an assertion failed with its message and its line hidden; nothing for a reader, never asked; light and 390 px');
