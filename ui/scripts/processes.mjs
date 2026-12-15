// Activity's Processes as one table, its tree rooted at the factory's
// conductor, and a process's labels shown, filtered by, added and removed
// (`views/processes.tsx` over `ui/src/processrows.ts` and
// `ui/src/conductors.ts`; the labels in its details, `views/processlabels.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/processes.mjs [out-dir]
//
// Shop has a board, a pipeline that fills a table (the insights example's
// Build times, set from a terminal) and a watcher of its own; a second
// watcher is applied for no project. Held here, by what the page shows and
// by element boxes:
//
//   - Activity's tabs are Processes, Recent runs, Log, History and Agent requests, and
//     Processes is headed so with what it is of;
//   - the first row is the factory's conductor, at the root; Shop's
//     conductor and the watcher of no project are under it, set in by one
//     step (their names begin to the right of the root's, at the same
//     place as each other); Shop's watcher and its pipeline are under
//     Shop's conductor, set in by one step more; every row set in stands
//     below a row one step out, which is what it is under;
//   - its first view is Processes, its columns begin Name, Does and
//     Blueprint; each row is called for what it does: Shop's pipeline by
//     the pipeline's name (Build times), saying what it does as the
//     project's Pipelines page says it (build.ran → …), its blueprint
//     std/fill (card 901);
//   - what keeps Shop's pipelines going (`std/fills`, a keeper) is out of
//     the way in Processes, the pipeline under Shop's conductor; in All
//     processes it is there, called by its role, the pipeline under it;
//   - the conductors' Labels say conductor and the pipeline's pipeline,
//     and the view Pipelines holds the table to what is labelled pipeline;
//   - Shop's watcher's Details… opens its details in the drawer, where a
//     label is added by its word (Nightly watch, taken as nightly-watch) and
//     shown at once, its row says it with no reload, `mw processes` says it,
//     and the Log says it was labelled; labelled pipeline too, it is in the
//     Pipelines view, and the label removed there, it leaves that view with
//     no reload;
//   - at a phone's width the page never scrolls sideways and nothing of
//     Activity lies over anything else;
//   - and nothing on the page throws.
//
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (cards 858, 859 C7, 901) Activity's Processes as one table, its tabs
// Processes, Recent runs, Log and History; its first view Processes, its columns
// beginning Name, Does and Blueprint, each row called for what it does (Shop's
// pipeline by its name, Build times, saying `build.ran → …` as its page says it;
// a watcher whose blueprint names nothing by its blueprint and key); the keeper
// of Shop's pipelines out of the way there, its pipeline under Shop's conductor,
// and in All processes called by its role with the pipeline under it; the tree
// rooted at the factory's conductor, held by element boxes (Shop's conductor and
// what is of no project one step in, Shop's watcher and pipeline under Shop's
// conductor, every row set in below a row one step out); the conductors labelled
// conductor, the Pipelines view holding the table to what is labelled pipeline;
// a label added in a process's details (its word made a label), shown in its row
// with no reload, said by `mw processes` and in the Log, and removed, leaving
// the Pipelines view; at a desk and a phone.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'processes-data');
const home = join(out, 'processes-home');

// A watcher that stands, hearing what is said in a channel.
const WATCHER = blueprint({
  name: 'watcher',
  description: 'Says that something was said.',
  on: { said: { hears: { on: 'channel.message' }, steps: [{ key: 'go', do: 'emit', with: { topic: 'shop.heard' } }] } },
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('channel', 'create', 'general');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('blueprint', 'load', 'examples/insights/shaping.js');
  await cli('pipeline', 'set', 'shop', 'examples/insights/build-times.toml');
  await loaded(cli, home, WATCHER);
  await cli('apply', 'watcher', '--project', 'shop');
  await cli('apply', 'watcher', '--key', 'everywhere');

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
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const button = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
  await unfoldAll(page);
  await page.locator('.nav').getByText('Activity', { exact: true }).click();
  await page.getByRole('heading', { name: 'Activity', level: 1 }).waitFor();
  // What was applied for no project is shown where every workspace is.
  const choice = page.getByLabel(/^What is shown of /);
  if ((await choice.count()) > 0) await choice.selectOption({ label: 'All workspaces' });

  // ── Its tabs, and Processes headed with what it is of ──────────────────────
  const tabs = await page.locator('.activity-tabs').getByRole('tab').allInnerTexts();
  expect(`Activity's tabs, got ${tabs.join(' | ')}`, tabs.join(' | ') === 'Processes | Recent runs | Log | History | Agent requests');
  const panel = page.locator('.processes-panel');
  await panel.getByRole('heading', { name: /^Processes/ }).waitFor();
  expect('the panel to say what it is of', ((await panel.locator('.processes-said').innerText()).trim()).startsWith('every process of'));

  // ── The tree, rooted at the factory's conductor, by element boxes ──────────
  const table = panel.locator('table.grid');
  /** Each row as it is drawn: its id, name, project, labels, how deep, and where its name begins and its row stands. Put on the page once, so that a wait reads the same. */
  await page.evaluate(() => {
    window.processRows = () => {
      const grid = document.querySelector('.processes-panel table.grid');
      if (!grid) return [];
      const heads = [...grid.querySelectorAll('thead tr:last-child th')].map((one) => one.getAttribute('data-column'));
      const at = (name) => heads.indexOf(name);
      return [...grid.querySelectorAll('tbody tr[data-row]')].map((row) => {
        const cells = row.querySelectorAll(':scope > td');
        const title = row.querySelector('td.grid-title');
        const words = title.querySelector('.cell-words');
        const cell = (name) => (at(name) < 0 ? '' : (cells[at(name)]?.textContent ?? '').trim());
        return {
          id: row.getAttribute('data-row'),
          name: words.textContent.trim(),
          does: cell('does'),
          blueprint: cell('blueprint'),
          project: cell('project'),
          labels: [...(at('labels') < 0 ? [] : cells[at('labels')].querySelectorAll('.tag'))].map((one) => one.textContent.trim()),
          depth: Number(title.getAttribute('data-depth') ?? 0),
          left: words.getBoundingClientRect().left,
          top: row.getBoundingClientRect().top,
        };
      });
    };
  });
  const drawn = () => page.evaluate(() => window.processRows());
  // The conductors take up what they look after as they start, and the page follows what they say: until Shop's watcher is under Shop's conductor.
  await page
    .waitForFunction(() => {
      const rows = window.processRows();
      return rows[0]?.labels.includes('conductor') && rows.some((one) => one.name === 'watcher' && one.project === 'Shop' && one.depth === 2) && rows.some((one) => one.name === 'Build times' && one.does !== '');
    }, null, { timeout: 20_000 })
    .catch(async () => {
      throw new Error(`expected Shop's watcher two steps under the factory's conductor, got ${JSON.stringify(await drawn())}`);
    });
  const rows = await drawn();
  const find = (what, test) => {
    const found = rows.find(test);
    if (!found) throw new Error(`expected ${what} among ${rows.map((one) => `${one.name}/${one.project}/${one.depth}`).join(', ')}`);
    return found;
  };
  const root = rows[0];
  const shopConductor = find("Shop's conductor", (one) => one.labels.includes('conductor') && one.project === 'Shop');
  // One whose blueprint says nothing of what it is called is called by its blueprint and its key.
  const loose = find('the watcher of no project', (one) => one.blueprint === 'watcher' && one.project === '');
  expect(`the watcher of no project called by its blueprint and key, got ${loose.name}`, loose.name === 'watcher (everywhere)');
  const watcher = find("Shop's watcher", (one) => one.name === 'watcher' && one.project === 'Shop');
  const fill = find("Shop's pipeline", (one) => one.labels.includes('pipeline') && one.project === 'Shop');
  expect(`the factory's conductor at the root, of no project, got ${JSON.stringify(root)}`, root.labels.includes('conductor') && root.blueprint === 'std/conductor' && root.project === '' && root.depth === 0);
  expect(`Shop's conductor and the watcher of no project one step under it, got ${shopConductor.depth} and ${loose.depth}`, shopConductor.depth === 1 && loose.depth === 1);
  expect(`Shop's watcher and pipeline under Shop's conductor, got ${watcher.depth} and ${fill.depth}`, watcher.depth === 2 && fill.depth >= 2);
  expect(`the names set in step by step, got ${root.left}, ${shopConductor.left}, ${loose.left}, ${watcher.left}`, shopConductor.left > root.left + 8 && Math.abs(loose.left - shopConductor.left) <= 1 && watcher.left > shopConductor.left + 8);
  for (const [nth, row] of rows.entries()) {
    if (row.depth === 0) continue;
    const above = rows.slice(0, nth).reverse().find((one) => one.depth < row.depth);
    expect(`${row.name} (${row.id}) to stand below a row one step out, got ${JSON.stringify(above)}`, above && above.depth === row.depth - 1 && above.top < row.top);
  }
  expect(`the conductors labelled conductor, got ${root.labels.join(', ')} and ${shopConductor.labels.join(', ')}`, root.labels.includes('conductor') && shopConductor.labels.includes('conductor'));
  // Called for what each does: the pipeline by its name, what it does as its page says it, the blueprint beside.
  const heads = await table.locator('thead tr').last().locator('th').evaluateAll((all) => all.map((one) => one.getAttribute('data-column')));
  expect(`its columns to begin Name, Does and Blueprint, got ${heads.join(', ')}`, heads.slice(0, 3).join() === 'title,does,blueprint');
  expect(`the first view to be Processes`, (await panel.getByRole('tablist', { name: 'Views' }).getByRole('tab', { selected: true }).innerText()).trim() === 'Processes');
  expect(`Shop's pipeline called by its name, saying what it does, got ${JSON.stringify(fill)}`, fill.name === 'Build times' && fill.does.startsWith('build.ran → ') && fill.blueprint === 'std/fill');
  // What keeps it going is out of the way, and the pipeline is under Shop's conductor.
  expect(`no keeper in Processes, got ${JSON.stringify(rows.filter((one) => one.labels.includes('keeper')))}`, !rows.some((one) => one.labels.includes('keeper') || one.blueprint === 'std/fills'));
  expect(`Shop's pipeline right under Shop's conductor, got ${fill.depth}`, fill.depth === 2);
  // Activity's own tabs are super tabs, drawn apart from the table's view tabs under them; the view's Layout is a gear at
  // the right end of the row of filter, sort and search, on its line (the owner, 2026-12-07, card 1052).
  const supered = await page.evaluate(() => {
    const box = (one) => one && one.getBoundingClientRect();
    const supertabs = document.querySelector('.activity-tabs');
    const views = document.querySelector('.processes-panel [role="tablist"][aria-label="Views"]');
    const filter = box(document.querySelector('.processes-panel .view-filter-open'));
    const gear = document.querySelector('.processes-panel .view-tools .view-layout button');
    const tools = box(document.querySelector('.processes-panel .view-tools'));
    const g = box(gear);
    return {
      superTabs: supertabs?.classList.contains('super-tabs') ?? false,
      viewsSuper: views?.closest('.super-tabs') !== null,
      gear: gear ? { label: gear.getAttribute('aria-label'), middle: (g.top + g.bottom) / 2, right: g.right } : null,
      filterMiddle: filter && (filter.top + filter.bottom) / 2,
      toolsRight: tools?.right,
    };
  });
  expect(`Activity's tabs drawn as super tabs, its views' tabs not, got ${JSON.stringify(supered)}`, supered.superTabs && !supered.viewsSuper);
  // The chosen segment is only lighter: no orange foot, no sliding mark (card 1082).
  const chosenLook = await page.evaluate(() => {
    const bar = document.querySelector('.super-tabs');
    const chosen = bar?.querySelector('.view-tab[aria-selected="true"]');
    const other = bar?.querySelector('.view-tab:not([aria-selected="true"])');
    const mark = bar?.querySelector('.slide-mark-x');
    return {
      shadow: chosen && getComputedStyle(chosen).boxShadow,
      chosen: chosen && getComputedStyle(chosen).backgroundColor,
      other: other && getComputedStyle(other).backgroundColor,
      mark: mark ? getComputedStyle(mark).visibility : 'hidden',
    };
  });
  expect(`the chosen super tab lighter and with no orange mark, got ${JSON.stringify(chosenLook)}`, chosenLook.shadow === 'none' && chosenLook.mark === 'hidden' && chosenLook.chosen !== chosenLook.other);
  expect(`the Layout gear on the filter's line at the row's right end, got ${JSON.stringify(supered)}`, supered.gear?.label === 'Layout' && Math.abs(supered.gear.middle - supered.filterMiddle) <= 2 && supered.toolsRight - supered.gear.right <= 2);
  await page.screenshot({ path: `${out}/processes-0-tree.png` });

  // ── The Pipelines view: what is labelled pipeline, and nothing else ────────
  const views = panel.getByRole('tablist', { name: 'Views' });
  const view = async (name) => {
    await views.getByRole('tab', { name, exact: true }).click();
    await views.getByRole('tab', { name, exact: true, selected: true }).waitFor();
  };
  await view('Pipelines');
  const onlyPipelines = async (what) => {
    await page
      .waitForFunction(() => {
        const rows = window.processRows();
        return rows.length > 0 && rows.every((one) => one.labels.includes('pipeline'));
      }, null, { timeout: 10_000 })
      .catch(async () => {
        throw new Error(`expected only what is labelled pipeline ${what}, got ${JSON.stringify(await drawn())}`);
      });
    return drawn();
  };
  // All processes: the keeper there, called by its role, what it keeps under it.
  await view('All processes');
  await page
    .waitForFunction(() => window.processRows().some((one) => one.labels.includes('keeper')), null, { timeout: 10_000 })
    .catch(async () => {
      throw new Error(`expected the keeper in All processes, got ${JSON.stringify(await drawn())}`);
    });
  const everything = await drawn();
  const keeper = everything.find((one) => one.labels.includes('keeper'));
  const keptFill = everything.find((one) => one.id === fill.id);
  expect(`the keeper called by its role, under Shop's conductor, got ${JSON.stringify(keeper)}`, keeper.name === 'Keeps the pipelines that fill' && keeper.blueprint === 'std/fills' && keeper.depth === 2);
  expect(`the pipeline under its keeper there, got ${JSON.stringify(keptFill)}`, keptFill.depth === 3 && keptFill.top > keeper.top);
  await page.screenshot({ path: `${out}/processes-0-all.png` });
  await view('Pipelines');
  const piped = await onlyPipelines('in the Pipelines view');
  expect('the Pipelines view to hold Shop’s pipeline and not its watcher', piped.some((one) => one.id === fill.id) && !piped.some((one) => one.id === watcher.id));
  await page.screenshot({ path: `${out}/processes-1-pipelines.png` });
  await view('All processes');

  // ── A label added in its details, shown at once and said everywhere ────────
  const rowOf = (id) => table.locator(`tbody tr[data-row="${id}"]`);
  const details = async (id) => {
    await rowOf(id).locator('td.grid-button button', { hasText: 'Details' }).click();
    const drawer = drawerAtRest(page);
    await drawer.locator(`.process-labels[data-process="${id}"]`).waitFor();
    return drawer;
  };
  let drawer = await details(watcher.id);
  const add = async (typed, word) => {
    await drawer.getByLabel('Add a label').fill(typed);
    await drawer.locator('.process-label-add').getByRole('button', { name: 'Add', exact: true }).click();
    await drawer.locator(`.process-label[data-label="${word}"]`).waitFor();
  };
  await add('Nightly watch', 'nightly-watch');
  // Its row says it with no reload: the list is read again as the daemon says it was labelled.
  await rowOf(watcher.id).locator('.tag', { hasText: /^nightly-watch$/ }).waitFor();
  const listed = JSON.parse((await cli('processes', '--json')).stdout).instances.find((one) => one.id === watcher.id);
  expect(`the daemon to say its labels, got ${JSON.stringify(listed?.labels)}`, Array.isArray(listed?.labels) && listed.labels.includes('nightly-watch'));
  await page.screenshot({ path: `${out}/processes-2-labelled.png` });
  await add('pipeline', 'pipeline');
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // The Log says it was labelled, and by whom.
  await page.locator('.activity-tabs').getByRole('tab', { name: 'Log', exact: true }).click();
  await page.locator('.factory-log tr[data-topic="instance.labelled"]', { hasText: 'nightly-watch' }).waitFor();
  const logged = (await page.locator('.factory-log tr[data-topic="instance.labelled"]').first().innerText()).replace(/\s+/g, ' ');
  expect(`the Log to say who labelled it, got "${logged}"`, logged.includes('Labelled') && logged.includes('by You'));
  await page.locator('.activity-tabs').getByRole('tab', { name: 'Processes', exact: true }).click();

  // Labelled pipeline, it is in the Pipelines view; the label removed there, it leaves it with no reload.
  await view('Pipelines');
  await rowOf(watcher.id).waitFor();
  await onlyPipelines('with the watcher labelled pipeline');
  drawer = await details(watcher.id);
  await drawer.getByRole('button', { name: 'Remove the label pipeline', exact: true }).click();
  await drawer.locator('.process-label[data-label="pipeline"]').waitFor({ state: 'detached' });
  await rowOf(watcher.id).waitFor({ state: 'detached' });
  expect('its other label kept', (await drawer.locator('.process-label[data-label="nightly-watch"]').count()) === 1);
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });
  await view('All processes');
  await page.screenshot({ path: `${out}/processes-3-removed.png` });

  // ── Nothing over anything else, at the desk's width and a phone's ──────────
  const crowded = await pageCrowded(page, '.view:not([hidden])');
  expect(`nothing of Activity over anything else at the desk: ${crowded.join('; ')}`, crowded.length === 0);
  await page.setViewportSize({ width: 390, height: 800 });
  await rowOf(watcher.id).waitFor();
  const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`the page not to scroll sideways at a phone's width, got ${sideways}px`, sideways <= 0);
  const crowdedPhone = await pageCrowded(page, '.view:not([hidden])');
  expect(`nothing of Activity over anything else at a phone's width: ${crowdedPhone.join('; ')}`, crowdedPhone.length === 0);
  await page.screenshot({ path: `${out}/processes-4-phone.png` });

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
