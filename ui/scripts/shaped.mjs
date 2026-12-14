// The factory's own workspace (`shaped` in the daemon), as a person meets it:
//
//   DAEMON=../target/debug/factory node scripts/shaped.mjs [out-dir]
//
// A new factory is given a workspace named after the product: the foot of
// the side panel offers it beside the owner's, and chosen, its two
// projects are listed. A prompt of the application project is opened from
// its address, edited and saved in the client, and the daemon says it is
// the factory's own. Then an upgrade is played: the daemon is stopped, what
// that prompt shipped as is made what an earlier program shipped, and the
// daemon is started again on the same data. Settings then says the part's
// new version waits on a word, and opened shows what the new version
// changes against what was changed here and the two put together; its
// card on the application project's board says the same in its drawer;
// and Take the merge writes both into the file. Nothing lies over anything
// else or scrolls sideways. The environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'shaped-data');
const home = join(out, 'shaped-home');
const PROMPT = 'prompts/turn.md';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
/** A daemon on the check's data, as a new factory is started: given its workspace. */
const started = async () => {
  const one = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
  endsWithThis(one);
  return { one, url: await saysWhere(one) };
};
let { one: daemon, url } = await started();
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const parts = JSON.parse((await cli('part', '--json')).stdout);
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  expect(`the factory to have been given its workspace, got ${parts.workspace}`, parts.workspace === 'given');
  const application = parts.application;
  const projects = JSON.parse((await cli('project', 'list', '--json')).stdout).projects;
  const named = (id) => projects.find((one) => one.id === id)?.name;
  const [appName, internalName] = [named(application), named(parts.internal)];
  const folder = projects.find((one) => one.id === application).path;
  const shipped = await readFile(join(folder, PROMPT), 'utf8');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  /** A page signed in at the daemon's address as it is now. */
  const opened = async () => {
    const one = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
    one.on('pageerror', (err) => problems.push(err.message));
    await one.goto(url);
    await one.getByLabel('Email').fill('ada@example.com');
    await one.getByLabel('Password').fill('correct horse');
    await one.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await one.locator('.rail').waitFor();
    return one;
  };
  let page = await opened();
  const product = await page.evaluate(async () => (await (await fetch('/api/meta')).json()).name);

  // ---- the workspace named after the product, beside the owner's, and its two projects
  const resources = page.getByRole('navigation', { name: 'Resources' });
  const rail = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await resources.waitFor();
  const spaceMenu = page.getByRole('menu', { name: 'Workspace', exact: true });
  await resources.locator('.space-foot .space-pick').click();
  await spaceMenu.waitFor();
  const choices = await spaceMenu.getByRole('menuitemradio').evaluateAll((all) => all.map((one) => one.querySelector('.truncate').textContent.trim()));
  expect(`the foot to offer the ${product} workspace beside the owner's, got ${choices}`, choices.includes(product) && choices.includes("Ada's workspace"));
  await spaceMenu.getByRole('menuitemradio', { name: new RegExp(`^${product}(:|$)`) }).click();
  await spaceMenu.waitFor({ state: 'detached' });
  await resources.getByText(appName, { exact: true }).first().waitFor();
  await resources.getByText(internalName, { exact: true }).first().waitFor();
  await page.screenshot({ path: `${out}/shaped-1-workspace.png` });

  // ---- a prompt of the application project, edited and saved in the client
  await page.goto(`${url}/${application}/repo`);
  const files = page.locator('.files');
  await files.getByText('prompts', { exact: true }).click();
  await files.getByText('turn.md').click();
  // Words are edited as they are written, in the file's source.
  await page.locator('.doc-top').getByRole('button', { name: 'Source', exact: true }).click();
  const text = page.locator('.cm-content');
  await text.waitFor();
  await page.waitForFunction(() => document.querySelector('.cm-content')?.getAttribute('contenteditable') === 'true');
  await text.click();
  await page.keyboard.press('Control+End');
  await page.keyboard.type('Say what you changed, in a line.');
  // It saves itself, and at once on Ctrl and S: the mark by its name says when all of it is (`views/docpage.tsx`).
  await page.keyboard.press('Control+s');
  await page.locator('.doc-top .topic-saved[data-said="Saved"]').waitFor({ state: 'attached' });
  const edited = await readFile(join(folder, PROMPT), 'utf8');
  expect(`the file to hold what was typed, got ${JSON.stringify(edited)}`, edited.startsWith(shipped.trimEnd()) && edited.includes('Say what you changed, in a line.'));
  const standing = JSON.parse((await cli('part', 'show', PROMPT, '--json')).stdout).standing;
  expect(`the prompt to be the factory's own, got ${standing}`, standing === 'own');
  await page.screenshot({ path: `${out}/shaped-2-edited.png` });
  await page.close();

  // ---- an upgrade played: what the prompt shipped as was otherwise before
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  // What an earlier program shipped began otherwise, and what was changed here was changed from that.
  const [first, ...rest] = shipped.split('\n');
  await writeFile(join(data, 'blueprints', 'projects', application, 'shipped', PROMPT), ['An older first line.', ...rest].join('\n'));
  await writeFile(join(folder, PROMPT), edited.replace(first, 'An older first line.'));
  ({ one: daemon, url } = await started());
  page = await opened();
  await page.goto(`${url}/settings/workspace`);
  const panel = page.locator('.parts-panel');
  await panel.getByRole('heading', { name: `The ${product} workspace` }).waitFor();
  const waiting = panel.locator('.part-waiting', { has: page.locator('code', { hasText: PROMPT }) });
  await waiting.waitFor();
  expect(`the merge to be said clean, got ${await waiting.innerText()}`, (await waiting.innerText()).includes('the merge is clean'));
  await waiting.locator('.part-path').click();
  const says = waiting.locator('.part-says');
  await says.getByText(/^-An older first line\.$/m).first().waitFor().catch(async () => {
    throw new Error(`the diff to say the first line changed, got ${await says.innerText()}`);
  });
  const said = await says.innerText();
  expect(`the new version's change and ours both said, got ${said}`, said.includes(`+${first}`) && said.includes('+Say what you changed, in a line.'));
  const crowded = await pageCrowded(page, '.view:not([hidden])');
  expect(`nothing of Settings over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/shaped-3-waiting.png`, fullPage: true });

  // ---- its card on the application project's board says the same
  await waiting.getByRole('button', { name: 'Its card' }).click();
  const drawer = drawerAtRest(page);
  await drawer.waitFor();
  await drawer.getByText('meet nowhere, so the merge is clean').first().waitFor();
  // Each diff in it drawn as a code review draws a change (card 1281): a line taken out and a line put in, each by its kind.
  const lines = await drawer.locator('.line-diff-line:is([data-kind="removed"], [data-kind="added"])').evaluateAll((all) =>
    all.map((line) => {
      const text = line.querySelector('.line-diff-text').cloneNode(true);
      text.querySelector('.line-diff-said')?.remove();
      return `${line.dataset.kind === 'removed' ? '-' : '+'}${text.textContent}`;
    }),
  );
  expect(`the card to say both changes, got ${lines.join(' | ') || (await drawer.innerText())}`, lines.includes('-An older first line.') && lines.includes('+Say what you changed, in a line.'));
  await page.screenshot({ path: `${out}/shaped-4-card.png` });

  // ---- taken, the file holds both
  await page.goto(`${url}/settings/workspace`);
  await waiting.getByRole('button', { name: 'Take the merge' }).click();
  await waiting.waitFor({ state: 'detached' });
  const taken = await readFile(join(folder, PROMPT), 'utf8');
  expect(`the file to hold both changes, got ${JSON.stringify(taken)}`, taken.startsWith(first) && taken.includes('Say what you changed, in a line.') && !taken.includes('An older first line.'));
  await page.screenshot({ path: `${out}/shaped-5-taken.png` });
  expect(`no error on the page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
} finally {
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('shaped: the workspace given, a prompt edited, and a played upgrade offered as a merge and taken');
