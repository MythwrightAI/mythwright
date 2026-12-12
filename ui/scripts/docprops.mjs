// A document's properties, at the top of Details in its drawer (card 840),
// as Notion has a page's: each a row of
// its name and its value, an empty one saying Empty; Tags set by typing a
// new one in place, kept beside the file by a library that says so
// (`std/docs` with `fields_kept=beside`) and nothing written into the file
// for it; Public a switch that puts the file's first line `<!-- public -->`
// on and takes it off, and nothing else of the file; a guide that begins
// with the mark called by its heading; and the library grouped by its tags,
// a document with two of them in both, and held to one tag. Each property's grip stands clear of its name and of the
// drawer's edge (card 1210).
//
//   DAEMON=../target/debug/factory node scripts/docprops.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a document's properties in its drawer's Details (card 840), the document keeping its own row beside it
// (`pageRowKept`, card 1241): Public and Tags each a row, Tags Empty and set by typing a new one, kept beside the
// file with the file unchanged; Public turned on and off putting the first line `<!-- public -->` on and taking it
// off and nothing else; a guide called by the heading after its mark; the library grouped by tags under its Tools
// panel's Group line (a document with two in both) and held to one by its Filter's dropdown. Each property's grip
// clear of its name and of the drawer's edge (card 1210, `docprops-0-grip.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { gripsAstray } from './grips.mjs';
import { unfoldAll } from './folded.mjs';
import { pageRowKept, propsOf } from './drawer.mjs';
import { closeTools, openGroup } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'docprops-data');
const home = join(out, 'docprops-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const GUIDE = '<!-- public -->\n\n# What is the shop\n\nIt sells things.\n';
const HOURS = '# Opening hours\n\nNine to five,  most days.\n';

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(join(docs, 'guides'), { recursive: true });
  await writeFile(join(docs, 'about.md'), GUIDE);
  await writeFile(join(docs, 'hours.md'), HOURS);
  await writeFile(join(docs, 'guides', 'prices.md'), '# Prices\n\nFair.\n');
  await writeFile(join(docs, 'guides', 'returns.md'), '# Returns\n\nThirty days.\n');
  await cli('apply', 'std/docs', '--project', 'shop', '--param', 'fields_kept=beside');
  const onDisk = (path) => readFile(join(docs, path), 'utf8');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** Does `act` and waits for the change of a record it asks for to be answered: what the daemon wrote is then on disk. */
  const written = async (act) => {
    const answered = page.waitForResponse((response) => response.url().includes('/api/records/') && response.request().method() === 'PATCH');
    await act();
    const response = await answered;
    expect(`the change to be taken, got ${response.status()}`, response.ok());
    return response.json();
  };
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const resources = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  await page.locator('.nav').getByRole('button', { name: 'Docs', exact: true }).first().click();
  await page.getByRole('heading', { name: 'Shop docs', level: 1 }).waitFor();

  // A guide that begins with the mark is called by the heading after it.
  const line = (title) => page.locator('.library-line', { hasText: title });
  await line('What is the shop').waitFor();
  expect('no document to be called by its file name about', (await page.locator('.library-line .rows-line > .truncate:first-child', { hasText: /^about$/ }).count()) === 0);

  // Opened in Write: Public and Tags, each a row, Tags saying Empty, Public off.
  // In a tab of its own, as Ctrl opens it: a press alone peeks at it in the drawer (card 872, docpeek.mjs).
  await line('Opening hours').locator('.rows-line').click({ modifiers: ['Control'] });
  // At the top of Details in its drawer (card 840).
  const props = await propsOf(page);
  const prop = (name) => props.locator(`[data-prop="${name}"]`);
  expect('a Tags row whose value says Empty', (await prop('tags').locator('dt').innerText()).trim() === 'Tags' && (await prop('tags').locator('.doc-prop-empty').innerText()) === 'Empty');
  const publicSwitch = prop('public').getByRole('switch', { name: 'Public' });
  expect('a Public switch that is off', !(await publicSwitch.isChecked()));
  await page.screenshot({ path: `${out}/docprops-0-empty.png` });
  // The document keeps its own row beside its Details, none of it in the drawer's head (card 1241).
  await pageRowKept(page, 'with its Details open beside it');
  // Each grip in the gutter at the left of its own name, a little room between them, nothing of it past the drawer's
  // edge (card 1210, `grips.mjs`); pointed at, shown.
  await prop('tags').locator('dt').hover();
  await page.screenshot({ path: `${out}/docprops-0-grip.png` });
  const astray = await gripsAstray(props.first(), 1280);
  expect(`each grip of a document's properties beside its own name, with room of its own: ${astray.join('; ')}`, astray.length === 0);
  expect('a grip on each of them', (await props.first().locator('.carry-grip').count()) === 2);

  // Pressing Empty writes a tag in place: a new one typed in.
  await prop('tags').getByRole('button', { name: 'Tags: Empty' }).click();
  const typing = prop('tags').locator('.doc-prop-pick input');
  await typing.waitFor();
  await typing.fill('visiting');
  await typing.press('Enter');
  // Left by pressing beside it (its name, which takes no caret), the tag is written.
  const tagged = await written(() => prop('tags').locator('dt').click());
  expect(`the tag to be kept for the document, got ${JSON.stringify(tagged.data?.tags)}`, JSON.stringify(tagged.data?.tags) === '["visiting"]');
  await prop('tags').locator('.tag', { hasText: 'visiting' }).waitFor();
  expect('the file to be as it was, with no block written into it', (await onDisk('hours.md')) === HOURS);
  await page.screenshot({ path: `${out}/docprops-1-tagged.png` });

  // Public on puts the mark on the file's first line, and nothing else of it changes; off takes it away.
  await written(() => publicSwitch.click());
  expect(`the mark on the first line of the file and nothing else changed, got ${JSON.stringify(await onDisk('hours.md'))}`, (await onDisk('hours.md')) === `<!-- public -->\n\n${HOURS}`);
  expect('the switch to be on', await publicSwitch.isChecked());
  await page.screenshot({ path: `${out}/docprops-2-public.png` });
  await written(() => publicSwitch.click());
  expect('the file as it was once the mark is taken off', (await onDisk('hours.md')) === HOURS);
  // Nothing of the mark is in what is written as blocks.
  expect('the mark not to be shown as words of the document', (await page.locator('.ProseMirror', { hasText: '<!--' }).count()) === 0);

  // A guide that is public says so.
  await cli('record', 'set', 'shop-docs:guides:prices', 'tags=visiting,money');
  await cli('record', 'set', 'shop-docs:guides:returns', 'tags=money');
  expect('the guides to be unchanged on disk by their tags', (await onDisk('guides/prices.md')) === '# Prices\n\nFair.\n');
  await page.locator('.nav').getByRole('button', { name: 'Docs', exact: true }).first().click();
  await page.getByRole('heading', { name: 'Shop docs', level: 1 }).waitFor();
  await line('What is the shop').locator('.rows-line').click({ modifiers: ['Control'] });
  await page.locator('.topic-page[data-file$="about.md"]').waitFor();
  const guide = (await propsOf(page)).locator('[data-prop="public"]').getByRole('switch', { name: 'Public' });
  expect('the guide marked public to show Public on', await guide.isChecked());
  expect('the guide unchanged on disk', (await onDisk('about.md')) === GUIDE);

  // The library grouped by tags: a document with two in each band.
  await page.locator('.nav').getByRole('button', { name: 'Docs', exact: true }).first().click();
  await page.getByRole('heading', { name: 'Shop docs', level: 1 }).waitFor();
  await line('Prices').waitFor();
  // What it is gathered by is the Group line of its Tools panel.
  await (await openGroup(page)).getByRole('radio', { name: 'Tags', exact: true }).click();
  const band = (name) => page.locator('.bands-band', { has: page.locator('.bands-head', { hasText: name }) });
  await band('money').locator('.library-line', { hasText: 'Returns' }).waitFor();
  await band('visiting').locator('.library-line', { hasText: 'Opening hours' }).waitFor();
  const inBand = async (name) => (await band(name).locator('.library-line .rows-line > .truncate:first-child').allInnerTexts()).sort();
  expect(`Prices in both money and visiting, got ${JSON.stringify([await inBand('money'), await inBand('visiting')])}`, JSON.stringify(await inBand('money')) === JSON.stringify(['Prices', 'Returns']) && JSON.stringify(await inBand('visiting')) === JSON.stringify(['Opening hours', 'Prices']));
  await page.screenshot({ path: `${out}/docprops-3-grouped.png` });

  // Held to one tag by its Filter's dropdown (`viewtune.tsx`), the Tools panel put away first: only what has it is listed.
  await closeTools(page);
  const dropdown = page.locator('.dropdown[role="dialog"]');
  await page.locator('.view .view-filter-open').first().click();
  await dropdown.locator('.tune-pick-box').fill('Tags');
  await page.keyboard.press('Enter');
  await dropdown.locator('.tune-thing', { hasText: /^visiting$/ }).locator('input').check();
  await page.keyboard.press('Escape');
  await dropdown.waitFor({ state: 'detached' });
  await line('Returns').waitFor({ state: 'detached' });
  const shown = (await page.locator('.library-line .rows-line > .truncate:first-child').allInnerTexts()).sort();
  expect(`only the documents tagged visiting, got ${JSON.stringify(shown)}`, JSON.stringify([...new Set(shown)]) === JSON.stringify(['Opening hours', 'Prices']));
  await page.screenshot({ path: `${out}/docprops-4-held.png` });

  await browser.close();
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
