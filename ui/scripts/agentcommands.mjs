// The commands an agent may run unasked on edit (card 483), in its setup in
// the drawer (`Commands` in `views/agentedit.tsx`, over `commandsSaid` in
// `ui/src/agentedit.ts`):
//
// - on a program its package holds to a list (a package written here, whose
//   `args` read `turn.commands`): the box under its approval mode, saying what
//   each command comes to; two typed and saved, held by the daemon, and the
//   box filled in from them when it is opened again;
// - chosen another mode than edit: the box saying they are kept and have no
//   effect there;
// - on a program that cannot be held to one (the built-in assistant): the box
//   saying so, a command typed there said in the colour of what is wrong, and
//   Save refused by the daemon with its sentence, nothing kept;
// - and nothing of the drawer over anything else, or scrolling sideways, at
//   1280 wide and a phone's, each shot with the box in view.
//
//   DAEMON=../target/debug/factory node scripts/agentcommands.mjs [out-dir]
//
// No agent's program is started: the package's names a program that is not
// here, and the rest are the built-in assistant. The environment variables
// are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openMenu } from './agentmenu.mjs';
import { agentsPage } from './apart.mjs';
import { pageCrowded } from './crowded.mjs';
import { DRAWER_AT_REST, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';
const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'agentcommands-data');
const home = join(out, 'agentcommands-home');
const holder = join(out, 'agentcommands-holder');

await mkdir(out, { recursive: true });
for (const dir of [data, home, holder]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
await mkdir(holder, { recursive: true });
await writeFile(
  join(holder, 'extension.yaml'),
  `extension: holder
title: Holder
agent:
  program: holder-is-not-here
  commands: 'Holder runs each command named unasked.'
  args:
    - each: \${ turn.commands }
      args: ["--allow", "\${ item }"]
  input: \${ turn.prompt }
  output:
    - when: \${ event.text != null }
      reply: \${ event.text }
`,
);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('package', 'add', holder);
  await cli('project', 'create', '--bare', 'Shop');
  await cli('agent', 'add', 'tester', '--project', 'shop', '--adapter', 'holder', '--scope', 'board');
  await cli('agent', 'add', 'helper', '--project', 'shop', '--adapter', 'builtin', '--scope', 'board');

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
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await agentsPage(page, out);

  const drawer = page.locator(DRAWER_AT_REST);
  const slotOf = async (name) => {
    const all = await page.evaluate(async () => (await fetch('/api/agents', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json());
    return all.agents.find((one) => one.name === name);
  };
  const edit = async (name) => {
    await openMenu(page, name);
    await page.getByRole('menuitem', { name: 'Edit…', exact: true }).click();
    await drawer.locator('.agent-setup[data-setup="hand"]').waitFor();
  };
  const putAway = async () => {
    await page.keyboard.press('Escape');
    await page.locator('.drawer').waitFor({ state: 'detached' });
  };
  const box = () => drawer.getByLabel('Commands it may run unasked on edit, a line each');
  const note = () => drawer.locator('.setup-commands > span').first();
  /** Nothing of the drawer over anything else, or scrolling sideways, with the box in view: a shot at each width. */
  const held = async (what) => {
    for (const [width, height] of [
      [1280, 860],
      [390, 844],
    ]) {
      await page.setViewportSize({ width, height });
      // On a phone the side panel lies over the page while it is open: put away, as a phone shows a page.
      const collapse = page.getByRole('button', { name: 'Collapse the side panel', exact: true }).first();
      if (width < 640 && (await collapse.isVisible())) await collapse.click();
      await sideSettled(page);
      await box().scrollIntoViewIfNeeded();
      const wrong = await pageCrowded(page, '.drawer');
      expect(`nothing of ${what} over anything else at ${width} wide, got ${JSON.stringify(wrong)}`, wrong.length === 0);
      const wide = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
      expect(`nothing to scroll sideways at ${width} wide under ${what}, and it is ${wide} too wide`, wide <= 0);
      await page.screenshot({ path: `${out}/agentcommands-${what.replace(/\W+/g, '-')}-${width}.png` });
    }
    await page.setViewportSize({ width: 1280, height: 860 });
  };

  // ---- a program held to a list: typed, saved, held, and filled in again -------------------------------------------------------------
  await edit('tester');
  expect(`the box to be empty for an agent with none, got "${await box().inputValue()}"`, (await box().inputValue()) === '');
  expect(`the box to say what each comes to, got "${await note().innerText()}"`, (await note().innerText()).startsWith('Each is a program and its first words'));
  await box().fill('npm test\n\n  node --test ');
  await held('held');
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  const said = drawer.locator('.setup-said');
  await said.waitFor();
  expect(`the daemon's sentence of what the change comes to, got "${await said.innerText()}"`, (await said.innerText()).startsWith('`tester` is changed:'));
  const saved = await slotOf('tester');
  expect(`the daemon to hold the two, got ${JSON.stringify(saved.commands)}`, JSON.stringify(saved.commands) === '["npm test","node --test"]');
  await page.locator('.drawer-leaving').waitFor({ state: 'detached' }).catch(() => undefined);
  await putAway();
  await edit('tester');
  expect(`the box filled in from what it holds, got "${await box().inputValue()}"`, (await box().inputValue()) === 'npm test\nnode --test');

  // ---- another mode than edit: kept, and said to have no effect there -----------------------------------------------------------------
  await drawer.locator('.program-mode select').selectOption('read');
  expect(`the box to say they have no effect on read, got "${await note().innerText()}"`, (await note().innerText()) === 'Used only on edit: on read these are kept and have no effect.');
  await held('on read');
  await putAway();

  // ---- a program that cannot be held to one: said so, and Save refused with nothing kept ----------------------------------------------
  await edit('helper');
  const loose = await note().innerText();
  expect(`the box to say the program cannot be held to a list, got "${loose}"`, loose.includes('cannot be held to one') && !(await note().evaluate((one) => one.classList.contains('setup-commands-bad'))));
  await box().fill('npm test');
  expect('a command typed there to be said as what is wrong', await note().evaluate((one) => one.classList.contains('setup-commands-bad')));
  await held('cannot be held');
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await until('the daemon to refuse it', async () => (await said.count()) > 0 && (await said.innerText()).includes('would have no effect on its agents'));
  expect('nothing kept of it', JSON.stringify((await slotOf('helper')).commands) === '[]');
  expect(`no error on the page, got ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('agentcommands: ok');

async function until(what, ask) {
  for (let tries = 0; tries < 300; tries += 1) {
    if (await ask()) return;
    await new Promise((later) => setTimeout(later, 100));
  }
  throw new Error(`expected ${what}`);
}
