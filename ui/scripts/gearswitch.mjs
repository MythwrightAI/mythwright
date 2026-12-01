// What a project comes by from its board's page: a line of the gear's menu there, a switch, for whoever may apply
// a blueprint, here A/B testing, which needs the board and the fleet.
//
//   DAEMON=../target/debug/factory node scripts/gearswitch.mjs [out-dir]
//
// Works has a board and a fleet and no A/B testing: the line is off and says what it is, by the boxes on the screen
// and moving nothing; pressed, the project has it, with the menu still open and the page not read again, and the side
// table is there. On, it is drawn as on and is not turned off there. What looks after it is stopped where
// everything running is, after which the line is off again with the table still there, and gives it back, asked for
// once however often it is pressed before the answer is in. Ledger has a board and no fleet: its line is closed and
// says why. Somebody who may not apply is offered no line while it is off, and is told where it is on. And the menu
// by its boxes again at 600 wide and at a phone's width. The board's gear has no switch for features, which are cards
// of the board now (`kinds.mjs`), nor for card times, which are on every card (`cardtimes.mjs`). The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'gearswitch-data');
const home = join(out, 'gearswitch-home');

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
  // What is drawn of the gear's menu on a page: its lines by their words, and where everything is.
  const head = (on = page) => {
    const gear = on.locator('.view-head .head-acts').getByRole('button', { name: 'More for this page', exact: true });
    const menu = on.locator('.row-menu');
    const line = menu.getByRole('menuitemcheckbox', { name: 'A/B testing', exact: true });
    // A line that is pressed by what it is called and the faint words after it; one that only says something by its words.
    const lines = () =>
      menu.locator(':scope > *').evaluateAll((all) =>
        all.map((one) => (one.matches('button') ? [...one.querySelectorAll('.truncate, .hint')].map((part) => part.textContent).join(' ') : one.textContent).replace(/\s+/g, ' ').trim()),
      );
    return { gear, menu, line, lines };
  };
  const board = async (id, called, on = page) => {
    await on.evaluate((to) => (location.hash = to), `/board/${id}`);
    await on.getByRole('heading', { name: `${called} board`, level: 1 }).waitFor();
    await on.locator('.board .column').first().waitFor();
  };
  // Where the page under the menu is: nothing of it moves for the menu being opened or its switch pressed.
  const places = (on = page) =>
    on.evaluate(() => ['.view-head', '.board .column', '.nav'].map((one) => JSON.stringify(document.querySelector(one)?.getBoundingClientRect())).join(' '));
  // The menu by its boxes: on the screen, under its gear, every line inside it and none over another. A board's gear
  // holds its tables and its tools too, and where the screen has not the height for all of it under the gear the menu
  // scrolls in itself: the line that is held here and what it says are whole inside it as it opens, every line is
  // between its sides, and its last line is inside it once it is scrolled to its end.
  const framed = async (where, on = page) => {
    const { gear, menu } = head(on);
    const got = await menu.evaluate((box) => {
      const of = (one) => {
        const at = one.getBoundingClientRect();
        return { left: at.left, right: at.right, top: at.top, bottom: at.bottom };
      };
      const all = [...box.children];
      const held = all.findIndex((one) => one.matches('[role="menuitemcheckbox"]'));
      const first = { menu: of(box), lines: all.map(of), held, scrolls: box.scrollHeight - box.clientHeight, wide: window.innerWidth, tall: window.innerHeight, sideways: document.documentElement.scrollWidth - window.innerWidth };
      box.scrollTop = box.scrollHeight;
      const last = of(all.at(-1));
      box.scrollTop = 0;
      return { ...first, last };
    });
    const from = await gear.boundingBox();
    const told = JSON.stringify(got);
    expect(`the gear's menu to be on the screen ${where}: ${told}`, got.menu.left >= 0 && got.menu.top >= 0 && got.menu.right <= got.wide && got.menu.bottom <= got.tall);
    expect(`the gear's menu to be under its gear ${where}: ${told}`, got.menu.top >= from.y + from.height - 0.5);
    for (const [at, one] of got.lines.entries()) {
      // What is under the menu's foot is reached by scrolling it; the line held here and what it says are not.
      const shown = got.scrolls <= 0 || at === got.held || at === got.held + 1;
      expect(`every line of the menu to be inside it ${where}: ${told}`, one.left >= got.menu.left - 0.5 && one.right <= got.menu.right + 0.5 && one.top >= got.menu.top - 0.5 && (!shown || one.bottom <= got.menu.bottom + 0.5));
      for (const other of got.lines.slice(at + 1)) expect(`no line of the menu to lie over another ${where}: ${told}`, one.bottom <= other.top + 0.5 || other.bottom <= one.top + 0.5);
    }
    expect(`the menu's last line to be inside it once it is scrolled to its end ${where}: ${told}`, got.last.top >= got.menu.top - 0.5 && got.last.bottom <= got.menu.bottom + 0.5);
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
  await theirs.gear.click();
  await theirs.menu.waitFor();
  expect(`somebody who may not apply to be offered no line for what the project has not got; got ${(await theirs.lines()).join(' | ')}`, (await theirs.line.count()) === 0 && !(await theirs.lines()).some((one) => /A\/B testing|Features/.test(one)));
  await lesser.keyboard.press('Escape');
  await theirs.menu.waitFor({ state: 'detached' });

  // Works has a board and a fleet and no A/B testing: the line is there, off, and says what it is.
  await board('works', 'Works');
  expect('Works to list no tests before it has any', !(await hasTests('works')));
  const { gear, menu, line, lines } = head();
  const before = await places();
  await gear.click();
  await line.waitFor();
  expect('the line to be a switch that is off and can be pressed', (await line.getAttribute('aria-checked')) === 'false' && (await line.getAttribute('aria-disabled')) === null);
  const offered = await lines();
  const at = offered.indexOf('A/B testing');
  expect(
    `the gear to offer A/B testing after the page's address, saying what it is, before what every table has, and no switch for card times or features; got ${offered.join(' | ')}`,
    at === 1 && offered[0] === 'Copy link' && offered[2] === SAYS && /^Export as CSV/.test(offered[3]) && !offered.some((one) => /Features|Card times/.test(one)),
  );
  await framed('with the line off');
  expect('nothing of the page to move for the menu being opened', (await places()) === before);
  await page.screenshot({ path: `${out}/gearswitch-4-gear-off.png` });

  // Pressed, the project has A/B testing: the switch is on with the menu still open, the side panel
  // lists them, and the page was not read again.
  await page.evaluate(() => (window.asItWas = true));
  await line.click();
  await menu.locator('[role="menuitemcheckbox"][aria-checked="true"]', { hasText: 'A/B testing' }).waitFor();
  await testsThere('works');
  expect('the page not to have been read again', await page.evaluate(() => window.asItWas === true));
  expect('nothing to be said to have gone wrong', (await page.locator('.toast.bad').count()) === 0);
  await framed('with the line just turned on');
  expect('nothing of the page to move for the switch being pressed', (await places()) === before);
  const fromTerminal = JSON.parse((await cli('instances', '--project', 'works', '--json')).stdout).instances.filter((one) => one.blueprint.split('@')[0] === 'std/ab');
  expect(`one instance of A/B testing's blueprint to be alive for Works, told its project; got ${JSON.stringify(fromTerminal.map((one) => one.params))}`, fromTerminal.length === 1 && fromTerminal[0].params.project === 'works');
  await page.screenshot({ path: `${out}/gearswitch-5-gear-turned-on.png` });
  // Pressed again where the menu was opened while it was off, nothing is applied: it says that it is on.
  await line.click();
  await page.locator('.toast', { hasText: ON }).waitFor();
  expect('the switch to stay on', (await line.getAttribute('aria-checked')) === 'true');
  // What it said is gone before anything else is looked at: it is said of this project and no other.
  await page.locator('.toast', { hasText: ON }).waitFor({ state: 'detached' });
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });

  // Opened again it is drawn as on, and is not turned off there: it says where that is done.
  await gear.click();
  await line.waitFor();
  expect('the line of a project that has A/B testing to be on and closed', (await line.getAttribute('aria-checked')) === 'true' && (await line.getAttribute('aria-disabled')) === 'true');
  expect(`the closed line to say where it is turned off, got ${await line.getAttribute('title')}`, /stopped under Activity/.test((await line.getAttribute('title')) ?? ''));
  expect(`the menu to say that it is on and what stopping it comes to; got ${(await lines()).join(' | ')}`, (await lines())[2] === ON);
  await line.click({ force: true });
  expect('a press on it to change nothing and leave the menu open', (await line.getAttribute('aria-checked')) === 'true' && (await menu.count()) === 1);
  await framed('with the line on');
  await page.screenshot({ path: `${out}/gearswitch-6-gear-on.png` });
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  expect('one instance of it still, however often the line was pressed', JSON.parse((await cli('instances', '--project', 'works', '--all', '--json')).stdout).instances.filter((one) => one.blueprint.split('@')[0] === 'std/ab').length === 1);

  // Somebody who may not apply is told that it is on, on a page that followed it, and has nothing to press.
  await testsThere('works');
  await stateOf(theirUses, 'std/ab').filter({ hasText: /^Running/ }).waitFor();
  await theirs.gear.click();
  await theirs.menu.waitFor();
  expect(`somebody who may not apply to be told the project has A/B testing and offered no switch; got ${(await theirs.lines()).join(' | ')}`, (await theirs.line.count()) === 0 && (await theirs.lines())[1] === 'A/B testing: on for this project.');
  await framed('for somebody who may not apply', lesser);
  await lesser.screenshot({ path: `${out}/gearswitch-7-gear-told.png` });
  await reader.close();

  // What looks after the tests is stopped where everything running is. The table and what is in it
  // stay, the line is off again, and pressed it gives the project A/B testing back over what it kept.
  const used = await uses('works');
  await stateOf(used, 'std/ab').filter({ hasText: /^Running/ }).waitFor();
  await cli('board', 'add', 'works', 'A loyalty card');
  await cli('record', 'add', 'works', 'contests', 'card=works-1', 'contenders=worker,reviewer');
  await cli('stop', fromTerminal[0].id);
  await stateOf(used, 'std/ab').filter({ hasText: /^Not running/ }).waitFor();
  expect('the tests to be listed still once what looks after them is stopped', (await hasTests('works')));
  await gear.click();
  await line.waitFor();
  expect('the line to be off again, and pressed', (await line.getAttribute('aria-checked')) === 'false' && (await line.getAttribute('aria-disabled')) === null);
  // Pressed twice before the first press is answered, the daemon is asked once: its answer is held
  // here until the second press has been made, so that the two are in that order on any machine.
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
  await line.click();
  expect('the switch not to say it is on before the daemon has answered', (await line.getAttribute('aria-checked')) === 'false');
  // A menu opened meanwhile has the line closed, saying that it is being given, and a press there asks nothing.
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  await gear.click();
  await line.waitFor();
  expect(
    `the line to be closed while it is being given, saying so; got ${await line.getAttribute('title')}`,
    (await line.getAttribute('aria-disabled')) === 'true' && (await line.getAttribute('title')) === 'It is being given: what it is is being applied.',
  );
  await line.click({ force: true });
  letGo();
  await menu.locator('[role="menuitemcheckbox"][aria-checked="true"]', { hasText: 'A/B testing' }).waitFor();
  await stateOf(used, 'std/ab').filter({ hasText: /^Running/ }).waitFor();
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });
  // Read once the answer is in and what came of it is listed: a second asking would have reached the daemon long since.
  const alive = JSON.parse((await cli('instances', '--project', 'works', '--json')).stdout).instances.filter((one) => one.blueprint.split('@')[0] === 'std/ab');
  expect(`the daemon to have been asked once for three presses, and one instance of it to be alive; asked ${asked} times, ${alive.length} alive`, asked === 1 && alive.length === 1);
  await page.unroute('**/api/projects/works/starts');
  const kept = JSON.parse((await cli('record', 'list', 'works', 'contests', '--json')).stdout).records ?? [];
  expect(`the test written before to be there still, got ${kept.map((one) => one.data?.card).join()}`, kept.length === 1 && kept[0].data?.card === 'works-1');
  expect('nothing to be said to have gone wrong', (await page.locator('.toast.bad').count()) === 0);

  // Ledger has a board and no fleet: the line is closed, and says what is lacking where it would say what A/B testing is.
  await board('ledger', 'Ledger');
  await gear.click();
  await line.waitFor();
  const why = "A test's contenders are the fleet's agents, and what it comes to goes on to the board's review: a fleet is not running for this project.";
  expect('the line of a project with no fleet to be off and closed', (await line.getAttribute('aria-checked')) === 'false' && (await line.getAttribute('aria-disabled')) === 'true');
  expect(`it to say why, to whoever points at it and in the menu; got ${await line.getAttribute('title')} and ${(await lines()).join(' | ')}`, (await line.getAttribute('title')) === why && (await lines())[2] === why);
  await line.click({ force: true });
  expect('a press on it to give the project nothing', (await line.getAttribute('aria-checked')) === 'false' && !(await hasTests('ledger')));
  await framed('with the line closed');
  await page.screenshot({ path: `${out}/gearswitch-8-gear-no-fleet.png` });
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'detached' });

  // Narrower, and at a phone's width: the menu is on the screen with the line and what it says whole inside it.
  for (const width of [600, 390]) {
    await page.setViewportSize({ width, height: 844 });
    for (const [id, called, on] of [
      ['works', 'Works', 'true'],
      ['ledger', 'Ledger', 'false'],
    ]) {
      await page.evaluate((to) => (location.hash = to), `/board/${id}`);
      await page.getByRole('heading', { name: `${called} board`, level: 1 }).waitFor();
      await gear.click();
      await line.waitFor();
      expect(`the line to say how ${called} stands at ${width} wide`, (await line.getAttribute('aria-checked')) === on && (await line.getAttribute('aria-disabled')) === 'true');
      await framed(`on the board of ${called} at ${width} wide`);
      if (width === 390) await page.screenshot({ path: `${out}/gearswitch-9-gear-phone-${id}.png` });
      await page.keyboard.press('Escape');
      await menu.waitFor({ state: 'detached' });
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
