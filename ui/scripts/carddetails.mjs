// A card's Details written as a document is, with the composer's tools over it:
//
//   DAEMON=../target/debug/factory node scripts/carddetails.mjs [out-dir]
//
// Opened in the drawer, a card's Details are as tall as twenty lines, the
// composer's tools along their top. `# Goal` typed is a heading as it is
// typed; a line made a list with the toolbar's Bulleted list, and an item
// typed under it, are a list; a word chosen and bolded with Ctrl and B is
// bold. Source shows the Markdown it is kept as, and shows it formatted
// again; saved, the card's body is that Markdown, read through `mw record
// show`. Tab goes from the title into Details and from Details on to the
// next input, the tools being reached with Alt and F10. A card written by
// `mw` with headings, a list in a list, code, a link and a table opens
// formatted; saved with nothing changed its body is what `mw` wrote, byte
// for byte, and with one word added to its last line only that line is
// written again. A link is made with the tool, saying where it leads. A new
// card's form has the same box; what is typed there is the card's body as
// it is added. A row's long field in its form is the same box. On a
// phone's width the box and its tools are inside the window, nothing
// scrolling sideways. Whoever may not change a card cannot write in it.
// Pictures are `carddetails-*.png`. The environment variables are those of
// walkthrough.mjs, and `LOOK`.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { sized } from './looked.ts';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'carddetails-data');
const home = join(out, 'carddetails-home');

// As an agent or `mw` writes a card: a list straight under the words it follows, starred and nested, a fence, a table.
const WRITTEN = [
  '## Why',
  '',
  'The details are a plain box, and [the composer](https://example.org/composer) has tools.',
  '',
  'Wanted:',
  '* **The same editor**, formatted as it is typed',
  '    * headings and lists',
  '* the toolbar over it',
  '',
  '```ts',
  'const kept = true;',
  '```',
  '',
  '| Part | Done |',
  '|------|-----:|',
  '| box  | yes  |',
  '',
  'Last line',
].join('\n');

const NOTES = blueprint({
  name: 'notes',
  description: 'A table of notes, each with words that run long.',
  holds: ['projects'],
  steps: [{ key: 'notes', do: 'collection.ensure', with: { name: 'notes', fields: { title: { type: 'text', required: true }, words: { type: 'text' } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
/** A record's field as `mw record show` says it, exactly. */
const fieldOf = async (id, name) => JSON.parse((await cli('record', 'show', id, '--json')).stdout).data[name];

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Plan the sale', '--status', 'backlog');
  await cli('board', 'add', 'shop', 'Written by hand', '--status', 'backlog', '--body', WRITTEN);
  await loaded(cli, home, NOTES);
  await cli('apply', 'notes', '--project', 'shop');
  await cli('record', 'add', 'shop', 'notes', 'title=Opening hours', `words=## Hours\n\n- Monday to Friday, nine to five, and **Saturday** mornings when the market is on in the square.`);
  const [plain, written] = ['shop-1', 'shop-2'];
  expect(`the card written by mw to hold what it was given, got ${JSON.stringify(await fieldOf(written, 'body'))}`, (await fieldOf(written, 'body')) === WRITTEN);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  /** A page signed in as Ada, holding `holds` where it is said, on the board, `width` wide. */
  const signedIn = async ({ holds = null, width = sized(1440), height = 900 } = {}) => {
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    if (holds) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = holds;
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.evaluate(() => (location.hash = '#/board/shop'));
    await page.locator('.board [data-card]').first().waitFor();
    return page;
  };
  /** The card's form in the drawer, opened from the board, with its Details drawn as a document is. */
  const opened = async (page, id) => {
    await page.locator(`.board [data-card="${id}"]`).click();
    const drawer = drawerAtRest(page);
    const form = drawer.locator('form.card-form');
    await form.locator('.card-details .ProseMirror').waitFor();
    return { drawer, form, details: form.getByRole('textbox', { name: 'Details', exact: true }), tools: form.locator('.card-details .write-box-tools') };
  };
  /** What the box shows, as the kinds of block in it and their words. */
  const shown = (details) =>
    details.evaluate((box) => [...box.children].map((one) => `${one.tagName.toLowerCase()}:${one.textContent}`));
  const page = await signedIn();

  // ---- written in: a heading, a list from the toolbar, a word made bold with its key ------------
  let { drawer, form, details, tools } = await opened(page, plain);
  const room = await form.locator('.card-details').evaluate((box) => {
    const host = box.querySelector('.write-box-host');
    return host.getBoundingClientRect().height / (Number.parseFloat(getComputedStyle(host).lineHeight) || 18);
  });
  expect(`a card's details at least 18 lines tall as the form opens, got ${room.toFixed(1)}`, room >= 18);
  const named = await tools.getByRole('button').evaluateAll((all) => all.map((one) => one.getAttribute('aria-label') ?? one.textContent.trim()));
  for (const tool of ['Bold', 'Italic', 'Kind of line', 'Link', 'Numbered list', 'Bulleted list', 'Quotation', 'Code', 'Block of code', 'Source']) expect(`the tool ${tool} over the details, got ${named.join(' | ')}`, named.includes(tool));
  expect(`no underline or strikethrough over the details, which Markdown keeps none of, got ${named.join(' | ')}`, !named.includes('Underline') && !named.includes('Strikethrough'));

  // Tab from the title goes into the details, and from them on to the next input, past the tools.
  await form.getByLabel('Title', { exact: true }).focus();
  await page.keyboard.press('Tab');
  expect('Tab from the title to go into the details', await details.evaluate((box) => box === document.activeElement));
  await page.keyboard.press('Tab');
  expect(`Tab from the details to go on to the labels, got ${await page.evaluate(() => document.activeElement?.getAttribute('aria-label') ?? document.activeElement?.tagName)}`, await page.evaluate(() => document.activeElement?.closest('.select') !== null && document.activeElement?.getAttribute('aria-label') === 'Labels'));
  // Alt and F10 reach the tools; the arrows go along them; Escape is back in the box.
  await details.click();
  await page.keyboard.press('Alt+F10');
  expect('Alt and F10 to reach the first tool', await page.evaluate(() => document.activeElement?.getAttribute('aria-label') === 'Bold'));
  await page.keyboard.press('ArrowRight');
  expect('the arrow to go on to the next tool', await page.evaluate(() => document.activeElement?.getAttribute('aria-label') === 'Italic'));
  await page.keyboard.press('Escape');
  expect('Escape to be back in the box', await details.evaluate((box) => box === document.activeElement));

  await page.keyboard.type('# Goal');
  await page.keyboard.press('Enter');
  await details.locator('h1', { hasText: 'Goal' }).waitFor();
  await page.keyboard.type('First thing');
  await tools.getByRole('button', { name: 'Bulleted list', exact: true }).click();
  await details.locator('ul > li', { hasText: 'First thing' }).waitFor();
  await page.keyboard.press('End');
  await page.keyboard.press('Enter');
  await page.keyboard.type('second word');
  for (let at = 0; at < 4; at++) await page.keyboard.press('Shift+ArrowLeft');
  // The editor learns of a selection a moment after the browser makes it: the key is pressed once it is made.
  await page.waitForFunction(() => getSelection().toString() === 'word');
  await page.keyboard.press('Control+b');
  await details.locator('ul > li strong', { hasText: 'word' }).waitFor();
  expect(`the box to show a heading and a list of two, got ${JSON.stringify(await shown(details))}`, JSON.stringify(await shown(details)) === JSON.stringify(['h1:Goal', 'ul:First thingsecond word']));
  await page.screenshot({ path: `${out}/carddetails-formatted.png` });

  // Source shows the Markdown, and formatted again shows what it showed.
  const typed = '# Goal\n\n- First thing\n- second **word**';
  await tools.getByRole('button', { name: 'Source', exact: true }).click();
  const source = form.getByRole('textbox', { name: 'Details', exact: true });
  await form.locator('textarea.write-box-source-text').waitFor();
  expect(`Source to show the Markdown, got ${JSON.stringify(await source.inputValue())}`, (await source.inputValue()) === typed);
  await page.screenshot({ path: `${out}/carddetails-source.png` });
  await tools.getByRole('button', { name: 'Source', exact: true }).click();
  await details.locator('ul > li strong', { hasText: 'word' }).waitFor();
  await form.getByRole('button', { name: 'Save', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  await expectSoon(async () => (await fieldOf(plain, 'body')) === typed, async () => `the card's body to be the Markdown typed, got ${JSON.stringify(await fieldOf(plain, 'body'))}`);

  // ---- a card written by `mw`: shown formatted, saved as it was, and changed where it was changed ----
  ({ drawer, form, details, tools } = await opened(page, written));
  const kinds = await shown(details);
  expect(`the card written by mw to be shown formatted, got ${JSON.stringify(kinds)}`, JSON.stringify(kinds.map((one) => one.split(':')[0])) === JSON.stringify(['h2', 'p', 'p', 'ul', 'pre', 'pre', 'p']));
  expect('its list to have a list in it', (await details.locator('ul > li > ul > li', { hasText: 'headings and lists' }).count()) === 1);
  expect('its link to be a link', (await details.locator('a[href="https://example.org/composer"]', { hasText: 'the composer' }).count()) === 1);
  expect('its bold to be bold', (await details.locator('strong', { hasText: 'The same editor' }).count()) === 1);
  await page.screenshot({ path: `${out}/carddetails-written.png` });
  await form.getByRole('button', { name: 'Save', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  expect(`saved with nothing changed, the body to be what mw wrote byte for byte, got ${JSON.stringify(await fieldOf(written, 'body'))}`, (await fieldOf(written, 'body')) === WRITTEN);
  ({ drawer, form, details, tools } = await opened(page, written));
  await details.locator('p', { hasText: 'Last line' }).click();
  await page.keyboard.press('End');
  await page.keyboard.type(' and more');
  // A link made with its tool, on words chosen, leading where it is told.
  await details.locator('p', { hasText: 'Last line' }).dblclick({ position: { x: 4, y: 6 } });
  await tools.getByRole('button', { name: 'Link', exact: true }).click();
  const address = form.getByLabel('Where the link leads', { exact: true });
  await address.waitFor();
  await address.fill('https://example.org/last');
  await address.press('Enter');
  await details.locator('a[href="https://example.org/last"]', { hasText: 'Last' }).waitFor();
  await form.getByRole('button', { name: 'Save', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  const edited = WRITTEN.replace('Last line', '[Last](https://example.org/last) line and more');
  await expectSoon(async () => (await fieldOf(written, 'body')) === edited, async () => `only the line changed to be written again, got ${JSON.stringify(await fieldOf(written, 'body'))}`);

  // ---- a new card's form has the same box ------------------------------------------------------
  await page.locator('.view-head .board-acts').getByRole('button', { name: 'Add card', exact: true }).click();
  const adding = drawerAtRest(page).getByRole('form', { name: 'New card', exact: true });
  await adding.locator('.card-details .ProseMirror').waitFor();
  await adding.getByLabel('Title', { exact: true }).fill('Count the till');
  const fresh = adding.getByRole('textbox', { name: 'Details', exact: true });
  await fresh.click();
  await page.keyboard.type('## Steps');
  await page.keyboard.press('Enter');
  await page.keyboard.type('1. Open it');
  await fresh.locator('h2', { hasText: 'Steps' }).waitFor();
  await fresh.locator('ol > li', { hasText: 'Open it' }).waitFor();
  await adding.getByRole('button', { name: 'Add', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  const added = await page.locator('.board [data-card]', { hasText: 'Count the till' }).getAttribute('data-card');
  expect(`the new card's body to be what was typed, got ${JSON.stringify(await fieldOf(added, 'body'))}`, (await fieldOf(added, 'body')) === '## Steps\n\n1. Open it');

  // ---- a row's long field among its properties, pressed to be changed in place (card 1131) ----------------------
  await page.goto(`${url}/shop/notes#shop-notes-1`);
  const row = drawerAtRest(page);
  await row.getByRole('button', { name: 'Words: change it', exact: true }).click();
  const words = row.getByRole('textbox', { name: 'Words', exact: true });
  await words.locator('h2', { hasText: 'Hours' }).waitFor();
  expect('the row\'s long field to be shown formatted, with the tools over it', (await words.locator('li strong', { hasText: 'Saturday' }).count()) === 1 && (await row.locator('.write-box-tools').getByRole('button', { name: 'Bulleted list', exact: true }).count()) === 1);
  await page.screenshot({ path: `${out}/carddetails-row.png` });

  // ---- a phone's width ------------------------------------------------------------------------
  const small = await signedIn({ width: 390, height: 844 });
  const phone = await opened(small, written);
  const fits = await small.evaluate(() => {
    const box = document.querySelector('.card-details').getBoundingClientRect();
    const tools = document.querySelector('.card-details .write-box-tools').getBoundingClientRect();
    return { box: [box.left, box.right], tools: [tools.left, tools.right], sideways: document.scrollingElement.scrollWidth > document.documentElement.clientWidth };
  });
  expect(`on a phone the details and their tools inside the window, nothing sideways: ${JSON.stringify(fits)}`, fits.box[0] >= 0 && fits.box[1] <= 390 && fits.tools[0] >= 0 && fits.tools[1] <= 390 && !fits.sideways);
  expect('on a phone the card shown formatted', (await phone.details.locator('h2', { hasText: 'Why' }).count()) === 1);
  await phone.details.locator('h2').scrollIntoViewIfNeeded();
  await small.screenshot({ path: `${out}/carddetails-phone.png` });
  await small.context().close();

  // ---- whoever may not change a card cannot write in it ------------------------------------------
  const reader = await signedIn({ holds: ['projects:read', 'records:read', 'board:read', 'channels', 'search', 'blueprints:read', 'fleet:read', 'agents:read'] });
  const read = await opened(reader, written);
  expect('the details closed to whoever may not change the card', (await read.details.getAttribute('contenteditable')) === 'false' && (await read.tools.getByRole('button', { name: 'Bold', exact: true }).isDisabled()));
  await reader.context().close();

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

function expect(what, ok) {
  if (!ok) throw new Error(`expected ${what}`);
}

/** What saving wrote is read once the save has answered: the drawer is put away after it, so it is there by then. */
async function expectSoon(ok, what) {
  if (!(await ok())) throw new Error(`expected ${await what()}`);
}
