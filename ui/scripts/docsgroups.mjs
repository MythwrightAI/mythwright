// A channel's Docs tab in groups (card 850, which made Media and Docs one
// tab): Documents, kept to hand, with Add a document at its head; then what
// was attached in the channel, each group only where it holds something:
// Media (pictures, videos, sounds), Files (anything else, to save a copy
// of) and Artifacts (pages attached, looked at in place). A message with a
// picture, a text file and a page brings one to each; there is no Media tab.
// A group folded stays folded when the page is opened again; a page among
// the artifacts is looked at in place and the way back is to the groups; a
// picture opens over the page.
//
//   DAEMON=../target/debug/factory node scripts/docsgroups.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a channel's Docs tab in groups (card 850): no Media tab, Docs first; a
// message with a picture, a text file and a page bringing one to Media, Files
// and Artifacts, in that order after Documents, each head saying how many;
// Files folded and still folded after a reload; the page looked at in place and
// back to the groups; the picture opened over the page
// (`docsgroups-<scheme>.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `docsgroups-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
// A picture of one pixel, as a browser draws one.
const PIXEL = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=', 'base64');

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
  await cli('project', 'create', 'Shop', '--without', 'fleet');
  await cli('channel', 'create', 'pantry', '--project', 'shop');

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const channels = page.getByRole('button', { name: 'Channels', exact: true });
  if ((await channels.getAttribute('aria-pressed')) !== 'true') await channels.click();
  await unfoldChannels(page);
  await page.getByRole('navigation', { name: 'Channels' }).getByText('pantry', { exact: true }).click();
  await page.getByRole('heading', { name: '# pantry' }).waitFor();

  // ── A message with a picture, a text file and a page ───────────────────
  const composer = page.locator('.channel > .split .composer');
  await composer.getByLabel('Files to attach').setInputFiles([
    { name: 'shelf.png', mimeType: 'image/png', buffer: PIXEL },
    { name: 'notes.txt', mimeType: 'text/plain', buffer: Buffer.from('Flour, salt.\n') },
    { name: 'stock.html', mimeType: 'text/html', buffer: Buffer.from('<!doctype html><p id="said">The stock, drawn.</p>') },
  ]);
  await composer.locator('.attaching-one[title^="stock.html ("]').waitFor();
  await composer.getByLabel('Message').fill('what we have');
  await page.keyboard.press('Enter');
  await page.locator('.channel > .split .message', { hasText: 'what we have' }).waitFor();
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await page.locator('.message.sending').waitFor({ state: 'detached', timeout: 10000 });

  // ── Docs: its groups, each only where it holds something ───────────────
  const panel = page.getByRole('complementary', { name: 'Tools' });
  if ((await panel.count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
  await toolsAtRest(page).waitFor();
  const tabs = async () => (await panel.getByRole('tab').allInnerTexts()).map((one) => one.replace('×', '').trim());
  expect(`no Media tab, Docs first, got ${await tabs()}`, (await tabs()).join() === 'Docs,Channel,Board');
  await panel.getByRole('tab', { name: 'Docs' }).click();
  const docs = panel.locator('.channel-docs');
  const group = (id) => docs.locator(`.docs-group[data-group="${id}"]`);
  await group('artifacts').waitFor();
  const groups = await docs.locator('.docs-group').evaluateAll((all) => all.map((one) => one.dataset.group));
  expect(`the groups in their order, each holding something, got ${groups}`, groups.join() === 'documents,media,files,artifacts');
  expect('Add a document at the head of Documents', (await group('documents').getByRole('button', { name: 'Add a document' }).count()) === 1);
  expect('the picture among the media', (await group('media').locator('.context-pictures img[alt="shelf.png"]').count()) === 1);
  expect('the text file among the files, to save a copy of', (await group('files').locator('a.context-row', { hasText: 'notes.txt' }).getAttribute('download')) === 'notes.txt');
  expect('the page among the artifacts', (await group('artifacts').locator('.context-row', { hasText: 'stock.html' }).count()) === 1);
  const counts = await docs.locator('.docs-group-fold').allInnerTexts();
  expect(`each group's head saying how many it holds, got ${counts}`, counts.slice(1).every((one) => one.replace(/\s+/g, ' ').trim().endsWith('1')));
  await page.screenshot({ path: `${out}/docsgroups-1-${scheme}.png`, clip: await panel.evaluate((one) => {
    const { left, top, width, height } = one.getBoundingClientRect();
    return { x: left, y: top, width, height: Math.min(height, 620) };
  }) });

  // ── A group folded stays folded ─────────────────────────────────────────
  const fold = (id) => group(id).locator('.docs-group-fold');
  await fold('files').click();
  await group('files').locator('.context-row').waitFor({ state: 'detached' });
  expect('Files folded', (await fold('files').getAttribute('aria-expanded')) === 'false');
  await page.reload();
  await page.getByRole('heading', { name: '# pantry' }).waitFor();
  await group('artifacts').waitFor();
  expect('Files folded still once the page is opened again', (await fold('files').getAttribute('aria-expanded')) === 'false' && (await group('files').locator('.context-row').count()) === 0);
  await fold('files').click();
  await group('files').locator('.context-row', { hasText: 'notes.txt' }).waitFor();

  // ── A page looked at in place, and back to the groups ──────────────────
  await group('artifacts').locator('.context-row', { hasText: 'stock.html' }).click();
  const frame = await (await panel.locator('iframe.view-frame').elementHandle()).contentFrame();
  await frame.locator('#said', { hasText: 'The stock, drawn.' }).waitFor();
  await panel.getByRole('button', { name: 'Back to the docs' }).click();
  await group('artifacts').waitFor();

  // ── A picture opens over the page ──────────────────────────────────────
  await group('media').locator('.context-pictures button').first().click();
  await page.locator('.picture-opened img[alt="shelf.png"]').waitFor();
  await page.keyboard.press('Escape');
  await page.locator('.picture-opened').waitFor({ state: 'detached' });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/docsgroups-failed-${scheme}.png` }).catch(() => undefined);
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
