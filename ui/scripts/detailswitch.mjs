// What a project comes by from its board's page: a line of its Details there, in the Tools panel beside it, a switch,
// for whoever may apply a blueprint, here A/B testing, which needs the board and the fleet.
//
//   DAEMON=../target/debug/factory node scripts/detailswitch.mjs [out-dir]
//
// Works has a board and a fleet and no A/B testing: the switch is off and says what it is, first in the Details, by
// the boxes on the screen and moving nothing; pressed, the project has it, with the Details still open and the page
// not read again, and the side table is there. On, it is drawn as on and is not turned off there. What looks after it
// is stopped where everything running is, after which the switch is off again with the table still there, and gives
// it back, asked for once however often it is pressed before the answer is in: closed meanwhile, saying so. Ledger has
// a board and no fleet: its switch is closed and says why. Somebody who may not apply is offered no switch while it is
// off, and is told where it is on. And the Details by their boxes again at 600 wide and at a phone's width. The
// board's Details have no switch for features, which are cards of the board now (`kinds.mjs`), nor for card times,
// which are on every card (`cardtimes.mjs`). The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { openDetails } from './gear.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'detailswitch-data');
const home = join(out, 'detailswitch-home');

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
  // One with what a project usually starts with, which is a board and a fleet and no A/B testing; and one with a board alone.
  await cli('project', 'create', 'Works');
  await cli('project', 'create', '--bare', 'Ledger');
  await cli('apply', 'std/board', '--project', 'ledger');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const own = await browser.newContext({ viewport: { width: 1500, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await own.newPage();
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** What a control says: its title, or what the client's tip holds of it while the pointer rests there (`data-title`, card 1062). */
  const saysOf = async (one) => (await one.getAttribute('title')) ?? (await one.getAttribute('data-title'));

  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const resources = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const signIn = async (on) => {
    await on.getByLabel('Email').fill('ada@example.com');
    await on.getByLabel('Password').fill('correct horse');
    await on.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await on.locator('.rail').waitFor();
  };
  // The table of a project's tests sits beside its board, and so is reached from the board's page and not listed in the
  // side panel: whether the project has it is asked of the daemon, as the terminal asks it.
  const hasTests = async (id) => (await cli('record', 'list', id, 'contests').then(() => true, () => false));
  const testsThere = async (id) => {
    for (let tries = 0; tries < 100 && !(await hasTests(id)); tries += 1) await new Promise((done) => setTimeout(done, 100));
    if (!(await hasTests(id))) throw new Error(`expected ${id} to have its table of tests`);
  };
  // What runs in a project, as its Blueprints page says it, in a page of its own beside the one being looked at, which
  // follows what begins and ends there; a blueprint's state on its row.
  const uses = async (id, on = page) => {
    const beside = await on.context().newPage();
    await beside.goto(`${url}/${id}/blueprints`);
    await beside.locator('.rail').or(beside.getByLabel('Email')).first().waitFor();
    if ((await beside.getByLabel('Email').count()) > 0) await signIn(beside);
    const list = beside.locator(`.blueprints-page[data-project="${id}"]`);
    await list.waitFor();
    return list;
  };
  const stateOf = (list, name) => list.locator(`tr.blueprint-row[data-blueprint="${name}"] .blueprint-state`);
  // What is drawn of the Details on a page: the switch, each group by its words, and where everything is.
  const head = (on = page) => {
    const part = on.locator('.view .table-with > .table-tools .table-details');
    const line = part.getByRole('switch', { name: 'A/B testing', exact: true });
    // Each group as a line of words: its heading, and what its lines say.
    const lines = () =>
      part.evaluate((box) => [...box.querySelectorAll('.tools-group')].map((group) => `${group.dataset.heading}: ${[...group.querySelector('.table-details-lines').children].map((one) => (one.matches('.table-detail') ? [...one.querySelectorAll('.truncate, .hint')].map((bit) => bit.textContent).join(' ') : one.textContent).replace(/\s+/g, ' ').trim()).join(' | ')}`));
    return { part, line, lines, open: () => openDetails(on) };
  };
  const board = async (id, called, on = page) => {
    await on.evaluate((to) => (location.hash = to), `/board/${id}`);
    await on.getByRole('heading', { name: `${called} board`, level: 1 }).waitFor();
    await on.locator('.board .column').first().waitFor();
  };
  // Where the page beside the panel is: nothing of it moves for the switch being pressed.
  const places = (on = page) =>
    on.evaluate(() => ['.view-head', '.board .column', '.nav', '.table-tools'].map((one) => JSON.stringify(document.querySelector(one)?.getBoundingClientRect())).join(' '));
  // The Details by their boxes: in the window, from the top of the page's area or over the page on a phone, every
  // line inside the panel and none over another, the switch's group first, and nothing scrolling sideways.
  const framed = async (where, on = page) => {
    const got = await on.locator('.view .table-with > .table-tools').evaluate((panel) => {
      const of = (one) => {
        const at = one.getBoundingClientRect();
        return { left: at.left, right: at.right, top: at.top, bottom: at.bottom };
      };
      const lines = [...panel.querySelectorAll('.table-details .tools-name, .table-details .tools-heading, .table-details .table-details-lines > *')].map(of);
      // The view's settings stand first, and then the board's own.
      return { panel: of(panel), view: of(panel.closest('.view')), lines, first: panel.querySelectorAll('.table-details .tools-heading')[1]?.textContent, wide: window.innerWidth, tall: window.innerHeight, sideways: document.documentElement.scrollWidth - window.innerWidth };
    });
    const told = JSON.stringify({ panel: got.panel, view: got.view });
    expect(`the panel to be on the screen ${where}: ${told}`, got.panel.left >= -0.5 && got.panel.right <= got.wide + 0.5 && got.panel.bottom <= got.tall + 0.5);
    const over = got.panel.left <= 0.5 && got.panel.right >= got.wide - 0.5;
    expect(`the panel to stand from the top of the page's area, or to have the screen ${where}: ${told}`, over || Math.abs(got.panel.top - got.view.top) <= 0.5);
    expect(`A/B testing to be the first of the Details after the view's settings ${where}, got ${got.first}`, got.first === 'A/B testing');
    for (const [at, one] of got.lines.entries()) {
      expect(`every line of the Details to be inside the panel ${where}: ${JSON.stringify(one)} in ${told}`, one.left >= got.panel.left - 0.5 && one.right <= got.panel.right + 0.5);
      for (const other of got.lines.slice(at + 1)) {
        const lies = one.left < other.right - 0.5 && other.left < one.right - 0.5 && one.top < other.bottom - 0.5 && other.top < one.bottom - 0.5;
        expect(`no line of the Details to lie over another ${where}: ${JSON.stringify([one, other])}`, !lies);
      }
    }
    expect(`the page not to scroll sideways ${where}`, got.sideways <= 0);
  };
  const SAYS = "A card worked several ways at once, each contender in a place of its own, judged as its test says, and the winner's work taken on to review.";
  const ON = 'On for this project. Stopping what runs it, under Activity, ends what it does and keeps what it made.';

  // Somebody who may not apply a blueprint, on a page of their own: what they hold, as the daemon says it, without that.
  const reader = await browser.newContext({ viewport: { width: 1500, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const lesser = await reader.newPage();
  lesser.on('pageerror', (err) => problems.push(err.message));
  await lesser.route('**/api/me', async (route) => {
    const answer = await route.fetch();
    const who = await answer.json();
    who.principal.scopes = ['projects', 'records', 'board', 'channels', 'search', 'blueprints:read', 'fleet:read', 'agents:read'];
    await route.fulfill({ response: answer, json: who });
  });
  await lesser.goto(`${url}/#/board/works`);
  await signIn(lesser);
  const theirPanel = lesser.getByRole('button', { name: 'Resources', exact: true });
  if ((await theirPanel.getAttribute('aria-pressed')) !== 'true') await theirPanel.click();
  await unfoldAll(lesser);
  await board('works', 'Works', lesser);
  const theirUses = await uses('works', lesser);
  const theirs = head(lesser);
  await theirs.open();
  await theirs.part.locator('.tools-group[data-heading="Activity"]').waitFor();
  expect(`somebody who may not apply to be offered no switch for what the project has not got; got ${(await theirs.lines()).join(' | ')}`, (await theirs.line.count()) === 0 && !(await theirs.lines()).some((one) => /A\/B testing|Features/.test(one)));

  // Works has a board and a fleet and no A/B testing: the switch is there, off, first, and says what it is.
  await board('works', 'Works');
  expect('Works to list no tests before it has any', !(await hasTests('works')));
  const { line, lines, open } = head();
  await open();
  await line.waitFor();
  const before = await places();
  expect('the line to be a switch that is off and can be pressed', !(await line.isChecked()) && !(await line.isDisabled()));
  const offered = await lines();
  expect(
    `the Details to offer A/B testing first after the view's settings, saying what it is, before what every table has, and no switch for card times or features; got ${offered.join(' | ')}`,
    /^View settings: /.test(offered[0]) && offered[1] === `A/B testing: Off | ${SAYS}` && /^Board settings: /.test(offered[2]) && !offered.some((one) => /Features|Card times/.test(one)),
  );
  await framed('with the switch off');
  await page.screenshot({ path: `${out}/detailswitch-4-off.png` });

  // Pressed, the project has A/B testing: the switch is on with the Details still open, the side panel
  // lists them, and the page was not read again.
  await page.evaluate(() => (window.asItWas = true));
  await line.click();
  await page.waitForFunction(() => document.querySelector('.table-details input[role="switch"][aria-label="A/B testing"]')?.checked === true);
  await testsThere('works');
  expect('the page not to have been read again', await page.evaluate(() => window.asItWas === true));
  expect('nothing to be said to have gone wrong', (await page.locator('.toast.bad').count()) === 0);
  await framed('with the switch just turned on');
  expect('nothing of the page to move for the switch being pressed', (await places()) === before);
  const fromTerminal = JSON.parse((await cli('processes', '--project', 'works', '--json')).stdout).instances.filter((one) => one.blueprint.split('@')[0] === 'std/ab');
  expect(`one instance of A/B testing's blueprint to be alive for Works, told its project; got ${JSON.stringify(fromTerminal.map((one) => one.params))}`, fromTerminal.length === 1 && fromTerminal[0].params.project === 'works');
  await page.screenshot({ path: `${out}/detailswitch-5-turned-on.png` });

  // On, it is drawn as on and is not turned off there: it says where that is done.
  expect('the switch of a project that has A/B testing to be on and closed', (await line.isChecked()) && (await line.isDisabled()));
  // Its words are the client's tip while the pointer rests on it (card 1062): read once the pointer has gone.
  await page.mouse.move(1, 1);
  await line.evaluate((one) => new Promise((done) => (one.getAttribute('title') !== null ? done() : new MutationObserver((_, seen) => one.getAttribute('title') !== null && (seen.disconnect(), done())).observe(one, { attributes: true }))));
  expect(`the closed switch to say where it is turned off, got ${await line.getAttribute('title')}`, /stopped under Activity/.test((await line.getAttribute('title')) ?? ''));
  expect(`the Details to say that it is on and what stopping it comes to; got ${(await lines()).join(' | ')}`, (await lines())[1] === `A/B testing: On | ${ON}`);
  await line.click({ force: true });
  expect('a press on it to change nothing', await line.isChecked());
  await framed('with the switch on');
  await page.screenshot({ path: `${out}/detailswitch-6-on.png` });
  expect('one instance of it still, however often the switch was pressed', JSON.parse((await cli('processes', '--project', 'works', '--all', '--json')).stdout).instances.filter((one) => one.blueprint.split('@')[0] === 'std/ab').length === 1);

  // Somebody who may not apply is told that it is on, on a page that followed it, and has nothing to press.
  await testsThere('works');
  await stateOf(theirUses, 'std/ab').filter({ hasText: /^Running/ }).waitFor();
  await lesser.waitForFunction(() => [...document.querySelectorAll('.table-details .tools-heading')].some((one) => one.textContent === 'A/B testing'));
  expect(`somebody who may not apply to be told the project has A/B testing and offered no switch; got ${(await theirs.lines()).join(' | ')}`, (await theirs.line.count()) === 0 && (await theirs.lines())[1] === 'A/B testing: On for this project.');
  await framed('for somebody who may not apply', lesser);
  await lesser.screenshot({ path: `${out}/detailswitch-7-told.png` });
  await reader.close();

  // What looks after the tests is stopped where everything running is. The table and what is in it
  // stay, the switch is off again, and pressed it gives the project A/B testing back over what it kept.
  const used = await uses('works');
  await stateOf(used, 'std/ab').filter({ hasText: /^Running/ }).waitFor();
  await cli('board', 'add', 'works', 'A loyalty card');
  await cli('record', 'add', 'works', 'contests', 'card=works-1', 'contenders=worker,reviewer');
  await cli('stop', fromTerminal[0].id);
  await stateOf(used, 'std/ab').filter({ hasText: /^Not running/ }).waitFor();
  expect('the tests to be listed still once what looks after them is stopped', (await hasTests('works')));
  await page.waitForFunction(() => document.querySelector('.table-details input[role="switch"][aria-label="A/B testing"]')?.checked === false);
  expect('the switch to be off again, and pressed', !(await line.isChecked()) && !(await line.isDisabled()));
  // Pressed twice before the first press is answered, the daemon is asked once: its answer is held
  // here until the second press has been tried, so that the two are in that order on any machine.
  let asked = 0;
  let reached;
  let letGo;
  const begun = new Promise((there) => (reached = there));
  const held = new Promise((go) => (letGo = go));
  await page.route('**/api/projects/works/starts', async (route) => {
    asked += 1;
    reached();
    await held;
    await route.continue();
  });
  await line.click();
  await begun;
  // Meanwhile the switch is closed, saying that it is being given, and a press there asks nothing.
  expect(
    `the switch to be closed while it is being given, saying so; got ${await saysOf(line)}`,
    (await line.isDisabled()) && (await saysOf(line)) === 'It is being given: what it is is being applied.',
  );
  await line.click({ force: true });
  expect('the switch not to say it is on before the daemon has answered', !(await line.isChecked()));
  letGo();
  await page.waitForFunction(() => document.querySelector('.table-details input[role="switch"][aria-label="A/B testing"]')?.checked === true);
  await stateOf(used, 'std/ab').filter({ hasText: /^Running/ }).waitFor();
  // Read once the answer is in and what came of it is listed: a second asking would have reached the daemon long since.
  const alive = JSON.parse((await cli('processes', '--project', 'works', '--json')).stdout).instances.filter((one) => one.blueprint.split('@')[0] === 'std/ab');
  expect(`the daemon to have been asked once for two presses, and one instance of it to be alive; asked ${asked} times, ${alive.length} alive`, asked === 1 && alive.length === 1);
  await page.unroute('**/api/projects/works/starts');
  const kept = JSON.parse((await cli('record', 'list', 'works', 'contests', '--json')).stdout).records ?? [];
  expect(`the test written before to be there still, got ${kept.map((one) => one.data?.card).join()}`, kept.length === 1 && kept[0].data?.card === 'works-1');
  expect('nothing to be said to have gone wrong', (await page.locator('.toast.bad').count()) === 0);

  // Ledger has a board and no fleet: the switch is closed, and says what is lacking where it would say what A/B testing is.
  await board('ledger', 'Ledger');
  await open();
  await line.waitFor();
  const why = "A test's contenders are the fleet's agents, and what it comes to goes on to the board's review: a fleet is not running for this project.";
  expect('the switch of a project with no fleet to be off and closed', !(await line.isChecked()) && (await line.isDisabled()));
  expect(`it to say why, to whoever points at it and in the Details; got ${await line.getAttribute('title')} and ${(await lines()).join(' | ')}`, (await line.getAttribute('title')) === why && (await lines())[1] === `A/B testing: Off | ${why}`);
  await line.click({ force: true });
  expect('a press on it to give the project nothing', !(await line.isChecked()) && !(await hasTests('ledger')));
  await framed('with the switch closed');
  await page.screenshot({ path: `${out}/detailswitch-8-no-fleet.png` });

  // Narrower, and at a phone's width: the Details are on the screen with the switch and what it says whole inside them.
  for (const width of [600, 390]) {
    await page.setViewportSize({ width, height: 844 });
    for (const [id, called, on] of [
      ['works', 'Works', true],
      ['ledger', 'Ledger', false],
    ]) {
      await page.evaluate((to) => (location.hash = to), `/board/${id}`);
      await page.getByRole('heading', { name: `${called} board`, level: 1 }).waitFor();
      await open();
      await line.waitFor();
      expect(`the switch to say how ${called} stands at ${width} wide`, (await line.isChecked()) === on && (await line.isDisabled()));
      await framed(`on the board of ${called} at ${width} wide`);
      if (width === 390) await page.screenshot({ path: `${out}/detailswitch-9-phone-${id}.png` });
    }
  }
  await page.setViewportSize({ width: 1500, height: 900 });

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
