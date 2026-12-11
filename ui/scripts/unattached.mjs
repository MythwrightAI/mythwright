// A file of a project a message names, moved to the Trash, and something
// taken off a message (card 1067, `views/unattached.tsx`): the command line
// says first which messages attach the file it moves; the message's chip
// then says the file is in the Trash, with Restore, and is no link; the
// Tools panel's Files draws the same line as gone, where it went and
// Restore beside it, and never a link that saves nothing; Remove from this
// message, in the message's menu (More actions) and on the panel's line,
// takes each off, and the message says what was taken off and by whom. At
// a window's usual width and a phone's, nothing of the message, the menu
// or the panel lies over anything else or past the window.
//
//   DAEMON=../target/debug/factory node scripts/unattached.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { toolsAtRest } from './drawer.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'unattached-data');
const home = join(out, 'unattached-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// Both, or the one `WIDTH` names (for a picture of one width where the check stops at the first).
const WIDTHS = [
  [1280, 860],
  [390, 844],
].filter(([width]) => !process.env.WIDTH || String(width) === process.env.WIDTH);
// What the command line was to say and did not, said once the pages were looked at.
const owed = [];

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'fleet');
  await cli('channel', 'create', 'pantry', '--project', 'shop');
  const projects = JSON.parse((await cli('project', 'list', '--json')).stdout);
  const folder = (projects.projects ?? projects).find((one) => one.id === 'shop')?.path ?? join(data, 'projects', 'shop');
  for (const [width] of WIDTHS) {
    // A finding written among the project's files and posted as that file, as an agent posts one; and a copy of notes.
    const written = join(home, `findings-${width}.md`);
    await writeFile(written, `# Findings at ${width}\n\nThe wiki's pages, read.\n`);
    await cli('file', 'write', 'shop', `docs/findings-${width}.md`, '--from', written);
    await cli('post', 'pantry', '--attach', join(folder, 'docs', `findings-${width}.md`), `Findings ${width}.`);
    const notes = join(home, `notes-${width}.txt`);
    await writeFile(notes, `notes at ${width}\n`);
    await cli('post', 'pantry', '--attach', notes, `Notes ${width}.`);
    // Moved to the Trash since: the command says first which message attaches it.
    const moved = (await cli('file', 'remove', 'shop', `docs/findings-${width}.md`)).stdout;
    if (!moved.startsWith(`\`docs/findings-${width}.md\` is attached to 1 message`) || !moved.includes('#pantry, said by Ada')) {
      owed.push(`the file's removal to say first which message attaches it, got ${moved}`);
    }
  }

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
  const crowded = async (page, within, what) => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing of ${what} over anything else or outside the window: ${wrong.join('; ')}`, wrong.length === 0);
  };

  // Opened at a window's usual width, the channel chosen there; a phone's width after it, on the same page.
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const button = page.getByRole('button', { name: 'Channels', exact: true });
  if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
  await unfoldChannels(page);
  await page.getByRole('navigation', { name: 'Channels' }).getByText('pantry', { exact: true }).click();
  await page.getByRole('heading', { name: '# pantry' }).waitFor();
  const panel = page.getByRole('complementary', { name: 'Tools' });

  for (const [width, height] of WIDTHS) {
    await page.setViewportSize({ width, height });
    // At a phone's width the panel lies over the channel: put away while the messages are read.
    if ((await panel.count()) > 0 && width < 600) {
      await toolsAtRest(page).waitFor();
      await panel.getByRole('button', { name: 'Back to the channel' }).click();
      await panel.waitFor({ state: 'detached' });
    }
    await page.getByRole('heading', { name: '# pantry' }).waitFor();
    const said = (words) => page.locator('.channel .message').filter({ hasText: words }).last();

    // The finding's chip says it is in the Trash, offers Restore, and is no link and opens nothing.
    const findings = said(`Findings ${width}.`);
    const chip = findings.locator('.attached-posted');
    await chip.waitFor();
    await chip.scrollIntoViewIfNeeded();
    await page.screenshot({ path: `${out}/unattached-gone-${width}.png` });
    const says = (await chip.innerText()).replace(/\s+/g, ' ');
    expect(`the chip at ${width} to say the file is In the Trash, got "${says}"`, says.includes('In the Trash'));
    expect(`the chip at ${width} a gone file and no link`, (await chip.evaluate((one) => one.tagName)) === 'SPAN' && (await findings.locator('.attached a[href]').count()) === 0);
    expect(`Restore on the chip at ${width}`, (await chip.getByRole('button', { name: 'Restore' }).count()) === 1);
    await crowded(page, '.channel', `the channel at ${width}`);

    // Remove from this message, in the message's menu: the copy is taken off and the message says so.
    const notes = said(`Notes ${width}.`);
    await notes.hover();
    await notes.getByRole('button', { name: 'More actions' }).click();
    const menu = page.getByRole('menu', { name: 'What can be done with this message' });
    await menu.waitFor();
    await crowded(page, 'body', `the message's menu at ${width}`);
    await page.screenshot({ path: `${out}/unattached-menu-${width}.png` });
    await menu.getByRole('menuitem', { name: /Remove from this message/ }).click();
    await notes.locator('.taken-off-line').filter({ hasText: `notes-${width}.txt was removed from this message by Ada` }).waitFor();
    expect(`the copy no longer attached at ${width}`, (await notes.locator('.attached a, .attached button').count()) === 0);
    await page.locator('.toast').filter({ hasText: `notes-${width}.txt` }).waitFor();
    await crowded(page, '.channel', `the channel with what was taken off at ${width}`);
    await page.screenshot({ path: `${out}/unattached-message-${width}.png` });

    // The Tools panel's Files: the finding drawn as gone, where it went and Restore beside it, never a link.
    if ((await panel.count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
    await toolsAtRest(page).waitFor();
    await panel.getByRole('tab', { name: 'Docs' }).click();
    const files = panel.locator('.docs-group[data-group="files"]');
    await files.waitFor();
    const fold = files.locator('.docs-group-fold');
    if ((await fold.getAttribute('aria-expanded')) === 'false') await fold.click();
    const line = files.locator('.context-line').filter({ hasText: `findings-${width}.md` });
    await line.locator('.context-row.gone').filter({ hasText: 'In the Trash' }).waitFor();
    expect(`the panel's line at ${width} no link`, (await line.locator('a[href]').count()) === 0);
    expect(`Restore on the panel's line at ${width}`, (await line.getByRole('button', { name: 'Restore' }).count()) === 1);
    expect(`the copy taken off no longer listed at ${width}`, (await files.locator('.context-line').filter({ hasText: `notes-${width}.txt` }).count()) === 0);
    await crowded(page, 'aside.context', `the panel at ${width}`);
    await page.screenshot({ path: `${out}/unattached-panel-${width}.png` });

    // Remove from this message on the panel's line: the line goes, and the file is said to stay in its project.
    await line.getByRole('button', { name: `Remove findings-${width}.md from this message` }).click();
    await page.locator('.toast').filter({ hasText: `findings-${width}.md was removed from this message; the file stays in shop.` }).waitFor();
    await line.waitFor({ state: 'detached' });
    if (width >= 600) await findings.locator('.taken-off-line').filter({ hasText: `findings-${width}.md was removed from this message by Ada` }).waitFor();
    await page.screenshot({ path: `${out}/unattached-removed-${width}.png` });
  }
  await context.close();

  await browser.close();
  if (owed.length) throw new Error(`expected ${owed.join('; ')}`);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
