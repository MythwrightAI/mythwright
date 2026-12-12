// A page's blocks of code, run (`views/ranblock.tsx`, `coderun.ts`, the daemon's `ran`), off until it is turned on.
//
// Off, a topic's page with blocks of code in it has no Run anywhere, and the terminal's `code` says it is off. Turned
// on in Settings › Code blocks (which installs the package that came with the program and says the runners), a
// python block and a C block each have Run, and what each printed comes under it with how it ended; a block changed
// says its run was of the text before, and the command (Ctrl, Shift and Enter) runs it again as it is now; a block
// that never ends is stopped at its time with a sentence; a language whose toolchain is not on the machine (cuda,
// here, with no nvcc) has no Run and says why when asked. Turned off from the terminal, the Runs go. Pictures dark
// and light, and at 390 px. The daemon holds the system's wall, as a factory does unless told otherwise; where the
// system holds none, the check says so and stops.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// running a page's blocks of code, off until turned on: off, a topic with blocks has no Run anywhere and the
// terminal's `code` says it is off; turned on in System › Code blocks (the runners listed, cuda said to have no
// compiler here); a python and a C block each run behind the wall with their output and how they ended under them;
// the python block changed says its run was of the text before, and Ctrl, Shift and Enter runs it again as it is now;
// a `while True` block stopped at its ten seconds with a sentence; cuda has no Run and says why when No Run is
// pressed; light, and at 390 px dark and light, each block's place inside the window; turned off from the terminal,
// the Runs go and the command is not offered. Skips, saying so, where the system holds no wall.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';
import { settingsAt } from './settingsat.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'runcode-data');
const home = join(out, 'runcode-home');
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
const frames = (page) => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
async function until(page, what, ok, arg, said = () => '') {
  for (let n = 0; n < 120; n += 1) {
    if (await page.evaluate(ok, arg)) return;
    await frames(page);
  }
  throw new Error(`expected ${what}${await page.evaluate(said, arg).then((one) => (one ? `, got ${one}` : ''))}`);
}

const BODY = [
  'A page of blocks.',
  '```python\nprint("hello from python")\n```',
  '```c\n#include <stdio.h>\nint main(void) { printf("%d\\n", 6 * 7); return 0; }\n```',
  '```python\nwhile True:\n    pass\n```',
  '```cuda\n__global__ void nothing() {}\nint main() { return 0; }\n```',
].join('\n\n');

/** A block's place under it. */
const block = (page, n) => page.locator(`.topic-post .code-run[data-block="${n}"]`);
/** What block `n` printed, once it says so. */
const printed = async (page, n, words) => {
  const output = block(page, n).locator('.code-run-output');
  // A run is the daemon's: built and run behind the wall, as long as that takes.
  await output.filter({ hasText: words }).waitFor({ timeout: 60_000 });
};

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', '--discussion', 'Runs', '--body', BODY);
  const said = await cli('code').then(
    () => '',
    (err) => String(err.stderr),
  );
  expect(`the terminal to say running blocks is off, got ${said}`, said.includes('Running blocks of code is off'));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const signedIn = async (viewport, scheme = 'dark', more = {}) => {
    const page = await (await browser.newContext({ viewport, colorScheme: scheme, ...more })).newPage();
    page.on('pageerror', (err) => problems.push(`${err.message} ${process.env.STACKS ? err.stack : ''}`));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  const openTopic = async (page, phone = false) => {
    if (phone) await page.keyboard.press('Alt+2');
    else {
      const rail = page.locator('.rail').getByRole('button', { name: 'Pages', exact: true });
      if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
    }
    await page.getByRole('navigation', { name: 'Pages', exact: true }).getByText('Runs', { exact: true }).click();
    if (phone) {
      // The side panel, which lies over the page at a phone's width, put away to read it.
      if ((await page.locator('.sidebar').count()) > 0) await page.keyboard.press('Control+\\');
      await page.locator('.sidebar').waitFor({ state: 'detached' });
      await sideSettled(page);
    }
    await page.locator('.topic-post .ProseMirror', { hasText: 'A page of blocks' }).first().waitFor();
    await page.locator('.topic-post .ProseMirror pre').nth(3).waitFor();
  };
  const page = await signedIn({ width: 1280, height: 860 });
  globalThis.lastPage = page;

  // ── Off: no Run anywhere ──
  await openTopic(page);
  await frames(page);
  expect('no Run with running blocks off', (await page.locator('.code-run').count()) === 0);
  expect('no Run button with running blocks off', (await page.getByRole('button', { name: 'Run', exact: true }).count()) === 0);
  await page.screenshot({ path: `${out}/runcode-1-off-dark.png` });

  // ── Turned on in Settings › Code blocks ──
  await page.keyboard.press('Control+Shift+P');
  await page.locator('.commands-dialog').waitFor();
  await page.keyboard.type('Open Settings');
  await page.keyboard.press('Enter');
  // Its Code blocks section, from the list down its left (card 984).
  await settingsAt(page, 'code');
  const panel = page.locator('.code-panel');
  await panel.waitFor();
  const turn = panel.getByRole('switch');
  expect('running blocks off at first', !(await turn.isChecked()));
  await turn.check();
  await panel.locator('.code-panel-runners li').first().waitFor();
  const missing = await panel.locator('.code-panel-runners li[data-ready="no"]', { hasText: 'cuda' }).textContent();
  expect(`cuda said to have no compiler here, got ${missing}`, missing.includes('No CUDA compiler on this machine'));
  await panel.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/runcode-2-settings-dark.png` });
  expect('the terminal to say it is on', (await cli('code')).stdout.includes('Running blocks of code is on'));
  const status = JSON.parse((await cli('code', '--json')).stdout);
  if (status.wall?.held !== true) {
    console.log(`runcode: skipped, this system holds no wall (${status.wall?.why})`);
    await browser.close();
    process.exit(0);
  }

  // ── A python block and a C block run, each with its output under it ──
  await openTopic(page);
  await block(page, 0).getByRole('button', { name: 'Run', exact: true }).waitFor();
  await block(page, 0).getByRole('button', { name: 'Run', exact: true }).click();
  await printed(page, 0, 'hello from python');
  await block(page, 1).getByRole('button', { name: 'Run', exact: true }).click();
  await printed(page, 1, '42');
  const ended = await block(page, 1).locator('.code-run-ended').textContent();
  expect(`the C block to say it ended with 0, built, by Ada, got ${ended}`, ended.includes('Exit code 0') && ended.includes('built in') && ended.includes('Ada'));

  // ── A language with no tool shows no Run, and says why when asked ──
  expect('no Run for cuda', (await block(page, 3).getByRole('button', { name: 'Run', exact: true }).count()) === 0);
  await block(page, 3).getByRole('button', { name: 'No Run', exact: true }).click();
  const why = await block(page, 3).locator('.code-run-said').textContent();
  expect(`why cuda has no Run, got ${why}`, why.includes('No CUDA compiler on this machine'));

  // ── Changed, it says its run was of the text before, and the command runs it as it is now ──
  await page.evaluate(() => {
    const code = document.querySelectorAll('.topic-post .ProseMirror pre')[0];
    const text = document.createTreeWalker(code, NodeFilter.SHOW_TEXT).nextNode();
    code.closest('.ProseMirror').focus();
    const range = document.createRange();
    range.setStart(text, text.textContent.length);
    range.collapse(true);
    document.getSelection().removeAllRanges();
    document.getSelection().addRange(range);
  });
  await frames(page);
  await page.keyboard.press('Enter');
  await page.keyboard.type('print("again")');
  await block(page, 0).locator('.code-run-stale').waitFor();
  await page.keyboard.press('Control+Shift+Enter');
  await printed(page, 0, 'again');
  const again = await block(page, 0).locator('.code-run-output').textContent();
  expect(`the block run as it is now, got ${again}`, again === 'hello from python\nagain\n');
  expect('no word of its being changed once it ran as it is', (await block(page, 0).locator('.code-run-stale').count()) === 0);

  // ── A block that never ends is stopped at its time, with a sentence ──
  await block(page, 2).getByRole('button', { name: 'Run', exact: true }).click();
  const stopped = block(page, 2).locator('.code-run-stopped');
  await stopped.waitFor({ timeout: 60_000 });
  const sentence = await stopped.textContent();
  expect(`the loop stopped at its limit, got ${sentence}`, sentence.startsWith('Stopped after 10 seconds'));
  await block(page, 0).scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/runcode-3-runs-dark.png` });

  // ── Light, and at 390 px, dark and light ──
  for (const [viewport, scheme, name] of [
    [{ width: 1280, height: 860 }, 'light', 'runcode-4-runs-light'],
    [{ width: 390, height: 844 }, 'dark', 'runcode-5-phone-dark'],
    [{ width: 390, height: 844 }, 'light', 'runcode-6-phone-light'],
  ]) {
    const phone = viewport.width < 600;
    const other = await signedIn(viewport, scheme, phone ? { hasTouch: true, isMobile: true } : {});
    await openTopic(other, phone);
    await printed(other, 1, '42');
    await block(other, 0).scrollIntoViewIfNeeded();
    const fits = await other.evaluate(() => {
      const width = document.documentElement.clientWidth;
      const boxes = [...document.querySelectorAll('.topic-post .code-run')].map((one) => one.getBoundingClientRect());
      return boxes.length === 4 && boxes.every((box) => box.left >= 0 && box.right <= width) && document.documentElement.scrollWidth <= width + 1;
    });
    expect(`each block's Run and output inside the window (${name})`, fits);
    await other.screenshot({ path: `${out}/${name}.png` });
    await other.context().close();
  }

  // ── Turned off from the terminal: no Run anywhere ──
  await cli('code', 'off');
  await until(page, 'the Runs gone with running blocks off', () => document.querySelectorAll('.code-run').length === 0);
  await page.keyboard.press('Control+Shift+P');
  await page.locator('.commands-dialog').waitFor();
  await page.keyboard.type('Run the block of code');
  await frames(page);
  const offered = await page.locator('.commands-dialog [role="option"]', { hasText: 'Run the block of code' }).count();
  expect('the command not offered with running blocks off', offered === 0);
  await page.keyboard.press('Escape');
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
  await globalThis.lastPage?.screenshot({ path: `${out}/runcode-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('runcode: off, no Run anywhere; turned on in Settings, python and C blocks run behind the wall with their output under them, a changed block runs again by its command, a loop is stopped at its time, cuda with no compiler has no Run and says why; off again, nothing; dark, light and 390 px');
