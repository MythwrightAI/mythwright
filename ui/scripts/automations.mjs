// An automation made by hand, from an empty Automations panel to the line in the inbox.
//
//   DAEMON=../target/debug/factory node scripts/automations.mjs [out-dir]
//
// A project has a table of builds that a blueprint keeps (`by_hand: false`).
// Held here, on one page that is never read again:
//
//   - the table's Tools panel, at Automations, has none, and New automation;
//   - New automation opens its editor, with When a row comes to match, every
//     row, and an inbox message to me, the words filled in; a condition of
//     Seconds greater than 1200 is added and the sentence says it, the words
//     following it; it offers nothing that sets a property of such a table;
//     Try it on a row says the newest does not match and what would be said,
//     another chosen does match, and nobody is told;
//   - saved, it is on, and the list says it in a sentence, not acted yet;
//   - a row over it recorded, the inbox counts it, its line says the words
//     and opens the row; a row under it, none; a second over it, one more;
//     the panel says when it last acted and on what, which opens that row;
//   - switched off, none; Edit has it as it was made and goes back by Escape
//     with nothing lost; Duplicate makes another; Delete takes it away;
//   - by keys alone another is made;
//   - a member who may not change records reads them, with no switch, no Edit
//     and no New automation;
//   - and its boxes at three widths of the panel and at a phone's.
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { openPart, partOf, toolsOf } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'automations-data');
const home = join(out, 'automations-home');

const TABLES = blueprint({
  name: 'insights',
  description: 'A table of builds that a script says and this keeps.',
  holds: ['projects'],
  steps: [{ key: 'builds', do: 'collection.ensure', with: { name: 'builds', title: 'Build times', by_hand: false, fields: { title: { type: 'text', required: true }, seconds: { type: 'number' }, result: { type: 'choice', of: ['passed', 'failed'] } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const build = async (title, seconds) => cli('record', 'add', 'shop', 'builds', `title=${title}`, `seconds=${seconds}`, 'result=passed');

let failed = null;
/** The page a failure is looked at on. */
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('channel', 'create', 'shop', '--project', 'shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'insights', '--project', 'shop');
  await build('gate 1', 1500);
  await build('gate 2', 600);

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
  const scheme = process.env.SCHEME ?? 'dark';
  const signedIn = async (email, how = { viewport: { width: 1360, height: 900 } }, as = async () => {}) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    await as(context);
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.panes').waitFor();
    last = page;
    return page;
  };
  /** Opens the table of builds from the side panel. */
  const builds = async (page) => {
    await sideSettled(page);
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    const nav = page.locator('.nav');
    await nav.getByText('Shop', { exact: true }).waitFor();
    const twist = nav.getByRole('button', { name: 'Unfold Shop', exact: true });
    if (await twist.count()) await twist.click();
    await nav.locator('[data-project="shop"]').getByRole('button', { name: 'Build times', exact: true }).first().click();
    await page.getByText('gate 2', { exact: true }).first().waitFor();
  };
  const waits = async (page, unread, why) =>
    page
      .locator('.rail .rail-inbox')
      .and(page.getByRole('button', { name: unread ? `Inbox, ${unread} unread` : 'Inbox', exact: true }))
      .first()
      .waitFor()
      .catch(async () => {
        throw new Error(`expected the inbox to say ${unread} unread ${why}, got "${await page.locator('.rail .rail-inbox').first().getAttribute('aria-label')}"`);
      });
  /** What lies outside the panel, or over another of its boxes. */
  const apart = async (page, what) => {
    const wrong = await toolsOf(page).evaluate((panel) => {
      const body = panel.querySelector('.table-tools-body');
      const edge = body.getBoundingClientRect();
      const boxes = [...body.querySelectorAll('button, input, select, textarea, p, strong, legend')].map((one) => ({ one, said: (one.getAttribute('aria-label') ?? one.textContent).trim().slice(0, 40), box: one.getBoundingClientRect() })).filter(({ box }) => box.width > 0 && box.height > 0);
      const found = [];
      for (const [at, a] of boxes.entries()) {
        if (a.box.left < edge.left - 0.5 || a.box.right > edge.right + 0.5) found.push(`${a.said} leaves the panel`);
        for (const b of boxes.slice(at + 1)) {
          if (a.one.contains(b.one) || b.one.contains(a.one)) continue;
          if (Math.min(a.box.right, b.box.right) - Math.max(a.box.left, b.box.left) > 0.5 && Math.min(a.box.bottom, b.box.bottom) - Math.max(a.box.top, b.box.top) > 0.5) found.push(`${a.said} lies over ${b.said}`);
        }
      }
      if (body.scrollWidth > body.clientWidth) found.push(`it scrolls sideways by ${body.scrollWidth - body.clientWidth}px`);
      return found;
    });
    expect(`${what}: nothing over anything else or outside the panel, got ${wrong.join('; ')}`, wrong.length === 0);
  };

  const page = await signedIn('ada@example.com');
  let loads = 0;
  page.on('load', () => (loads += 1));
  await builds(page);
  await openPart(page, 'Automations');
  const part = partOf(page);
  await part.locator('[data-automations="0"]').waitFor();
  expect('an empty panel to say nothing happens by itself yet', (await part.innerText()).includes('Nothing happens by itself yet'));
  await page.screenshot({ path: `${out}/automations-1-empty.png` });

  // ── Made by hand ──
  await part.getByRole('button', { name: 'New automation' }).click();
  const editor = page.locator('.automation-editor');
  await editor.waitFor();
  const says = editor.locator('.automation-sentence');
  expect(`a new one to say what it would do as it is, got "${await says.innerText()}"`, (await says.innerText()).trim() === 'When a row is added, send you an inbox message.');
  expect('it to be for a row that comes to match', (await editor.getByLabel('When', { exact: true }).inputValue()) === 'matches');
  const offered = await editor.getByLabel('What to do').first().locator('option').allInnerTexts();
  expect(`nothing to set a property of a table its blueprint keeps, got ${offered.join(' | ')}`, !offered.includes('Set a property') && offered.includes('Say it in a channel'));
  await editor.getByRole('button', { name: 'Add a condition' }).click();
  await editor.getByRole('option', { name: 'Seconds' }).click();
  await editor.getByText('Fill in what Seconds is compared with').waitFor();
  expect('nothing to save until it is filled in', await editor.getByRole('button', { name: 'Save', exact: true }).isDisabled());
  await editor.getByLabel('What Seconds is to be').selectOption('gt');
  await editor.getByLabel('The number Seconds is compared to').fill('1200');
  await says.getByText('When a row comes to match Seconds is greater than 1200, send you an inbox message.').waitFor();
  expect(`the words to follow the condition, got "${await editor.getByLabel('Message').inputValue()}"`, (await editor.getByLabel('Message').inputValue()) === '{Title}, Seconds {Seconds}');
  await editor.getByLabel('Message').fill('{Title} took {Seconds} seconds');
  await apart(page, 'the editor');
  await page.screenshot({ path: `${out}/automations-2-editor.png` });

  // ── Tried ──
  await editor.getByRole('button', { name: 'Try it on a row' }).click();
  const tried = editor.locator('.automation-tried');
  await tried.and(page.locator('[data-matches="false"]')).waitFor();
  expect(`the newest not to match, got "${await tried.innerText()}"`, (await tried.innerText()).includes('gate 2') && (await tried.innerText()).includes('gate 2 took 600 seconds'));
  await editor.getByLabel('Which row to try it on').selectOption({ label: 'gate 1' });
  await tried.and(page.locator('[data-matches="true"]')).waitFor();
  expect('what would be said of the one that matches', (await tried.innerText()).includes('gate 1 took 1500 seconds'));
  await page.screenshot({ path: `${out}/automations-3-tried.png` });
  await waits(page, 0, 'once it was tried');

  // ── Saved: it is on ──
  await editor.getByRole('button', { name: 'Save', exact: true }).click();
  const one = part.locator('.automation').first();
  await one.waitFor();
  expect(`it to be said in a sentence, got "${await one.locator('.automation-says').innerText()}"`, (await one.locator('.automation-says').innerText()) === 'When a row comes to match Seconds is greater than 1200, send you an inbox message.');
  expect('it to be on', await one.getByRole('switch').isChecked());
  expect('it not to have acted yet, on the rows there before it', (await one.innerText()).includes('Not acted yet'));
  await apart(page, 'the list');

  // ── A row over it, one under it, a second over it ──
  await build('gate 3', 1265);
  await waits(page, 1, 'once a build over it was recorded');
  await one.getByRole('button', { name: /^Last acted .* on gate 3$/ }).waitFor();
  await build('gate 4', 300);
  await build('gate 5', 1900);
  await waits(page, 2, 'once a second was, and none for the one under it');
  await one.getByRole('button', { name: /^Last acted .* on gate 5$/ }).waitFor();
  await page.screenshot({ path: `${out}/automations-4-acted.png` });
  // What it acted on opens the row.
  await one.getByRole('button', { name: /^Last acted .* on gate 5$/ }).click();
  await drawerAtRest(page).getByText('gate 5', { exact: true }).first().waitFor();
  await page.locator('.drawer').getByRole('button', { name: /^Close/ }).first().click();
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ── The line in the inbox opens the row ──
  await page.locator('.rail .rail-inbox').first().click();
  const box = page.getByRole('navigation', { name: 'Inbox' });
  const line = box.locator('.inbox-line', { hasText: 'gate 3 took 1265 seconds' });
  await line.waitFor();
  expect(`the line to be from the factory's bot, got "${await line.locator('.inbox-from').innerText()}"`, (await line.locator('.inbox-from').innerText()) === 'conductor');
  await page.screenshot({ path: `${out}/automations-5-inbox.png` });
  await line.locator('.inbox-open').click();
  await page.locator('.told-page, .told, .view').getByText('gate 3 took 1265 seconds').first().waitFor();
  await page.screenshot({ path: `${out}/automations-6-line.png` });
  const opens = page.locator('.view').getByRole('button', { name: /gate 3/ }).or(page.locator('.view').getByRole('link', { name: /gate 3/ })).first();
  await opens.click();
  await page.locator('.drawer, .record-page, .view').getByText('1265').first().waitFor();

  // ── Switched off, none ──
  await page.keyboard.press('Escape');
  await builds(page);
  if ((await partOf(page).count()) === 0) await openPart(page, 'Automations');
  await one.waitFor();
  await one.getByRole('switch').click();
  await one.getByText('Off', { exact: true }).waitFor();
  await build('gate 6', 5000);
  await page.getByText('gate 6', { exact: true }).first().waitFor();
  await one.getByRole('button', { name: /on gate 5$/ }).waitFor();

  // ── Edit, going back and Duplicate ──
  await one.getByRole('button', { name: 'Edit', exact: true }).click();
  await editor.waitFor();
  expect('it to be as it was made', (await editor.getByLabel('Message').inputValue()) === '{Title} took {Seconds} seconds' && (await editor.getByLabel('The number Seconds is compared to').inputValue()) === '1200');
  await editor.getByLabel('Name', { exact: true }).fill('Slow builds');
  await page.keyboard.press('Escape');
  await one.waitFor();
  await one.getByRole('button', { name: 'Edit', exact: true }).click();
  expect('what was typed to be there still', (await editor.getByLabel('Name', { exact: true }).inputValue()) === 'Slow builds');
  await editor.getByRole('button', { name: 'Save', exact: true }).click();
  await one.getByText('Slow builds', { exact: true }).waitFor();
  expect('changing it to leave it off', !(await one.getByRole('switch').isChecked()));
  await one.getByRole('button', { name: 'Duplicate', exact: true }).click();
  const copy = part.locator('.automation', { hasText: 'Slow builds copy' });
  await copy.waitFor();
  await copy.getByRole('button', { name: 'Delete Slow builds copy' }).click();
  await copy.waitFor({ state: 'detached' });

  // ── By keys alone ──
  const fresh = part.getByRole('button', { name: 'New automation' });
  await fresh.focus();
  await page.keyboard.press('Enter');
  await editor.waitFor();
  await page.keyboard.type('Failed builds');
  for (let tries = 0; tries < 6 && !(await editor.getByRole('button', { name: 'Add a condition' }).evaluate((one) => one === document.activeElement)); tries += 1) await page.keyboard.press('Tab');
  await page.keyboard.press('Enter');
  await page.locator('.tune-pick-box').waitFor();
  await page.keyboard.type('Res');
  await page.keyboard.press('Enter');
  await editor.locator('.tune-thing', { hasText: 'failed' }).locator('input').focus();
  await page.keyboard.press('Space');
  await says.getByText('When a row comes to match Result is any of failed, send you an inbox message.').waitFor();
  await editor.getByRole('button', { name: 'Save', exact: true }).focus();
  await page.keyboard.press('Enter');
  await part.locator('.automation', { hasText: 'Failed builds' }).waitFor();
  expect('the page never to have been read again', loads === 0);

  // ── Its boxes as the panel is narrower, and light ──
  for (const width of [1360, 1100, 900]) {
    await page.setViewportSize({ width, height: 900 });
    await apart(page, `the list at ${width}px`);
  }
  await part.locator('.automation', { hasText: 'Failed builds' }).getByRole('button', { name: 'Edit', exact: true }).click();
  await editor.waitFor();
  await apart(page, 'the editor at 900px');
  await page.screenshot({ path: `${out}/automations-7-narrow.png` });

  // ── A member who may not change records reads them ──
  const nell = await signedIn('ada@example.com', { viewport: { width: 1360, height: 900 } }, async (context) =>
    context.route('**/api/me', async (route) => {
      const answer = await route.fetch();
      const me = await answer.json();
      if (me.principal) me.principal.scopes = ['projects:read', 'records:read', 'board:read', 'channels', 'search', 'inbox', 'themes'];
      await route.fulfill({ response: answer, json: me });
    }),
  );
  await builds(nell);
  await openPart(nell, 'Automations');
  await partOf(nell).locator('[data-automations="2"]').waitFor();
  const hers = partOf(nell);
  expect('a member who may not change records to read what each does', (await hers.innerText()).includes('When a row comes to match Seconds is greater than 1200'));
  expect('and to be offered no switch, no Edit and no New automation', (await hers.getByRole('switch').count()) + (await hers.getByRole('button', { name: 'Edit', exact: true }).count()) + (await hers.getByRole('button', { name: 'New automation' }).count()) === 0);
  await nell.screenshot({ path: `${out}/automations-8-member.png` });

  expect(`no error on a page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
  console.log('automations: ok');
} catch (err) {
  failed = err;
  await last?.screenshot({ path: `${out}/automations-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
