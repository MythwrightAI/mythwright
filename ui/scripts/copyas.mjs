// Copy as JSON, YAML, TOML, XML or CSV beside a value shown Raw or as a tree (`views/jsonview.tsx`, `copyas.ts`,
// card 1084).
//
//   DAEMON=../target/debug/factory node scripts/copyas.mjs [out-dir]
//
// Ada applies from a terminal a blueprint of her own whose one step says an event for each of a list of rows. Its step
// opened from the run's graph shows what it Received (the topic and the rows) with Copy and, beside it, the menu of
// forms. At 1280 and 390 wide: the menu opened by the keys (Tab to it, Enter, the arrows, a letter, End, Escape) and by
// the pointer, each form copied and read off the clipboard, and each well formed: the JSON parses to the value, the
// YAML and TOML are what `copyas.ts` writes (TOML saying it leaves out the key that is null), the XML has one root,
// `value`. CSV is offered disabled for an object, with why, and pressing it copies nothing; for what the step Gave,
// a list of rows, it copies the rows under the expected header. Copy itself still gives the JSON. The menu stands
// inside the window under what opened it (`copyas-*-<width>.png`). The environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `copyas-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// Rows with what a form has to take care of: a comma, a quote, a line break, a key with a space, a null.
const ROWS = [
  { name: 'Tea', price: 3, 'in stock': true },
  { name: 'Cake, lemon', price: 4.5, note: 'says "fresh"\nbaked today' },
  { name: 'Bün', note: null },
];
const BLUEPRINT = blueprint({ name: 'rows', description: 'An event said for each row.', steps: [{ key: 'said', do: 'emit', with: { topic: 'row.said' }, each: ROWS }] });

const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await loaded(cli, home, BLUEPRINT);
  const applied = JSON.parse((await cli('api', 'POST', '/api/apply', '--body', JSON.stringify({ blueprint: 'rows', wait: false }))).stdout);
  if (!applied.run) throw new Error(`expected a run, got ${JSON.stringify(applied)}`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });

  for (const width of [1280, 390]) {
    const problems = [];
    const context = await browser.newContext({ viewport: { width, height: width > 400 ? 900 : 844 }, colorScheme: scheme });
    await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: url });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/run/${applied.run}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    const graph = page.locator('.view:not([hidden]) .run-graph');
    await graph.locator('.run-node[data-node="said"][data-lit="ok"]').waitFor();
    const step = JSON.parse((await cli('api', 'GET', `/api/runs/${applied.run}`)).stdout).steps.find((one) => one.step === 'said');
    const gave = step.output;
    // What it was handed, as the run keeps it: its `with` and the rows it was done for, each row's keys in order by name.
    const RECEIVED = { ...step.decided.with, each: step.decided.each };
    expect(`the step handed the topic and the rows, got ${JSON.stringify(RECEIVED)}`, RECEIVED.topic === 'row.said' && RECEIVED.each.length === ROWS.length);
    expect(`the step to have given a list of rows, got ${JSON.stringify(gave)}`, Array.isArray(gave) && gave.length === ROWS.length);

    await graph.locator('.run-node[data-node="said"]').click();
    const drawer = drawerAtRest(page);
    const received = drawer.locator('.step-part-received .json-view');
    await received.locator('pre.step-received').waitFor();

    const clipboard = () => page.evaluate(() => navigator.clipboard.readText());
    const SENTINEL = 'nothing copied yet';
    const forget = () => page.evaluate((text) => navigator.clipboard.writeText(text), SENTINEL);
    const menu = page.locator('.jv-forms[role="menu"]');
    const line = (name) => menu.locator(`[role="menuitem"][data-form="${name.toLowerCase()}"]`);
    const focused = (locator) => locator.evaluate((one) => one === document.activeElement);
    const opener = received.locator('.jv-copy-as');
    const copies = received.locator('.jv-copies');
    /** What was copied as `form`, once Copy says it was. */
    const copiedAs = async (name) => {
      await received.locator(`.jv-copies[data-copied="copied"][data-as="${name}"]`).waitFor();
      return clipboard();
    };
    // What `copyas.ts` writes, read only once the menu is there to have copied it.
    const writes = async (form, value) => {
      const { writtenAs } = await import('../src/copyas.ts');
      const written = writtenAs(form, value);
      if (!('text' in written)) throw new Error(`expected ${form} to write ${JSON.stringify(value)}`);
      return written.text;
    };

    // ── Copy itself, as it was: the JSON ─────────────────────────────────
    await forget();
    await received.getByRole('button', { name: 'Copy What it was handed as JSON' }).click();
    await received.locator('.jv-copy[data-copied="copied"]').waitFor();
    const asJson = await clipboard();
    expect(`Copy to give the JSON as it did, got ${asJson}`, asJson === JSON.stringify(RECEIVED, null, 2));
    expect('Copy to say Copied, with no form named', (await received.locator('.jv-copy').innerText()) === 'Copied');

    // ── The keys: Tab to the menu's button, Enter, the arrows ────────────
    await received.locator('.jv-copy').focus();
    await page.keyboard.press('Tab');
    expect('Tab to go from Copy to what opens the menu', await focused(opener));
    expect('the menu said to be closed', (await opener.getAttribute('aria-expanded')) === 'false');
    await page.keyboard.press('Enter');
    await menu.waitFor();
    expect('the menu said to be open', (await opener.getAttribute('aria-expanded')) === 'true');
    const names = await menu.locator('[role="menuitem"] .truncate').allInnerTexts();
    expect(`the forms in order, got ${names}`, names.join() === 'JSON,YAML,TOML,XML,CSV');
    expect('the keyboard on the first form, opened by the keys', await focused(line('JSON')));
    await page.keyboard.press('ArrowDown');
    expect('Down to YAML', await focused(line('YAML')));
    await forget();
    await page.keyboard.press('Enter');
    const yaml = await copiedAs('YAML');
    expect(`the YAML of what it was handed, got\n${yaml}`, yaml === (await writes('yaml', RECEIVED)) && yaml.startsWith('topic: row.said\neach:\n  - in stock: true\n    name: Tea\n'));
    expect('the menu put away once a form is copied', (await menu.count()) === 0);
    expect('the keyboard back on what opened it', await focused(opener));
    expect('Copy saying which form it copied', (await received.locator('.jv-copy').innerText()) === 'Copied YAML');

    // ── A letter goes to a form; TOML says what it leaves out ────────────
    await page.keyboard.press('Enter');
    await menu.waitFor();
    await page.keyboard.press('t');
    expect('t to TOML', await focused(line('TOML')));
    const tomlSays = await line('TOML').innerText();
    expect(`TOML to say it leaves out the key that is null, got ${tomlSays}`, tomlSays.includes('Leaves out 1 key that is null: TOML has no null.'));
    await forget();
    await page.keyboard.press('Enter');
    const toml = await copiedAs('TOML');
    expect(`the TOML of what it was handed, its rows as tables one after another, got\n${toml}`, toml === (await writes('toml', RECEIVED)) && toml.startsWith('topic = "row.said"\n\n[[each]]\n"in stock" = true\nname = "Tea"\nprice = 3\n') && !toml.includes('null'));

    // ── CSV cannot say an object: offered disabled, with why, copying nothing ─
    await page.keyboard.press('Enter');
    await menu.waitFor();
    await page.keyboard.press('End');
    const csvLine = line('CSV');
    expect('End to CSV, which the keyboard reaches though it is disabled', await focused(csvLine));
    expect('CSV said disabled', (await csvLine.getAttribute('aria-disabled')) === 'true');
    const why = 'CSV needs a list of rows, and this is an object.';
    expect(`CSV's tip saying why, got ${await csvLine.getAttribute('title')}`, (await csvLine.getAttribute('title')) === why && (await csvLine.innerText()).includes(why));
    await forget();
    await page.keyboard.press('Enter');
    expect('the menu still open once a disabled form is pressed', (await menu.count()) === 1);
    expect('nothing copied by a disabled form', (await clipboard()) === SENTINEL);
    expect('Copy saying nothing of it', (await copies.getAttribute('data-copied')) !== 'copied' || (await copies.getAttribute('data-as')) !== 'CSV');
    await page.keyboard.press('Escape');
    await menu.waitFor({ state: 'detached' });
    expect('Escape putting the menu away with the keyboard back on what opened it', await focused(opener));
    expect('Escape leaving the drawer open', (await drawer.count()) === 1);

    // ── The pointer: JSON, then XML; the menu inside the window ──────────
    await opener.click();
    await menu.waitFor();
    const at = await opener.boundingBox();
    const box = await menu.boundingBox();
    expect(`the menu inside the window, under what opened it or over it, got ${JSON.stringify({ at, box, width })}`, box.x >= 0 && box.x + box.width <= width + 0.5 && (box.y >= at.y + at.height - 0.5 || box.y + box.height <= at.y + 0.5));
    await page.screenshot({ path: `${out}/copyas-1-menu-${width}-${scheme}.png` });
    await forget();
    await line('JSON').click();
    const json = await copiedAs('JSON');
    expect(`the JSON to parse to what it was handed, got\n${json}`, JSON.stringify(JSON.parse(json)) === JSON.stringify(RECEIVED));
    await opener.click();
    await forget();
    await line('XML').click();
    const xml = await copiedAs('XML');
    const parsed = await page.evaluate((text) => {
      const doc = new DOMParser().parseFromString(text, 'application/xml');
      return { error: doc.getElementsByTagName('parsererror').length > 0, roots: doc.children.length, root: doc.documentElement.tagName, items: doc.querySelectorAll('value > each > item').length, key: doc.querySelector('item[key="in stock"]')?.textContent, nulls: doc.querySelectorAll('note[null="true"]').length, note: doc.querySelectorAll('note')[0]?.textContent };
    }, xml);
    expect(`the XML well formed with one root, value, got ${JSON.stringify(parsed)}\n${xml}`, !parsed.error && parsed.roots === 1 && parsed.root === 'value' && parsed.items === 3 && parsed.key === 'true' && parsed.nulls === 1 && parsed.note === 'says "fresh"\nbaked today');

    // ── A press outside puts it away; a press on disabled CSV copies nothing ─
    await opener.click();
    await menu.waitFor();
    await forget();
    // Pressed though it is said disabled (Playwright waits for a line said so to be enabled).
    await line('CSV').click({ force: true });
    expect('nothing copied by pressing a disabled form', (await clipboard()) === SENTINEL && (await menu.count()) === 1);
    await drawer.locator('.step-part-received .step-part-head').click();
    await menu.waitFor({ state: 'detached' });

    // ── What it gave, a list of rows: CSV under the header expected ──────
    const gaveView = drawer.locator('.step-part-gave .json-view');
    await gaveView.waitFor();
    await gaveView.locator('.jv-copy-as').click();
    await menu.waitFor();
    expect('CSV offered for a list of rows', (await line('CSV').getAttribute('aria-disabled')) === null);
    expect('TOML disabled for a list, with why', (await line('TOML').getAttribute('title')) === 'TOML needs a table at the top, and this is a list.');
    await page.screenshot({ path: `${out}/copyas-2-rows-${width}-${scheme}.png` });
    await forget();
    await line('CSV').click();
    await gaveView.locator('.jv-copies[data-copied="copied"][data-as="CSV"]').waitFor();
    const csv = await clipboard();
    const lines = csv.split('\r\n');
    const header = [...new Set(gave.flatMap((one) => Object.keys(one)))].join(',');
    expect(`the CSV's header the keys of the rows, a line for each row, got ${JSON.stringify(csv)}`, lines[0] === header && lines.length === gave.length + 2 && lines.at(-1) === '' && csv === (await writes('csv', gave)));

    if (problems.length) throw new Error(`errors in the page at ${width}:\n${problems.join('\n')}`);
    await context.close();
  }
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/copyas-failed-${nth}.png` }).catch(() => undefined);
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
