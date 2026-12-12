// A row under a row opens into its own fields, read there and changed in its details (card 1186; the owner, of a
// product whose listings were each a name alone: Product › Etsy › its title and description; then "make it so you can
// edit only in the details panel").
//
//   DAEMON=../target/debug/factory node scripts/rowfields.mjs [out-dir]
//
// A shop's listings name its products. A product opened in its table lists its listings, each closed line saying the
// start of its title after its name; its name's tip says it opens that listing. Etsy is opened with Enter on its
// arrow: its own fields, not the product it is under nor the name the line says, those that say nothing folded behind
// Show 3 empty, the long description cut to four lines with Show all. Tab goes across them; Enter on the title opens
// the listing's details at it, its box open with the caret in it, where it is changed with the keys and read back from
// the daemon, and the value in place says it; nothing is changed in place. Edit opens the details too. The description
// changed through the API is drawn again in place. Show 3 empty shows the rest. Escape closes it and puts the caret
// back on its arrow; its name opens the listing in its drawer. At a phone's width, within the window, a tap on a value
// opens the details at it. Pictures at 1280 and 390, the
// line closed and Etsy open, before anything is asserted, so that a run on the client before the change is the
// picture of before. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'rowfields-data');
const home = join(out, 'rowfields-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

const TITLE = 'A Creek in St. Thomas by Camille Pissarro, 1856 | Museum Quality Matte Art Print | Caribbean Landscape Wall Art';
const ABOUT =
  'A golden evening on a quiet Caribbean creek, painted by Camille Pissarro in 1856, years before he helped found Impressionism. ' +
  'Palm trees crowd one bank while a band of hazy, mauve-pink mountains runs along the far horizon. The low sun slips through the ' +
  'palms and lays a soft streak of light across the still water, under a pale turquoise sky with a few drifting pink clouds. A lone ' +
  'figure with a long stick walks the shore, small against the landscape. Pissarro was born on St. Thomas, in what is now the US ' +
  'Virgin Islands, and painted this scene of his birthplace in Paris. Museum-quality matte paper, 250 gsm, uncoated, off-white and ' +
  'archival, printed in full colour on one side, unframed, and printed on demand when you order.';

let failed = null;
// The page being looked at, pictured as it is where the check fails.
let looked = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const shop = blueprint({
    name: 'shop-listings',
    holds: ['projects'],
    steps: [
      { key: 'products', do: 'collection.ensure', with: { name: 'products', fields: { name: { type: 'text', required: true, calls: 1 }, artist: { type: 'text' } } } },
      {
        key: 'listings',
        do: 'collection.ensure',
        with: {
          name: 'listings',
          fields: {
            name: { type: 'text', required: true, calls: 1 },
            product: { type: 'record', of: 'products' },
            title: { type: 'text' },
            description: { type: 'text' },
            tags: { type: 'list' },
            status: { type: 'choice', of: ['draft', 'active'] },
            notes: { type: 'text' },
            link: { type: 'text' },
            views: { type: 'number' },
          },
        },
      },
    ],
  });
  await loaded(cli, home, shop);
  await cli('apply', 'shop-listings', '--project', 'shop');
  const add = (table, ...fields) => cli('record', 'add', 'shop', table, ...fields);
  await add('products', 'name=A Creek in St. Thomas', 'artist=Camille Pissarro');
  await add('listings', 'name=Etsy', 'product=shop-products-1', `title=${TITLE}`, `description=${ABOUT}`, 'tags=pissarro,caribbean wall art,impressionist print', 'status=draft');
  await add('listings', 'name=Shopify', 'product=shop-products-1', 'title=A Creek in St. Thomas, Pissarro', 'description=A matte print.', 'status=active');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const signedIn = async (context) => {
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/shop/products`);
    await page.locator('.panes').or(page.getByLabel('Email')).first().waitFor();
    if (await page.getByLabel('Email').count()) {
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    }
    await page.locator('table.grid tbody tr[data-row="shop-products-1"]').waitFor();
    return page;
  };
  const turn = (page, called) => page.getByRole('button', { name: `Open what is in ${called}`, exact: true });
  const listing = (page, called) => page.locator('tr.grid-within .within-row', { has: page.locator(':scope > .within-line .within-name', { hasText: called }) });
  const line = (page, called) => listing(page, called).locator(':scope > .within-line');
  const product = async (page) => {
    await turn(page, 'A Creek in St. Thomas').click();
    await listing(page, 'Shopify').waitFor();
  };

  const desk = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await signedIn(desk);
  looked = page;
  const phone = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: process.env.SCHEME ?? 'dark' });
  const small = await signedIn(phone);

  // The pictures first: the product opened, its listings closed, and then Etsy opened, at each width.
  await product(page);
  await page.screenshot({ path: `${out}/rowfields-1-closed.png` });
  await product(small);
  await small.screenshot({ path: `${out}/rowfields-2-closed-phone.png` });
  // Opened from the keys: the caret on Etsy's arrow, and Enter.
  await turn(page, 'Etsy').focus();
  await page.keyboard.press('Enter');
  const etsy = listing(page, 'Etsy').locator('.within-props');
  await etsy.locator('[data-prop="description"]').waitFor();
  await page.screenshot({ path: `${out}/rowfields-3-open.png` });
  await turn(small, 'Etsy').tap();
  const etsyThere = listing(small, 'Etsy').locator('.within-props');
  await etsyThere.locator('[data-prop="description"]').waitFor();
  await etsyThere.scrollIntoViewIfNeeded();
  await small.screenshot({ path: `${out}/rowfields-4-open-phone.png` });

  // Closed, a line says the start of its row's title after its name, and its name says it opens that one.
  const hint = await line(page, 'Shopify').locator('.within-hint').innerText();
  expect(`Shopify's closed line to say its title, got ${hint}`, hint.trim() === 'A Creek in St. Thomas, Pissarro');
  const tip = await line(page, 'Shopify').locator('.within-name').getAttribute('title');
  expect(`its name's tip to say it opens that listing, got ${tip}`, tip === 'Open this listing');
  expect('no hint on the line once it is open', (await line(page, 'Etsy').locator('.within-hint').count()) === 0);

  // Opened, its own fields: not the product it is under, nor the name its line says; those that say nothing folded away.
  const shown = await etsy.locator('[data-prop]').evaluateAll((all) => all.map((one) => one.dataset.prop));
  expect(`Etsy's own fields that say something, got ${shown}`, shown.join() === 'status,tags,description,title');
  const empties = etsy.getByRole('button', { name: 'Show 3 empty', exact: true });
  await empties.waitFor();
  // The long description shows four whole lines, and Show all.
  const words = etsy.locator('[data-prop="description"] .doc-prop-words');
  const folded = await words.evaluate((one) => ({ height: one.clientHeight, whole: one.scrollHeight, line: parseFloat(getComputedStyle(one).lineHeight) }));
  expect(`the description cut to four lines, got ${JSON.stringify(folded)}`, Math.abs(folded.height - 4 * folded.line) <= 1 && folded.whole > folded.height + folded.line);
  await etsy.getByRole('button', { name: 'Show all', exact: true }).click();
  await etsy.getByRole('button', { name: 'Show less', exact: true }).waitFor();
  const whole = await words.evaluate((one) => ({ height: one.clientHeight, whole: one.scrollHeight }));
  expect(`the description whole after Show all, got ${JSON.stringify(whole)}`, whole.whole <= whole.height + 1);

  // Tab goes across its fields, from its arrow to its title.
  await line(page, 'Etsy').locator('.within-turn').focus();
  const at = () => page.evaluate(() => document.activeElement?.closest('[data-prop]')?.getAttribute('data-prop') ?? document.activeElement?.className ?? '');
  const passed = [];
  for (let presses = 0; presses < 12 && passed.at(-1) !== 'title'; presses += 1) {
    await page.keyboard.press('Tab');
    passed.push(await at());
  }
  expect(`Tab to come to the title across the fields, got ${passed}`, passed.at(-1) === 'title' && ['status', 'tags', 'description'].every((one) => passed.includes(one)));
  // Enter on it opens the listing's details at the title, its box open with the caret in it: changed there with the keys,
  // and Tab on to the next keeps it. Nothing of it is changed in place.
  const drawer = page.locator('.drawer[data-rest]');
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => !!document.activeElement?.closest('.drawer [data-prop="title"] .doc-prop-pick'));
  expect('no editor in place', (await etsy.locator('.doc-prop-pick').count()) === 0);
  await page.keyboard.press('Control+A');
  await page.keyboard.type('A Creek in St. Thomas, a Pissarro print');
  await page.keyboard.press('Tab');
  await drawer.locator('.row-props [data-prop="title"] .doc-prop-value', { hasText: 'a Pissarro print' }).waitFor();
  const record = async () => JSON.parse((await cli('record', 'show', 'shop-listings-1', '--json')).stdout).data;
  const saved = (await record()).title;
  expect(`the title saved, got ${saved}`, saved === 'A Creek in St. Thomas, a Pissarro print');
  // The value in place says it, with nothing read again by hand.
  await etsy.locator('[data-prop="title"] .doc-prop-value', { hasText: 'a Pissarro print' }).waitFor();
  await page.screenshot({ path: `${out}/rowfields-5-edited.png` });
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });
  // Edit, under its fields, opens its details too.
  await etsy.getByRole('button', { name: 'Edit', exact: true }).click();
  await drawer.locator('.row-props [data-prop="title"]').waitFor();
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });

  // Changed elsewhere (an agent, another tab), it is drawn again where it is open.
  await cli('record', 'set', 'shop-listings-1', 'description=Written again by somebody else.');
  await etsy.locator('[data-prop="description"] .doc-prop-value', { hasText: 'Written again by somebody else.' }).waitFor();

  // Show 3 empty shows the rest, in their places; Hide empty folds them again.
  await empties.click();
  await etsy.locator('[data-prop="views"]').waitFor();
  const all = await etsy.locator('[data-prop]').evaluateAll((every) => every.map((one) => one.dataset.prop));
  expect(`every field of its own once the empty ones are shown, got ${all}`, ['notes', 'link', 'views'].every((one) => all.includes(one)) && !all.includes('product') && !all.includes('name'));
  await page.screenshot({ path: `${out}/rowfields-6-empties.png` });
  await etsy.getByRole('button', { name: 'Hide empty', exact: true }).click();
  await etsy.locator('[data-prop="views"]').waitFor({ state: 'detached' });

  // Escape, with the caret among its fields, closes it and puts the caret back on its arrow.
  await etsy.locator('[data-prop="status"] .doc-prop-value').focus();
  await page.keyboard.press('Escape');
  await etsy.waitFor({ state: 'detached' });
  const back = await page.evaluate(() => document.activeElement?.getAttribute('aria-label'));
  expect(`the caret back on Etsy's arrow, got ${back}`, back === 'Open what is in Etsy');
  expect('the product still open', (await listing(page, 'Shopify').count()) === 1);
  const after = await line(page, 'Etsy').locator('.within-hint').innerText();
  expect(`Etsy's closed line to say its new title, got ${after}`, after.trim() === 'A Creek in St. Thomas, a Pissarro print');

  // Its name opens that listing, in its drawer.
  await line(page, 'Etsy').locator('.within-name').click();
  await drawer.locator('.row-props [data-prop="title"]', { hasText: 'a Pissarro print' }).waitFor();
  await page.keyboard.press('Escape');
  await desk.close();

  // At a phone's width: within the window, and a tap on a value opens the details at it, its editor open.
  const wide = await small.evaluate(() => document.documentElement.scrollWidth);
  expect(`the page no wider than the phone, got ${wide}`, wide <= 390);
  const right = await etsyThere.evaluate((one) => one.getBoundingClientRect().right);
  expect(`Etsy's fields within the phone's width, to ${right}`, right <= 390);
  await etsyThere.locator('[data-prop="status"] .doc-prop-value').tap();
  await small.locator('.drawer [data-prop="status"] .doc-prop-pick').waitFor();
  expect('no editor in place on the phone', (await etsyThere.locator('.doc-prop-pick').count()) === 0);
  await small.screenshot({ path: `${out}/rowfields-7-phone-editing.png` });
  await phone.close();

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await looked?.screenshot({ path: `${out}/rowfields-failed.png` }).catch(() => undefined);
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
