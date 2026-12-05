// Smart connect (card 808, `views/connect.tsx` over `ui/src/connect.ts`):
// a file from this computer made a table once, from the contract a stand-in
// agent proposes and the person who asked approves.
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/connect.mjs [out-dir]
//
// Ada owns the factory and a project (Shop) whose agent, scout, is the
// stand-in (`cli-standin`): it answers a contract that calls the table
// Clients, makes its plan a choice and knows a customer by their email.
// Held here, on one page that is never read again:
//
//   - while it waits, the Pipelines page has a row of it saying Waits for
//     you and the file, which opens the drawer where it is approved; once
//     made, that row is the pipeline, saying its file into its table, Once;
//   - the Pipelines page's Smart connect… opens the drawer; a CSV chosen from
//     this computer is put in the project (`imports/`) and chosen;
//   - Connect follows it as it goes, to "Waits for you to approve it": the
//     file in a line, its columns with their kinds, who proposed it and what
//     the agent changed of the guess, the contract as text;
//   - a change that does not check is refused in its sentence, nothing made;
//   - Approve: it comes to "Made clients: 3 rows added, 2 values left out",
//     each left out with its row and why, and Open clients opens the table
//     with its three rows;
//   - the table's Automations name what made it, Clients, and nothing else
//     (card 904), and pressed open its page, on its runs;
//   - the table's columns in the contract's order, its title column (bold)
//     the file's first, Name, and not the first text by name;
//   - on a phone, the line in the inbox opens what came of it;
//   - and nothing over anything else nor scrolling sideways at three widths
//     and a phone's. No agent's real program is run.
import { execFile, spawn } from 'node:child_process';
import { access, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { detailLine, openPart, partOf } from './gear.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'connect-data');
const home = join(out, 'connect-home');

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

const csv = join(home, 'customers.csv');
await writeFile(
  csv,
  'name,email,joined,plan,age\nAda,ada@example.com,30/11/2026,pro,36\nGrace,grace@example.com,01/12/2026,free,n/a\nEdsger,edsger@example.com,02/12/2026,pro,72\nAda again,ada@example.com,03/12/2026,free,37\n',
);
const answer = join(home, 'answer.txt');
await writeFile(
  answer,
  [
    'The plan is one of a few, and a customer is known by their email.',
    '```toml',
    'name = "Clients"',
    'fills = "clients"',
    '[source]',
    'kind = "file"',
    '[sync]',
    'when = "once"',
    'key = "email"',
    ...[
      ['name', 'text'],
      ['email', 'text'],
      ['joined', 'date', 'change = "date:%d/%m/%Y"'],
      ['plan', 'choice', 'of = ["free", "pro"]'],
      ['age', 'number'],
    ].flatMap(([field, kind, more]) => ['[[fields]]', `from = "${field}"`, `to = "${field}"`, `kind = "${kind}"`, ...(more ? [more] : [])]),
    '```',
    '',
  ].join('\n'),
);

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `proposer=${standin} swallow says ${answer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('agent', 'add', 'scout', '--adapter', 'proposer', '--project', 'shop', '--template', 'helper', '--yes');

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
  const context = await browser.newContext({ viewport: { width: 1360, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.setDefaultTimeout(30_000);
  page.on('pageerror', (err) => problems.push(err.message));
  last = page;
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.panes').waitFor();
  let loads = 0;
  page.on('load', () => (loads += 1));

  // ── A file from this computer, put in the project and chosen ──
  await page.evaluate(() => (location.hash = '/pipelines/shop'));
  const list = page.locator('.pipelines-page');
  await list.locator('h1', { hasText: 'Shop pipelines' }).waitFor();
  // Smart connect… is a line of the page's settings, in the panel its gear opens beside it (card 883).
  await detailLine(page, 'Smart connect…');
  const drawn = page.locator('.drawer');
  const form = drawn.locator('.connect-form');
  await form.waitFor();
  await form.locator('input[type="file"]').setInputFiles(csv);
  const chosen = form.getByLabel('File');
  // Named, and said with what the form's file list held when it was given up on.
  const fileList = () => page.evaluate(() => {
    const select = document.querySelector('.connect-form select');
    return { value: select?.value ?? null, options: [...(select?.options ?? [])].map((one) => one.value), busy: document.querySelector('.connect-form input[type="file"]')?.disabled ?? null };
  });
  await page
    .waitForFunction(() => document.querySelector('.connect-form select')?.value === 'imports/customers.csv', null, { timeout: 30_000 })
    .catch(async () => {
      throw new Error(`expected the file it was given chosen in the form's list, got ${JSON.stringify(await fileList())}`);
    });
  expect('the file it was given chosen', (await chosen.inputValue()) === 'imports/customers.csv');
  await page.screenshot({ path: `${out}/connect-1-chosen.png` });
  await form.getByRole('button', { name: 'Connect', exact: true }).click();

  // ── Followed to where it waits, with what it proposes ──
  const view = drawn.locator('.connect-view');
  await view.locator('.connect-stage', { hasText: 'Waits for you to approve it' }).waitFor();
  const read = await view.locator('.connect-read').innerText();
  expect(`the file in a line, got "${read}"`, read.includes('CSV, UTF-8 · 4 rows · 5 columns'));
  const columns = await view.locator('.connect-columns').innerText();
  expect(`each column with its kind guessed, got "${columns}"`, columns.includes('joined') && columns.includes('date (read as date:%d/%m/%Y)'));
  expect('who proposed it', (await view.locator('.connect-by').innerText()) === 'Proposed by scout.');
  const changed = await view.locator('.connect-changed').innerText();
  expect(`what the agent changed, got "${changed}"`, changed.includes('Called it Clients (the guess was Customers).') && changed.includes('Knows a row by email.'));
  const text = view.getByLabel('Contract', { exact: true });
  const contract = await text.inputValue();
  expect(`the contract as text, its source the file's, got "${contract}"`, contract.includes('path = "imports/customers.csv"') && contract.includes('name = "Clients"'));
  await page.screenshot({ path: `${out}/connect-2-review.png` });

  // ── It waits on the Pipelines page too, a row of its table, which opens where it is approved ──
  /** What the Pipelines table says in `column` of the row `id`, as its head stands over it. */
  const cellOf = (id, column) =>
    list.evaluate(
      (at, [id, column]) => {
        const heads = [...at.querySelectorAll('table.grid thead tr:last-child th')];
        const nth = heads.findIndex((th) => th.dataset.column === column);
        const tr = at.querySelector(`tr[data-row="${CSS.escape(id)}"]`);
        return nth < 0 || !tr ? null : (tr.children[nth]?.textContent ?? '').trim();
      },
      [id, column],
    );
  const waiting = list.locator('tr[data-row^="connect:"]');
  await waiting.waitFor();
  const waitingId = await waiting.getAttribute('data-row');
  expect(`its row to say it waits for you, got "${await cellOf(waitingId, 'state')}"`, (await cellOf(waitingId, 'state')) === 'Waits for you');
  expect(`its row to say the file, got "${await cellOf(waitingId, 'source')}"`, (await cellOf(waitingId, 'source')) === 'imports/customers.csv');
  await drawn.getByRole('button', { name: 'Close', exact: true }).first().click();
  await drawn.waitFor({ state: 'hidden' });
  await waiting.locator('.cell-opens').click();
  await view.locator('.connect-stage', { hasText: 'Waits for you to approve it' }).waitFor();

  // ── A change that does not check is refused, nothing made ──
  await text.fill(contract.replace('kind = "number"', 'kind = "amount"'));
  await view.getByRole('button', { name: 'Approve', exact: true }).click();
  const refused = view.locator('[role="alert"]');
  await refused.waitFor();
  expect(`the refusal in its sentence, got "${await refused.innerText()}"`, (await refused.innerText()).includes('which is none of'));
  expect('still waiting', (await view.getAttribute('data-stage')) === 'waiting');
  await page.screenshot({ path: `${out}/connect-3-refused.png` });
  await text.fill(contract);

  // ── Approved: the table made, its rows loaded, what was left out said ──
  await view.getByRole('button', { name: 'Approve', exact: true }).click();
  await view.locator('.connect-stage', { hasText: 'Made clients: 3 rows added, 2 values left out' }).waitFor();
  const left = await view.locator('.connect-left').innerText();
  expect(`each left out with its row and why, got "${left}"`, left.includes('Row 2, age: n/a is no number') && left.includes('Row 4, email:'));
  await page.screenshot({ path: `${out}/connect-4-made.png` });
  // The row that waited is the pipeline that filled the table now, connected once.
  await page.waitForFunction(() => {
    const page = document.querySelector('.view:not([hidden]) .pipelines-page');
    return !!page?.querySelector('tr[data-row="fill:Clients"]') && !page.querySelector('tr[data-row^="connect:"]');
  });
  // What it does, its file into its table (card 901: no kind), connected once.
  expect(`its row its file into its table, connected once, got "${await cellOf('fill:Clients', 'does')}" and "${await cellOf('fill:Clients', 'state')}"`, (await cellOf('fill:Clients', 'does')) === 'imports/customers.csv → Clients' && (await cellOf('fill:Clients', 'state')) === 'Once');
  await view.getByRole('button', { name: 'Open clients', exact: true }).click();
  await page.getByText('Edsger', { exact: true }).first().waitFor();
  // Its columns in the order the contract says them, the first what a row is known by: the file's first, not the first text by name.
  const heads = await page.locator('.table-main table.grid thead th[data-column] .grid-head .truncate').allInnerTexts();
  expect(`its columns in the contract's order, got ${JSON.stringify(heads)}`, heads.join(',') === 'Name,Email,Joined,Plan,Age');
  const titled = await page.locator('.table-main table.grid thead th.grid-title').evaluateAll((all) => all.map((one) => one.dataset.column));
  expect(`the title column the file's first, name, got ${JSON.stringify(titled)}`, titled.join() === 'name');
  const bold = await page.locator('.table-main table.grid tbody td.grid-title').evaluateAll((all) => all.map((one) => [(one.querySelector('.cell') ?? one).textContent.trim(), Number(getComputedStyle(one.querySelector('.cell') ?? one).fontWeight)]));
  expect(`each row's title cell its name, drawn bold, got ${JSON.stringify(bold)}`, bold.map(([name]) => name).sort().join() === 'Ada,Edsger,Grace' && bold.every(([, weight]) => weight >= 600));
  await drawn.waitFor({ state: 'hidden' }).catch(() => {});

  // ── The table's Automations: where it came from ──
  await sideSettled(page);
  await unfoldAll(page);
  await openPart(page, 'Automations');
  const part = partOf(page).locator('.rows-source');
  // The process that made it, by its name and nothing else (card 904), and that people write its rows.
  const came = part.locator('[data-fed="Clients"]');
  await came.waitFor();
  const panel = await part.innerText();
  expect(`the process that made it by its name, and that people write its rows, got "${panel}"`, panel.includes('People write its rows') && (await came.innerText()).trim() === 'Clients');
  expect(`nothing else of it, got "${panel}"`, !/Came from|Connected once|Fed by/.test(panel));
  await page.screenshot({ path: `${out}/connect-5-came.png` });
  await came.click();
  const made = page.locator('.view:not([hidden]) .blueprint-page[data-blueprint="std/connect"]');
  await made.locator('.process-runs tbody tr[data-row]').first().waitFor();

  // ── Its boxes, with the page of what made it open ──
  for (const [width, height] of [
    [1280, 860],
    [1000, 860],
    [820, 860],
  ]) {
    await page.setViewportSize({ width, height });
    const crowded = await pageCrowded(page, '.view:not([hidden])');
    expect(`nothing over anything else on its page at ${width} wide: ${crowded.join('; ')}`, crowded.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`nothing scrolling sideways at ${width} wide, by ${sideways}`, sideways <= 0);
  }

  // ── On a phone: the line in the inbox opens what came of it ──
  const small = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: process.env.SCHEME ?? 'dark' });
  const phone = await small.newPage();
  phone.setDefaultTimeout(30_000);
  phone.on('pageerror', (err) => problems.push(err.message));
  last = phone;
  await phone.goto(url);
  await phone.getByLabel('Email').fill('ada@example.com');
  await phone.getByLabel('Password').fill('correct horse');
  await phone.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await phone.locator('.panes').waitFor();
  const lines = JSON.parse((await cli('inbox', '--all', '--json')).stdout).lines ?? [];
  const told = lines.find((one) => String(one.says ?? '').startsWith('Clients is made'));
  expect(`a line in the inbox that says what came of it, got ${JSON.stringify(lines.map((one) => one.says))}`, !!told);
  await phone.evaluate((id) => (location.hash = `/inbox/${id}`), told.id);
  await phone.getByRole('button', { name: 'A file being made a table', exact: true }).click();
  const shown = phone.locator('.drawer .connect-view[data-stage="loaded"]');
  await shown.waitFor();
  const crowded = await pageCrowded(phone, '.drawer');
  expect(`nothing over anything else in the drawer on a phone: ${crowded.join('; ')}`, crowded.length === 0);
  const sideways = await phone.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing scrolling sideways on a phone, by ${sideways}`, sideways <= 0);
  await phone.screenshot({ path: `${out}/connect-6-phone.png` });
  last = page;

  expect(`the page never read again, got ${loads} loads`, loads === 0);
  expect(`no error on a page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
  console.log('connect: ok');
} catch (err) {
  failed = err;
  await last?.screenshot({ path: `${out}/connect-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
