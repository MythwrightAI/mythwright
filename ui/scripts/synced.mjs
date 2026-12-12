// A file kept in sync (cards 821 and 822, `views/connect.tsx`,
// `views/pipelinedrawer.tsx`, `views/syncwhen.tsx`, `ui/src/fills.ts`): a
// file of a project connected to be kept in sync, changed, synced from the
// Pipelines page's row and its drawer, what a round wrote shown as its
// diff, synced by itself as the file changes and then every hour, a
// removal past the guard approved where it waits, a row put back from the
// diff, and the pipeline paused.
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/synced.mjs [out-dir]
//
// Ada owns the factory and a project (Shop) whose agent, scout, is the
// stand-in (`cli-standin`): it answers a contract for Clients, each known by
// their email. Held here, on one page that is never read again:
//
//   - Smart connect… with Keep in sync: approved, it says the table is kept
//     in sync, and its row on the Pipelines page says its file into its
//     table (`data/customers.csv → Clients`), On;
//   - the file changed (Ada older, Barbara new) and the row's Sync now
//     pressed: the drawer's Writes step comes to ~1 changed, and
//     Diff › shows Barbara added and Ada's age 36 → 40;
//   - the drawer says plainly that the table is the file's and what a change
//     made there becomes;
//   - Change… in the drawer makes it sync when the file changes: its row
//     says so, and the file changed is a round by itself, which its Runs
//     say began as the file changed; changed again to every hour, the
//     drawer says when it next syncs;
//   - half the table gone from the file and the drawer's Sync now pressed:
//     the drawer says a round waits for you, which opens where its rows to
//     take away are listed; Take them away comes to −2 removed;
//   - the diff of that round puts Grace back with Restore, and the table has
//     her again;
//   - Pause: its row and drawer say Paused, and Sync now cannot be pressed;
//   - the table's Automations say it is kept in sync with the file;
//   - nothing over anything else nor scrolling sideways at three widths.
//     No agent's real program is run.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (cards 821 and 822) a file kept in sync: Smart connect… with Keep in sync approved (its When it syncs
// offered, When I press Sync now unless another is chosen), saying the table is kept in sync and its
// Pipelines row saying `data/customers.csv → Clients`, On; the file changed and the row's Sync now
// pressed, the drawer's Writes coming to ~1 changed and Diff › showing Barbara added and Ada's age 36 →
// 40; the drawer saying plainly whose the rows are and what a change made there becomes; the drawer's
// Change… setting it to sync When the file changes, its row saying so and the file changed coming to a
// round by itself whose Runs line says As the file changed; changed again to every hour, the drawer
// saying Every hour and when next; half the table gone from the file and the drawer's Sync now pressed,
// A round waits for you opening the rows to take away, Take them away coming to −2 removed; Restore in
// that round's diff putting Grace back; Pause saying Paused in the drawer and the row, Sync now not to
// be pressed; the table's Automations naming the process that keeps it, Clients, and nothing else (card
// 904); the drawer's boxes at three widths; the page never read again (`synced-*.png`).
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
const data = join(out, 'synced-data');
const home = join(out, 'synced-home');

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

const head = 'name,email,joined,plan,age\n';
const ada = (age) => `Ada,ada@example.com,30/11/2026,pro,${age}\n`;
const grace = 'Grace,grace@example.com,01/12/2026,free,n/a\n';
const edsger = 'Edsger,edsger@example.com,02/12/2026,pro,72\n';
const barbara = 'Barbara,barbara@example.com,03/12/2026,free,51\n';
const answer = join(home, 'answer.txt');
await writeFile(
  answer,
  [
    'A customer is known by their email.',
    '```toml',
    'name = "Clients"',
    'fills = "clients"',
    '[source]',
    'kind = "file"',
    '[sync]',
    'when = "asked"',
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
const file = (text) => writeFile(join(data, 'projects', 'shop', 'data', 'customers.csv'), text);

let failed = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('agent', 'add', 'scout', '--adapter', 'proposer', '--project', 'shop', '--template', 'helper', '--yes');
  await mkdir(join(data, 'projects', 'shop', 'data'), { recursive: true });
  await file(head + ada(36) + grace + edsger);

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

  // ── Connected to be kept in sync ──
  await page.evaluate(() => (location.hash = '/pipelines/shop'));
  const list = page.locator('.pipelines-page');
  await list.locator('h1', { hasText: 'Shop pipelines' }).waitFor();
  // Smart connect… is a line of the page's settings, in the panel its gear opens beside it (card 883).
  await detailLine(page, 'Smart connect…');
  const drawn = page.locator('.drawer');
  const form = drawn.locator('.connect-form');
  await form.waitFor();
  await page.waitForFunction(() => [...document.querySelectorAll('.connect-form select option')].some((one) => one.value === 'data/customers.csv'));
  await form.getByLabel('File').selectOption('data/customers.csv');
  await form.getByLabel(/^Keep in sync/).check();
  // Kept in sync, when it syncs is chosen too: when Sync now is pressed, unless another is chosen.
  await form.locator('.sync-when[data-when="asked"]').waitFor();
  await form.getByRole('button', { name: 'Connect', exact: true }).click();
  const view = drawn.locator('.connect-view');
  await view.locator('.connect-stage', { hasText: 'Waits for you to approve it' }).waitFor();
  const contract = await view.getByLabel('Contract', { exact: true }).inputValue();
  expect(`the contract kept in sync by email, got "${contract}"`, contract.includes('when = "asked"') && contract.includes('key = "email"'));
  await view.getByRole('button', { name: 'Approve', exact: true }).click();
  await view.locator('.connect-stage', { hasText: 'Made clients' }).waitFor();
  const report = await view.locator('.connect-report').innerText();
  expect(`it says the table is kept in sync, got "${report}"`, report.includes('Clients is kept in sync with data/customers.csv'));
  await page.screenshot({ path: `${out}/synced-1-connected.png` });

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
  const row = list.locator('tr[data-row="fill:Clients"]');
  await row.waitFor();
  await page.waitForFunction(() => !document.querySelector('.view:not([hidden]) .pipelines-page tr[data-row^="connect:"]'));
  // What it does, its file into its table (card 901: no kind), and on.
  expect(`its row its file into its table and on, got "${await cellOf('fill:Clients', 'does')}", "${await cellOf('fill:Clients', 'state')}"`, (await cellOf('fill:Clients', 'does')) === 'data/customers.csv → Clients' && (await cellOf('fill:Clients', 'state')) === 'On');
  await drawn.getByRole('button', { name: 'Close', exact: true }).first().click();
  await drawn.waitFor({ state: 'hidden' });

  // ── The file changed, and synced from its row ──
  await file(head + ada(40) + grace + edsger + barbara);
  // The first of the row's Actions, an icon called Sync now (card 882).
  await row.locator('.grid-button').getByRole('button', { name: /^Sync now, for / }).click();
  await page.locator('.toast', { hasText: 'A round of Clients began' }).first().waitFor();
  await row.locator('.cell-opens').click();
  const about = drawn.locator('.pipeline-about[data-fill="Clients"]');
  const writes = about.locator('.pipeline-step[data-step="Writes"]');
  await writes.filter({ hasText: '~1 changed' }).waitFor();
  const plain = await about.locator('.pipeline-synced').innerText();
  expect(`the drawer to say whose its rows are and what a change made here becomes, got "${plain}"`, plain.includes("its rows are the file's") && plain.includes('overwritten by the next sync'));
  await writes.getByRole('button', { name: 'Diff ›', exact: true }).click();
  const diff = drawn.locator('.round-diff');
  await diff.locator('.diff-row.changed').waitFor();
  const said = await diff.innerText();
  expect(`Barbara added and Ada's age 36 → 40, got "${said}"`, said.includes('barbara@example.com') && /age\s*36 → 40/.test(said));
  await page.screenshot({ path: `${out}/synced-2-diff.png` });

  // ── Synced as the file changes, chosen in the drawer: a change is a round by itself ──
  await row.locator('.cell-opens').click();
  const when = about.locator('.pipeline-when');
  await when.locator('.pipeline-when-words', { hasText: 'When you press Sync now' }).waitFor();
  await when.getByRole('button', { name: 'Change…', exact: true }).click();
  const choosing = drawn.locator('.sync-when-form');
  await choosing.getByLabel('When it syncs').selectOption('watch');
  await choosing.getByRole('button', { name: 'Set', exact: true }).click();
  await page.locator('.toast', { hasText: 'Clients syncs when the file changes' }).first().waitFor();
  await page.waitForFunction(() => {
    const tr = document.querySelector('.view:not([hidden]) .pipelines-page tr[data-row="fill:Clients"]');
    return !!tr && tr.textContent.includes('When the file changes');
  });
  await file(head + ada(41) + grace + edsger + barbara);
  await row.locator('.cell-opens').click();
  // Once quiet, the round it began has written Ada's age: two changed today.
  await writes.filter({ hasText: '~2 changed' }).waitFor();
  await about.getByRole('button', { name: 'Runs', exact: true }).click();
  // Its Runs, a table of what each round wrote (card 1099): the row it changed says what began the round as its Source.
  await drawn.locator('.pipeline-runs tbody tr[data-row]', { hasText: 'As the file changed' }).first().waitFor();
  await page.screenshot({ path: `${out}/synced-2-watched.png` });

  // ── Every hour: the drawer says when it next syncs ──
  await row.locator('.cell-opens').click();
  await about.locator('.pipeline-when').getByRole('button', { name: 'Change…', exact: true }).click();
  await choosing.getByLabel('When it syncs').selectOption('every');
  await choosing.getByLabel('Every', { exact: true }).fill('1h');
  await choosing.getByRole('button', { name: 'Set', exact: true }).click();
  await page.locator('.toast', { hasText: 'Clients syncs every hour' }).first().waitFor();
  await row.locator('.cell-opens').click();
  await about.locator('.pipeline-when .pipeline-when-words', { hasText: 'Every hour' }).waitFor();
  await about.locator('.pipeline-next', { hasText: 'next' }).waitFor();

  // ── Half the table gone from the file: the round waits, and the rows go once approved ──
  await file(head + ada(41) + edsger);
  await row.locator('.cell-opens').click();
  await about.getByRole('button', { name: 'Sync now', exact: true }).click();
  await about.getByRole('button', { name: 'A round waits for you ›', exact: true }).click();
  const waits = drawn.locator('.connect-view[data-stage="waiting"]');
  await waits.locator('.connect-stage', { hasText: 'Waits for you: rows to take away' }).waitFor();
  const removing = await waits.locator('.connect-removing').innerText();
  expect(`the rows to take away listed, got "${removing}"`, removing.includes('grace@example.com') && removing.includes('barbara@example.com'));
  await page.screenshot({ path: `${out}/synced-3-guarded.png` });
  await waits.getByRole('button', { name: 'Take them away', exact: true }).click();
  await drawn.locator('.connect-view .connect-stage', { hasText: 'Synced clients: +0 added, ~0 changed, −2 removed' }).waitFor();

  // ── Put back from the round's diff ──
  await row.locator('.cell-opens').click();
  await writes.filter({ hasText: '−2 removed' }).waitFor();
  await writes.getByRole('button', { name: 'Diff ›', exact: true }).click();
  const gone = diff.locator('.diff-row.removed');
  await gone.first().waitFor();
  expect(`two rows removed, got ${await gone.count()}`, (await gone.count()) === 2);
  await gone.first().getByRole('button', { name: 'Restore', exact: true }).click();
  await gone.first().getByRole('button', { name: 'Restore', exact: true }).waitFor({ state: 'detached' });
  await page.screenshot({ path: `${out}/synced-4-restored.png` });

  // ── Paused: its row and drawer say so, and it cannot be synced ──
  await row.locator('.cell-opens').click();
  await about.getByRole('button', { name: 'Pause', exact: true }).click();
  await about.locator('.pipeline-state[data-state="paused"]').waitFor();
  expect('Sync now not to be pressed while paused', await about.getByRole('button', { name: 'Sync now', exact: true }).isDisabled());
  await page.waitForFunction(() => {
    const tr = document.querySelector('.view:not([hidden]) .pipelines-page tr[data-row="fill:Clients"]');
    return !!tr && tr.textContent.includes('Paused');
  });

  // ── Its boxes, with the drawer open at the pipeline ──
  for (const [width, height] of [
    [1280, 860],
    [1000, 860],
    [820, 860],
  ]) {
    await page.setViewportSize({ width, height });
    const crowded = await pageCrowded(page, '.drawer');
    expect(`nothing over anything else in the drawer at ${width} wide: ${crowded.join('; ')}`, crowded.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`nothing scrolling sideways at ${width} wide, by ${sideways}`, sideways <= 0);
  }
  await page.setViewportSize({ width: 1360, height: 900 });

  // ── The table: Grace back, and its Automations say it is kept in sync ──
  await about.getByRole('button', { name: /^Clients ›$/ }).click();
  await page.getByText('Grace', { exact: true }).first().waitFor();
  expect('Barbara still gone', (await page.locator('.table-main').getByText('Barbara', { exact: true }).count()) === 0);
  await drawn.waitFor({ state: 'hidden' }).catch(() => {});
  await sideSettled(page);
  await unfoldAll(page);
  await openPart(page, 'Automations');
  const source = partOf(page).locator('.rows-source');
  await source.locator('[data-fed="Clients"]').waitFor();
  const automations = await source.innerText();
  // The process that keeps it, by its name and nothing else (card 904): how it syncs is on its page.
  expect(`its Automations name the process that keeps it, got "${automations}"`, automations.trim().split('\n')[0]?.trim() === 'Clients' && !automations.includes('Kept in sync') && !automations.includes('People write its rows'));
  await page.screenshot({ path: `${out}/synced-5-table.png` });

  expect(`the page never read again, got ${loads} loads`, loads === 0);
  expect(`no error on a page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
  console.log('synced: ok');
} catch (err) {
  failed = err;
  await last?.screenshot({ path: `${out}/synced-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
