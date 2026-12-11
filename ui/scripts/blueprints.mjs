// A project's Blueprints page: what runs in it, a row a blueprint.
//
//   DAEMON=../target/debug/factory node scripts/blueprints.mjs [out-dir]
//
// A project is made and given the bot that ships (`std/bot`, JavaScript)
// and one loaded into the factory (`greeter`), each with a setting said, so
// that each has an instance and a run there. The page is opened from the
// project's Blueprints line in the side panel. Each row says its name,
// version, what it is written in, its settings as the project has them and
// its latest run; pressing a name opens it in the drawer with its settings,
// what it says of itself, its instances and its runs, and a run opens its
// own page; an instance's Settings… there changes what it is set to, which
// the row then says, and Compare… begins a comparison of it with another
// way, kept by the factory. A blueprint applied from a terminal while the page is open is
// listed by what the page is told, with nothing pressed. A project that runs
// nothing says so, and what to do. By the boxes at a desk's width and a
// phone's: nothing over anything else, nothing scrolling sideways. The
// environment variables are those of walkthrough.mjs, and `LOOK`
// (`looked.ts`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfold } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'blueprints-data');
const home = join(out, 'blueprints-home');

const GREETER = `
var meta = {
  name: "greeter",
  takes: [
    { name: "greeting", kind: "text", default: "hello", sentence: "What it says." },
    { name: "times", kind: "number", default: 1, sentence: "How often it says it." },
  ],
  ends: ["said"],
};
function next(view) { return { end: "said" }; }
`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config') };
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let page = null;
/** A project's Blueprints page, which has no line of the side panel: from a page of the project in front, by the palette's command. */
async function blueprintsPage(page) {
  await page.keyboard.press('Control+Shift+P');
  await page.locator('.commands-dialog').waitFor();
  await page.keyboard.type('blueprints of this project');
  await page.waitForFunction(() => document.querySelector('.command-line[aria-selected="true"]')?.getAttribute('data-command') === 'blueprints.open');
  await page.keyboard.press('Enter');
}

try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--bare');
  await cli('project', 'create', 'Depot', '--bare');
  await cli('channel', 'create', 'updates');
  await cli('apply', 'std/bot', '--project', 'shop', '--key', 'bot-echo', '--param', 'channel=updates', '--param', 'name=echo');
  await cli('post', 'updates', '@echo are we there yet?');
  const greeter = join(home, 'greeter.js');
  await writeFile(greeter, GREETER);
  await cli('blueprint', 'load', greeter);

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();

  // ── Opened by the palette's command, from a page of the project (it has no line of the side panel) ─────────────
  await page.getByRole('button', { name: 'Resources', exact: true }).click();
  const shop = page.locator('.nav [data-project="shop"]');
  await unfold(page, 'Shop');
  // The project's own page in front, by its name (a bare project has no board).
  await shop.locator('button.nav-item').first().click();
  await blueprintsPage(page);
  const shown = page.locator('.blueprints-page[data-project="shop"]');
  await shown.waitFor();
  expect(`the head to name the project's blueprints, got ${await shown.locator('h1').textContent()}`, (await shown.locator('h1').textContent()).trim() === 'Shop blueprints');
  const row = (name) => shown.locator(`tr.blueprint-row[data-blueprint="${name}"]`);
  const cell = (name, label) => row(name).locator(`td[data-label="${label}"]`);
  await row('std/bot').waitFor();
  expect('what a blueprint is written in is no column of the table, but said in its details', (await shown.locator('thead th', { hasText: 'Written in' }).count()) === 0);
  expect(`the bot's version said, got ${await cell('std/bot', 'Version').textContent()}`, /^\S+$/.test((await cell('std/bot', 'Version').textContent()).trim()) && (await cell('std/bot', 'Version').textContent()).trim() !== '—');
  const botSettings = (await cell('std/bot', 'Settings').textContent()).trim();
  expect(`the bot's settings as the project has them, got ${botSettings}`, botSettings.includes('channel: updates') && botSettings.includes('name: echo'));
  expect('the bot running', (await row('std/bot').locator('.blueprint-state').textContent()).trim() === 'Running');
  const latest = cell('std/bot', 'Latest run').locator('a.blueprint-run');
  await latest.waitFor();
  await page.screenshot({ path: `${out}/blueprints-1-page.png` });

  // ── Followed, not read again by hand: a blueprint applied from a terminal is listed as it begins ────
  await cli('apply', 'greeter', '--project', 'shop', '--param', 'greeting=hi');
  await row('greeter').waitFor();
  // The project's conductor is a process of it too (card 859), listed with the rest by name, and so is what keeps its
  // runs, which its conductor applies as it first runs (`std/runs-kept`, card 1041).
  await row('std/runs-kept').waitFor();
  const order = (await shown.locator('tr.blueprint-row').evaluateAll((rows) => rows.map((one) => one.dataset.blueprint))).join();
  expect(`the order by name, got ${order}`, order === ['greeter', 'std/bot', 'std/conductor', 'std/runs-kept'].join());
  await cell('greeter', 'Latest run').locator('a.blueprint-run').waitFor();
  const greeterSettings = (await cell('greeter', 'Settings').textContent()).trim();
  expect(`greeter's settings, the one said and the other as usual, got ${greeterSettings}`, greeterSettings === 'greeting: hi, 1 more as usual');

  // ── One in the drawer: its settings, what it says of itself, its instances and its runs ─────────────
  await row('greeter').locator('.blueprint-name button').click();
  const details = drawerAtRest(page).locator('.blueprint-details[data-blueprint="greeter"]');
  await details.waitFor();
  const settings = await details.locator('.blueprint-settings-table tbody tr').evaluateAll((rows) => rows.map((one) => [...one.cells].map((td) => td.textContent.trim())));
  expect(`each setting with its value and what it is for, got ${JSON.stringify(settings)}`, JSON.stringify(settings) === JSON.stringify([['greeting text', 'hi', 'What it says.'], ['times number', '1 (usual)', 'How often it says it.']]));
  expect('what it ends with, as it says', (await details.textContent()).includes('said'));
  const about = (await details.locator('p.muted').first().textContent()).trim();
  expect(`greeter written in JavaScript and loaded into this factory, said in its details, got ${about}`, about.includes('written in JavaScript') && about.includes('Loaded into this factory'));
  await details.locator('.blueprint-instances a').first().waitFor();
  const runLink = details.locator('.blueprint-runs a.blueprint-run').first();
  await runLink.waitFor();
  await page.screenshot({ path: `${out}/blueprints-2-drawer.png` });

  // ── Its settings changed from the drawer: applied again by its name, the page following ──────────────
  await details.getByRole('button', { name: /^Settings of / }).first().click();
  const form = drawerAtRest(page).locator('form.applying');
  await form.waitFor();
  expect(`the form to start at what the instance is set to, got ${await form.getByLabel(/^greeting/).inputValue()}`, (await form.getByLabel(/^greeting/).inputValue()) === 'hi');
  await form.getByLabel(/^times/).fill('3');
  await page.screenshot({ path: `${out}/blueprints-5-settings.png` });
  await form.getByRole('button', { name: 'Apply', exact: true }).click();
  await page.locator('.toast', { hasText: 'goes by its new settings from now' }).waitFor();
  await details.waitFor();
  await page.waitForFunction(() => document.querySelector('.blueprint-details[data-blueprint="greeter"] tr[data-setting="times"]')?.textContent.includes('3') ?? false);
  expect(`the row to say what it is set to now, got ${(await cell('greeter', 'Settings').textContent()).trim()}`, (await cell('greeter', 'Settings').textContent()).trim() === 'greeting: hi, times: 3');

  // ── Compared with another way, begun from the drawer: the comparison is the factory's from then ──────
  await details.getByRole('button', { name: 'Compare…', exact: true }).click();
  const comparing = drawerAtRest(page).locator('form.comparing:not(.applying)');
  await comparing.waitFor();
  await comparing.getByLabel('Called', { exact: true }).fill('greetings');
  await comparing.getByLabel('Way 2', { exact: true }).fill('warm');
  await comparing.getByLabel('What way 2 hands', { exact: true }).fill('greeting=good morning');
  // The ways it may start: the blueprint as it is, and its versions by name.
  const starts = await comparing.getByLabel('What way 2 starts', { exact: true }).locator('option').evaluateAll((all) => all.map((one) => one.textContent.trim()));
  expect(`the ways a way may start to be it as it is and its versions, got ${JSON.stringify(starts)}`, starts[0] === 'greeter, as it is' && starts.slice(1).every((one) => one.startsWith('greeter@')));
  await page.screenshot({ path: `${out}/blueprints-6-compare.png` });
  await comparing.getByRole('button', { name: 'Start comparing', exact: true }).click();
  await page.locator('.toast', { hasText: 'Comparing ways of greeter as greetings' }).waitFor();
  const compared = JSON.parse((await cli('compare', 'list', '--json')).stdout);
  const one = compared.comparisons.find((each) => each.name === 'greetings');
  expect(`the comparison kept with its two ways, got ${JSON.stringify(one)}`, one && one.of === 'greeter' && one.ways.map((way) => way.name).join() === 'a,warm');
  await row('greeter').locator('.blueprint-name button').click();
  await details.waitFor();

  // ── By the boxes, at a desk's width and a phone's ──────────────────────────────────────────────────
  // The side panel put away, as a phone shows a page: there it lies over the page while it is open.
  await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).first().click();
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 860 });
    await drawerAtRest(page).getByRole('button', { name: 'Close', exact: true }).click();
    await page.locator('.drawer').waitFor({ state: 'detached' });
    // And what is drawn of it as it leaves, gone too.
    await page.locator('.drawer-leaving').waitFor({ state: 'detached' });
    await shown.locator('tr.blueprint-row').first().waitFor();
    const crowded = await pageCrowded(page, '.blueprints-page');
    expect(`at ${width} wide, nothing of the page over anything else, got ${crowded.join('; ')}`, crowded.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`at ${width} wide, nothing scrolling sideways, got ${sideways}px`, sideways <= 0);
    // Each cell of a row inside the page, and at a phone's width one under the other, each said by its column.
    const boxes = await row('std/bot').locator('td').evaluateAll((cells) => cells.map((one) => one.getBoundingClientRect()).map((box) => ({ left: box.left, right: box.right, top: box.top, bottom: box.bottom })));
    expect(`at ${width} wide, the bot's cells within the window, got ${JSON.stringify(boxes)}`, boxes.every((box) => box.left >= -0.5 && box.right <= width + 0.5));
    if (width === 390) {
      const stacked = boxes.every((box, at) => at === 0 || box.top >= boxes[at - 1].bottom - 0.5);
      expect(`at a phone's width the bot's fields one under the other, got ${JSON.stringify(boxes)}`, stacked);
      await page.screenshot({ path: `${out}/blueprints-3-phone.png` });
    }
    await row('greeter').locator('.blueprint-name button').click();
    await details.waitFor();
  }
  await page.setViewportSize({ width: 1280, height: 860 });

  // ── A run opens as a page of its own ───────────────────────────────────────────────────────────────
  const href = await runLink.getAttribute('href');
  await runLink.click();
  await page.locator('.pipeline-run').waitFor();
  expect(`the run's own page, at its address, got ${page.url()} for ${href}`, page.url().endsWith(href));

  // ── A project that runs nothing says so, and what to do next ─────────────────────────────────────────
  await page.evaluate(() => (location.hash = '/blueprints/depot'));
  const none = page.locator('.blueprints-page[data-project="depot"]');
  await none.locator('.empty strong', { hasText: 'Nothing runs in Depot yet' }).waitFor();
  await none.getByRole('button', { name: 'Open Depot' }).click();
  await page.locator('.view-head h1', { hasText: 'Depot' }).first().waitFor();
  await page.screenshot({ path: `${out}/blueprints-4-nothing.png` });

  console.log('blueprints: a project\'s blueprints listed with their versions, what each is written in, their settings and runs, followed as one begins, and one in the drawer');
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/blueprints-0-failed.png` }).catch(() => {});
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
