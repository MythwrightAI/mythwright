// Where an agent of no project works, said and changed in its facts in the
// Tools panel beside a channel (`views/agentfacts.tsx`, card 870 A3).
//
//   DAEMON=../target/debug/factory node scripts/worksin.mjs [out-dir]
//
// An agent of no project added by hand from the template `helper`. Held here:
//
// - its Works on line says no project, and that it works where it is asked;
// - pressed, it offers Works in beside the project; changed to its own
//   folder, it asks once saying what that does, and the daemon holds it;
// - at 390 wide the line and the question fit, with nothing over anything.
//
// Run it with `SCHEME=light` too. The environment variables are those of
// walkthrough.mjs; the stand-in is a few lines of shell, and no agent's
// real program is started.
import { execFile, spawn } from 'node:child_process';
import { chmod, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { sideSettled, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'worksin-data');
const home = join(out, 'worksin-home');
const scheme = process.env.SCHEME ?? 'dark';

const MODELS = [
  { id: 'default', label: 'Default (recommended)', note: 'Otter 5.5 · for most things', default: true },
  { id: 'otter-5-5', label: 'Otter 5.5', note: 'For most things' },
  { id: 'quick', label: 'Quick', note: 'For quick answers' },
];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(join(home, 'stand'), { recursive: true });
const program = join(home, 'stand', 'stand');
// Asked which models it offers, its list; given a turn, it answers with the model it was started with.
await writeFile(
  program,
  `#!/bin/sh
if [ "$1" = models ]; then printf '%s\\n' '${JSON.stringify({ models: MODELS })}'; exit 0; fi
cat > /dev/null
printf '{"kind":"end","text":"On %s."}\\n' "\${3:-none}"
`,
);
await chmod(program, 0o755);
await writeFile(
  join(home, 'stand', 'extension.yaml'),
  `extension: stand
title: Stand
description: A stand-in that lists models and says which it was started with.
agent:
  program: ${program}
  args:
    - ["turn"]
    - when: \${ turn.model != null }
      args: ["--model", "\${ turn.model }"]
  input: \${ turn.prompt }
  output:
    - when: \${ event.kind == "end" }
      reply: \${ event.text }
  models:
    ask:
      args: ["models"]
      answer: \${ line.models != null }
      list: \${ line.models }
      id: \${ model.id }
      label: \${ model.label }
      note: \${ model.note }
      default: \${ model.default == true }
`,
);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('package', 'add', join(home, 'stand'));
  await cli('project', 'create', '--bare', 'Shop');
  await cli('channel', 'create', 'studio', '--project', 'shop');
  await cli('agent', 'add', 'maker', '--adapter', 'stand', '--channel', 'studio', '--template', 'helper', '--yes');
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
  const until = async (what, ask) => {
    let last;
    for (let tries = 0; tries < 300; tries += 1) {
      last = await ask();
      if (last === true) return;
      await new Promise((later) => setTimeout(later, 100));
    }
    throw new Error(`expected ${what}, and it is ${JSON.stringify(last)}`);
  };
  /** A page signed in as Ada with maker read about in the Tools panel beside studio; `holds`, where said, is what the page is told she holds. */
  const opened = async (holds = null) => {
    const one = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme })).newPage();
    one.setDefaultTimeout(20_000);
    one.on('pageerror', (err) => problems.push(err.message));
    if (holds) {
      await one.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = holds;
        await route.fulfill({ response: answer, json: me });
      });
    }
    await one.goto(url);
    await one.getByLabel('Email').fill('ada@example.com');
    await one.getByLabel('Password').fill('correct horse');
    await one.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await one.locator('.rail').waitFor();
    const rail = one.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
    await unfoldChannels(one);
    await one.locator('.nav').getByText('studio', { exact: true }).first().click();
    await one.getByRole('heading', { name: '# studio' }).waitFor();
    if ((await one.locator('.context').count()) === 0) await one.getByRole('button', { name: 'Expand the tools panel' }).click();
    await toolsAtRest(one).waitFor();
    const tab = one.locator('.context').getByRole('tab', { name: /^Channel\b/ });
    if ((await tab.getAttribute('aria-selected')) !== 'true') await tab.click();
    await one.locator('.context').getByRole('region', { name: 'Members of this channel' }).locator('.context-member', { hasText: 'maker' }).click();
    await one.locator('.context .agent-facts').waitFor();
    return one;
  };
  /** What the daemon says of an agent, asked from the owner's page as the page asks. */
  const ask = (name) => page.evaluate(async (name) => (await (await fetch('/api/agents', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json()).agents.find((one) => one.name === name), name);
  const facts = (on) => on.locator('.context .agent-facts');
  const lineOf = (on, fact) => facts(on).locator(`button.fact-line[data-fact="${fact}"]`);
  const asked = (on) => on.locator('.modal .fact-asked');
  /** Nothing of the Tools panel or the dialog over anything else, and nothing scrolling sideways. */
  const sound = async (on, what) => {
    const crowded = await pageCrowded(on, '.context');
    expect(`${what}: nothing of the Tools panel over anything else, got ${crowded.join('; ')}`, crowded.length === 0);
    const sideways = await on.evaluate(() => [...document.querySelectorAll('.context, .modal')].filter((one) => one.scrollWidth > one.clientWidth + 1).map((one) => one.className));
    expect(`${what}: nothing to scroll sideways, got ${sideways}`, sideways.length === 0);
  };

  page = await opened();
  // ---- its line says where it works ---------------------------------------------------------------------
  const before = await ask('maker');
  expect(`maker to be of no project and work where it is asked, got ${JSON.stringify(before)}`, before.project === null && before.works === 'asked');
  await until('Works on to say no project, working where it is asked', async () => (await lineOf(page, 'works').innerText()) === 'no project · works where it is asked' || (await lineOf(page, 'works').innerText()));
  await sound(page, 'its line');
  await page.screenshot({ path: `${out}/worksin-1-line-1280-${scheme}.png` });

  // ---- changed to its own folder, asked once ------------------------------------------------------------
  await lineOf(page, 'works').click();
  const where = facts(page).getByLabel('Where it works, being of no project');
  expect(`Works in to begin where it is asked, got ${await where.inputValue()}`, (await where.inputValue()) === 'asked');
  await where.selectOption('own');
  await facts(page).getByRole('button', { name: 'Change…', exact: true }).click();
  await asked(page).waitFor();
  const said = await asked(page).locator('.fact-asked-said').allInnerTexts();
  expect(
    `it to say what working in its own folder does, and nothing of a move, got ${JSON.stringify(said)}`,
    JSON.stringify(said) === JSON.stringify(['From its next piece of work it works in its own folder whatever it is asked about, and is given no work that hands it a project’s folder.']),
  );
  expect('nothing to be changed before it is answered', (await ask('maker')).works === 'asked');
  await sound(page, 'the question');
  await page.screenshot({ path: `${out}/worksin-2-asked-1280-${scheme}.png` });
  await asked(page).getByRole('button', { name: 'Change it', exact: true }).click();
  await asked(page).waitFor({ state: 'detached' });
  await until('maker to work in its own folder', async () => (await ask('maker')).works === 'own' || (await ask('maker')).works);
  const after = await ask('maker');
  expect(`nothing else of it to change, got ${JSON.stringify(after)}`, after.project === null && after.adapter === 'stand' && JSON.stringify(after.scopes) === JSON.stringify(before.scopes));
  await until('its line to say its own folder', async () => (await lineOf(page, 'works').innerText()) === 'no project · works in its own folder' || (await lineOf(page, 'works').innerText()));

  // ---- at 390 wide -----------------------------------------------------------------------------------------
  // The same page, put on a phone with the side panel put away, as a phone shows it: the Tools panel on maker.
  const narrow = page;
  await narrow.getByRole('button', { name: 'Collapse the side panel', exact: true }).click();
  await sideSettled(narrow);
  await narrow.setViewportSize({ width: 390, height: 844 });
  if ((await narrow.locator('.context').count()) === 0) await narrow.getByRole('button', { name: 'Expand the tools panel' }).click();
  await toolsAtRest(narrow).waitFor();
  await facts(narrow).waitFor();
  await lineOf(narrow, 'works').scrollIntoViewIfNeeded();
  const wide = await narrow.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing to scroll sideways at 390 wide, and it is ${wide} too wide`, wide <= 0);
  await until('the line at 390 wide', async () => (await lineOf(narrow, 'works').innerText()) === 'no project · works in its own folder' || (await lineOf(narrow, 'works').innerText()));
  await sound(narrow, 'its line at 390 wide');
  await narrow.screenshot({ path: `${out}/worksin-3-line-390-${scheme}.png` });
  await lineOf(narrow, 'works').click();
  await facts(narrow).getByLabel('Where it works, being of no project').selectOption('asked');
  await facts(narrow).getByRole('button', { name: 'Change…', exact: true }).click();
  await asked(narrow).waitFor();
  await sound(narrow, 'the question at 390 wide');
  await narrow.screenshot({ path: `${out}/worksin-4-asked-390-${scheme}.png` });
  console.log('worksin: an agent of no project says where it works, and is changed there, asked once');
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/worksin-0-failed.png` }).catch(() => {});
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
