// New pipeline that fills a table made through its Form alone (card 1292; the owner, 2026-12-10: "can we make this
// tabulated, so there's a more designer friendly option instead of just typing everything?"), by what the page shows.
//
//   DAEMON=../target/debug/factory node scripts/contractform.mjs [out-dir]
//
// Ada's shop has heard `sale.made` from a till's script. At 1280 wide and at 390, the drawer New pipeline that fills a
// table opens on its Form tab; the event is offered among those heard lately and chosen; the fields are set in their
// table (the first two changed, one added, the till put first by its grip's up arrow, a choice given its options).
// Saved with a topic that is no topic and a field that is no name, each refusal is shown at its own part of the Form.
// Put right, the Text tab holds what the Form said (the topic, the till first, its options as a list), a name changed
// there is the Form's once it is shown again, and saved, an event the till says next is a row of the new table. The
// environment variables are those of walkthrough.mjs; pictures at each width (`contractform-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { detailLine } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `contractform-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('emit', 'sale.made', '--data', '{"amount": 3, "till": "north"}', '--from', 'till.sh');
  await cli('blueprint', 'load', 'examples/insights/shaping.js');
  await cli('pipeline', 'set', 'shop', 'examples/insights/build-times.toml');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  for (const width of [1280, 390]) {
    const problems = [];
    const context = await browser.newContext({ viewport: { width, height: width > 600 ? 900 : 844 }, colorScheme: 'dark' });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/#/pipelines/shop`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.view:not([hidden]) .pipelines-page').waitFor();

    // ── Opened on its Form ──
    await detailLine(page, 'New pipeline that fills a table');
    const panel = page.locator('.drawer .contract-form');
    await panel.waitFor();
    await panel.screenshot({ path: `${out}/contractform-${width}-1-opened.png` });
    const form = panel.getByRole('tab', { name: 'Form' });
    expect(`a Form tab, chosen first, at ${width}`, (await form.count()) === 1 && (await form.getAttribute('aria-selected')) === 'true');
    const part = (at) => panel.locator(`.contract-part[data-part="${at}"]`);
    await part('name').locator('input').fill(`Sales ${width}`);
    await part('fills').locator('input').fill(`sales-${width}`);

    // ── The event heard lately offered, and chosen ──
    const heard = panel.locator('button.contract-topic[data-topic="sale.made"]');
    await heard.waitFor();
    expect(`sale.made offered with how many lately, got ${await heard.innerText()}`, /sale\.made\s+\d+/.test(await heard.innerText()));
    await heard.click();
    expect('the topic chosen', (await part('source.topic').locator('input').inputValue()) === 'sale.made');

    // ── The fields as a table: two changed, one added, the till put first by its grip ──
    const row = (at) => panel.locator(`.contract-row[data-field="${at}"]`);
    const cells = async (at, from, to, kind) => {
      await row(at).locator('input').nth(0).fill(from);
      await row(at).locator('input').nth(1).fill(to);
      await row(at).locator('select').selectOption(kind);
    };
    await cells(0, 'amount', 'amount', 'number');
    await cells(1, 'till', 'till', 'choice');
    await row(1).locator('.contract-of input').fill('north, south');
    await panel.getByRole('button', { name: '+ Add a field' }).click();
    await cells(2, 'day', 'Bad Name', 'date');
    await row(1).locator('.contract-grip').focus();
    await page.keyboard.press('ArrowUp');
    expect('the till first once its grip is moved up', (await row(0).locator('input').nth(1).inputValue()) === 'till');
    expect('the grip still held by the keyboard', await row(0).locator('.contract-grip').evaluate((one) => one === document.activeElement));

    // ── Refused, each at its own part ──
    await part('source.topic').locator('input').fill('Sale');
    await panel.getByRole('button', { name: 'Save', exact: true }).click();
    await part('source.topic').locator('.contract-miss').waitFor();
    expect(`the topic's refusal at the topic, got ${await part('source.topic').innerText()}`, /no topic/.test(await part('source.topic').locator('.contract-miss').innerText()));
    const bad = row(2).locator('.contract-miss');
    await bad.waitFor();
    expect(`the field's refusal at its row, got ${await bad.innerText()}`, /no name of a field/.test(await bad.innerText()));
    await panel.screenshot({ path: `${out}/contractform-${width}-2-refused.png` });
    const box = await panel.boundingBox();
    const widest = await panel.evaluate((one) => Math.max(...[...one.querySelectorAll('input, select, button')].map((each) => each.getBoundingClientRect().right)));
    expect(`nothing of the Form past the drawer's right at ${width}, got ${widest} past ${box.x + box.width}`, widest <= box.x + box.width + 1);

    // ── Put right; the Text holds what the Form said, and a change there is the Form's ──
    await heard.click();
    await row(2).locator('input').nth(1).fill('day');
    await panel.getByRole('tab', { name: 'Text' }).click();
    const text = panel.locator('textarea.contract-text');
    const written = await text.inputValue();
    expect(`the Text to say the topic, the till first with its options, got ${written}`, written.includes('topic = "sale.made"') && written.indexOf('to = "till"') < written.indexOf('to = "amount"') && written.includes('of = ["north", "south"]') && !written.includes('seconds'));
    await text.fill(written.replace(`name = "Sales ${width}"`, `name = "Sales by till ${width}"`));
    await panel.screenshot({ path: `${out}/contractform-${width}-3-text.png` });
    await panel.getByRole('tab', { name: 'Text' }).focus();
    await page.keyboard.press('ArrowLeft');
    expect('the Form shown again by the keyboard', (await form.getAttribute('aria-selected')) === 'true');
    expect('the name changed in the Text shown in the Form', (await part('name').locator('input').inputValue()) === `Sales by till ${width}`);
    await panel.getByRole('button', { name: 'Save', exact: true }).click();
    await panel.waitFor({ state: 'detached' });

    // ── An event said next is a row of the table ──
    await cli('emit', 'sale.made', '--data', JSON.stringify({ amount: 5, till: 'south', day: '2026-12-10' }), '--from', 'till.sh');
    await page.goto(`${url}/shop/sales-${width}`);
    await page.locator('.view:not([hidden])').getByText('south', { exact: true }).first().waitFor();
    await page.screenshot({ path: `${out}/contractform-${width}-4-filled.png` });

    // ── A pipeline that exists is changed in the same Form, what it does not show kept as written ──
    if (width > 600) {
      await page.goto(`${url}/#/pipelines/shop`);
      await page.locator('.view:not([hidden]) .pipelines-page tr[data-row="fill:Build times"] .cell-opens').click();
      await page.locator('.drawer .pipeline-about[data-fill="Build times"]').getByRole('button', { name: 'Edit' }).click();
      await panel.waitFor();
      await part('name').locator('input').waitFor();
      expect('its Form chosen first', (await form.getAttribute('aria-selected')) === 'true');
      expect(`its name and fields in the Form, got ${await part('name').locator('input').inputValue()}`, (await part('name').locator('input').inputValue()) === 'Build times' && (await row(0).locator('input').nth(1).inputValue()) === 'title');
      const more = panel.locator('.contract-more');
      expect(`what the Form does not show counted, got ${await more.innerText()}`, /^4 more settings in Text/.test(await more.innerText()));
      await row(0).locator('input').nth(2).fill('What the build was');
      await panel.screenshot({ path: `${out}/contractform-${width}-5-edit.png` });
      await more.getByRole('button', { name: 'Text' }).click();
      const kept = await panel.locator('textarea.contract-text').inputValue();
      expect('the Text with the description and every comment and change as written', kept.includes('description = "What the build was"') && kept.includes('change = "duration"') && kept.includes('# Whether a measured build'));
      await panel.getByRole('button', { name: 'Save', exact: true }).click();
      await panel.waitFor({ state: 'detached' });
      const shown = (await cli('pipeline', 'show', 'shop', 'Build times')).stdout;
      expect(`the pipeline set with the description, got ${shown}`, shown.includes('What the build was'));
    }
    if (problems.length) throw new Error(`the page reported errors: ${problems.join(' | ')}`);
    await context.close();
  }
  console.log('contractform: a pipeline made through its Form alone, refusals at their parts, the Text and the Form carrying each other, its table filled (1280 and 390)');
} catch (err) {
  failed = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill();
  await rm(data, { recursive: true, force: true });
  await rm(home, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
