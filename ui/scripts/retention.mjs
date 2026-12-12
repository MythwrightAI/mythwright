// A table kept to its last days (card 887; the owner, 2026-12-03: "the delete after 30 days is essentially another
// pipeline process"), made through its Form alone and seen as any pipeline is, by what the page shows.
//
//   DAEMON=../target/debug/factory node scripts/retention.mjs [out-dir]
//
// Ada's shop fills Builds from what a build script says, each its name and the day it ran: one in 2020, one today.
// At 1280 wide, the Pipelines page's New offers Keep a table to its last days…, whose drawer opens on its Form: the
// table chosen, the days, Builds' date field to age a row by, every minute, to the Trash. Saved with no days, the
// refusal is shown at the days. Put right and saved, it is a row of the page set off by its timer; once its first
// round has come (its timer of a minute, followed as the page is told, never looked at again), its drawer says it
// removed one row, the build of 2020 is gone from Builds and in the Trash, and Builds' Automations names what keeps
// it. At 390 wide, Builds' Automations offers Keep its last days…, whose Form opens with Builds chosen, inside the
// drawer. The environment variables are those of walkthrough.mjs; pictures at each step (`retention-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { detailLine, openPart, partOf } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `retention-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const BUILDS = `name = "Builds"
fills = "builds"

[source]
kind = "event"
topic = "build.ran"

[sync]
when = "each"

[[fields]]
from = "name"
to = "name"
kind = "text"

[[fields]]
from = "date"
to = "date"
kind = "date"
`;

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
const today = new Date().toISOString().slice(0, 10);

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const contract = join(home, 'builds.toml');
  await writeFile(contract, BUILDS);
  await cli('pipeline', 'set', 'shop', contract);
  await cli('emit', 'build.ran', '--data', JSON.stringify({ name: 'ancient', date: '2020-01-01' }), '--from', 'build.sh');
  await cli('emit', 'build.ran', '--data', JSON.stringify({ name: 'fresh', date: today }), '--from', 'build.sh');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const signedIn = async (width, at) => {
    const context = await browser.newContext({ viewport: { width, height: width > 600 ? 900 : 844 }, colorScheme: 'dark' });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    const problems = [];
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/${at}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return { context, page, problems };
  };

  // ── 1280: made from the Pipelines page's New, through its Form alone ──
  {
    const { context, page, problems } = await signedIn(1280, '#/pipelines/shop');
    await page.locator('.view:not([hidden]) .pipelines-page tr[data-row="fill:Builds"]').waitFor();
    await detailLine(page, 'Keep a table to its last days');
    const panel = page.locator('.drawer .contract-form');
    await panel.locator('.retain-form').waitFor();
    expect('its Form chosen first', (await panel.getByRole('tab', { name: 'Form' }).getAttribute('aria-selected')) === 'true');
    const part = (at) => panel.locator(`.contract-part[data-part="${at}"]`);
    await part('name').locator('input').fill('Builds, last 30 days');
    await part('retain.table').locator('select').selectOption('builds');
    // Builds' date field offered once its table is chosen, beside when each row was made.
    await part('retain.field').locator('option', { hasText: /^date$/ }).waitFor({ state: 'attached' });
    await part('retain.field').locator('select').selectOption('date');
    await part('retain.when').locator('select').selectOption('every');
    await part('retain.when').locator('input').fill('1m');
    await part('retain.days').locator('input').fill('');
    await panel.screenshot({ path: `${out}/retention-1280-1-form.png` });

    // ── Refused at its days ──
    await panel.getByRole('button', { name: 'Save', exact: true }).click();
    const miss = part('retain.days').locator('.contract-miss');
    await miss.waitFor();
    expect(`the refusal at the days, got ${await miss.innerText()}`, /days/.test(await miss.innerText()));
    await panel.screenshot({ path: `${out}/retention-1280-2-refused.png` });
    await part('retain.days').locator('input').fill('30');
    await panel.getByRole('tab', { name: 'Text' }).click();
    const text = await panel.locator('textarea.contract-text').inputValue();
    expect(`the Text to say what the Form did, got ${text}`, text.includes('[retain]') && text.includes('table = "builds"') && text.includes('field = "date"') && text.includes('when = "every 1m"') && text.includes('days = 30'));
    await panel.getByRole('button', { name: 'Save', exact: true }).click();
    await panel.waitFor({ state: 'detached' });

    // ── A row of the page, set off by its timer ──
    const row = page.locator('.view:not([hidden]) .pipelines-page tr[data-row="fill:Builds, last 30 days"]');
    await row.waitFor();
    expect(`its row to say what sets it off and what it keeps, got ${await row.innerText()}`, /Every minute → Builds/.test(await row.innerText()));
    await page.screenshot({ path: `${out}/retention-1280-3-listed.png` });

    // ── Its first round, as the page is told of it: one row removed ──
    await row.locator('.cell-opens').click();
    const about = page.locator('.drawer .pipeline-about[data-fill="Builds, last 30 days"]');
    await about.waitFor();
    await about.locator('.pipeline-step[data-step="Writes"]', { hasText: '−1 removed' }).waitFor({ timeout: 120_000 });
    await about.screenshot({ path: `${out}/retention-1280-4-round.png` });
    const trash = (await cli('trash')).stdout;
    expect(`the build of 2020 in the Trash, got ${trash}`, trash.includes('1 row of Builds past its keep'));

    // ── Builds without it, and its Automations naming what keeps it ──
    await page.goto(`${url}/shop/builds`);
    await page.locator('.view:not([hidden])').getByText('fresh', { exact: true }).first().waitFor();
    expect('the build of 2020 gone', (await page.locator('.view:not([hidden])').getByText('ancient', { exact: true }).count()) === 0);
    await openPart(page, 'Automations');
    const kept = partOf(page).locator('.rows-source [data-kept="Builds, last 30 days"]');
    await kept.waitFor();
    expect(`what keeps it, got ${await kept.innerText()}`, (await kept.innerText()).includes('Keeps its last 30 days by date, the rest to the Trash'));
    await page.screenshot({ path: `${out}/retention-1280-5-automations.png` });
    if (problems.length) throw new Error(`the page reported errors: ${problems.join(' | ')}`);
    await context.close();
  }

  // ── 390: offered from Builds' Automations, its table chosen, inside the drawer ──
  {
    const { context, page, problems } = await signedIn(390, 'shop/builds');
    await page.locator('.view:not([hidden])').getByText('fresh', { exact: true }).first().waitFor();
    await openPart(page, 'Automations');
    await partOf(page).locator('.rows-source-keep').click();
    const panel = page.locator('.drawer .contract-form');
    await panel.locator('.retain-form').waitFor();
    const chosen = await panel.locator('.contract-part[data-part="retain.table"] select').inputValue();
    expect(`Builds chosen, got ${chosen}`, chosen === 'builds');
    const box = await panel.boundingBox();
    const widest = await panel.evaluate((one) => Math.max(...[...one.querySelectorAll('input, select, button')].map((each) => each.getBoundingClientRect().right)));
    expect(`nothing of the Form past the drawer's right, got ${widest} past ${box.x + box.width}`, widest <= box.x + box.width + 1);
    await panel.screenshot({ path: `${out}/retention-390-1-offered.png` });
    if (problems.length) throw new Error(`the page reported errors: ${problems.join(' | ')}`);
    await context.close();
  }
  console.log('retention: a table kept to its last days made through its Form, refused at its days, its round removing the old row to the Trash, named in its Automations (1280), offered from its table (390)');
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
