// An agent's details changed where they are shown, in the Tools panel
// beside a channel (`views/agentfacts.tsx`, its words in
// `src/agentchanged.ts`).
//
//   DAEMON=../target/debug/factory node scripts/agentfacts.mjs [out-dir]
//
// An agent added by hand runs on a stand-in package that lists models and
// says, as its answer, the model it was started with. Held here:
//
// - to the owner each line (Runs on, Approval mode, Sees, Works on, The web) is
//   pressed to change it in its place;
// - its model changed there asks once, saying that it is from its next
//   turn and that its conversations carry over; answered, the daemon holds
//   it, the line says it by its name, and the next turn runs on it;
// - asked and not answered (leave to do anything, no wall, put away by
//   Cancel and by Escape), nothing changes;
// - the web, and another project, each asked once with what they do;
// - to somebody who may not change agents, the same lines are words only.
//
// Run it with `SCHEME=light` too. The environment variables are those of
// walkthrough.mjs; the stand-in is a few lines of shell, and no agent's
// real program is started.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// an agent's details in the Tools panel beside a channel changed where they are
// shown (card 833): to the owner Runs on, May do, Sees, Works on and The web
// each pressed to change it; its model put back as it was when its program is
// changed and changed back; its model changed in place, asked once with what it
// does (from its next turn, its conversations carried over, a card's own model
// kept), held by the daemon, said by its name, and its next turn run on it;
// full leave asked and not answered changing nothing; the web and another
// project, each asked with what it does; to somebody who may not change agents,
// the same lines as words only; Made from naming the template the agent was
// made from (card 870). Run it with `SCHEME=light` too (`agentfacts-*.png`).
import { execFile, spawn } from 'node:child_process';
import { chmod, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'agentfacts-data');
const home = join(out, 'agentfacts-home');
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
  await cli('project', 'create', '--bare', 'Cafe');
  await cli('channel', 'create', 'studio', '--project', 'shop');
  await cli('agent', 'add', 'maker', '--adapter', 'stand', '--model', 'otter-5-5', '--project', 'shop', '--channel', 'studio', '--template', 'helper', '--yes');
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
  // ---- to the owner, each line is pressed to change it ------------------------------------------------
  const pressable = await facts(page).locator('button.fact-line').evaluateAll((all) => all.map((one) => one.dataset.fact));
  expect(`Runs on, Approval mode, Sees, Works on and The web to be pressed to change them, got ${pressable}`, pressable.join() === 'runs,may,sees,works,web');
  expect(`Runs on to say the model by its name, got ${await lineOf(page, 'runs').innerText()}`, (await lineOf(page, 'runs').innerText()) === 'Stand · Otter 5.5');
  // The template it was made from, for reading only: nothing follows it (card 870).
  expect(`Made from to name its template, got "${await facts(page).locator('.agent-made-from').innerText()}"`, (await facts(page).locator('.agent-made-from').innerText()) === 'helper');
  await page.screenshot({ path: `${out}/agentfacts-1-lines-${scheme}.png` });

  // ---- its model, changed in its place, asked once -----------------------------------------------------
  await lineOf(page, 'runs').click();
  const editing = facts(page).locator('.fact-edit[data-fact="runs"]');
  await editing.waitFor();
  const model = editing.locator('label', { hasText: /^Model/ }).locator('select');
  await page.waitForFunction(() => [...document.querySelectorAll('.fact-edit select')].some((one) => [...one.options].some((option) => option.textContent === 'Quick')));
  expect(`the line it runs on now to be chosen, got ${await model.inputValue()}`, (await model.inputValue()) === 'otter-5-5');
  expect('Change… to wait for a change', await editing.getByRole('button', { name: 'Change…', exact: true }).isDisabled());
  // Put on another program and back while it is changed, it is back on its own model, and nothing is changed.
  const programOf = editing.getByLabel('Its program');
  await programOf.selectOption('builtin');
  await until('no model to be asked of the built-in assistant', async () => (await editing.locator('label', { hasText: /^Model/ }).count()) === 0);
  await programOf.selectOption('stand');
  await page.waitForFunction(() => [...document.querySelectorAll('.fact-edit select')].some((one) => [...one.options].some((option) => option.textContent === 'Quick')));
  await until('its own model to be chosen again', async () => (await model.inputValue()) === 'otter-5-5' || (await model.inputValue()));
  expect('nothing to be changed by going and coming back', await editing.getByRole('button', { name: 'Change…', exact: true }).isDisabled());
  await model.selectOption('quick');
  await editing.getByRole('button', { name: 'Change…', exact: true }).click();
  await asked(page).waitFor();
  const words = await asked(page).locator('.fact-asked-said').allInnerTexts();
  expect(
    `it to say what the change does, got ${JSON.stringify(words)}`,
    JSON.stringify(words) ===
      JSON.stringify([
        'From its next turn maker runs on Stand on Quick. A turn in hand goes on as it began.',
        'What it remembers of each conversation carries over: its program is handed the same conversation again.',
        'On a card whose Members name a model for it, its turns there keep that model.',
      ]),
  );
  expect('nothing to be changed before it is answered', (await ask('maker')).model === 'otter-5-5');
  await sound(page, 'the question of a model');
  await page.screenshot({ path: `${out}/agentfacts-2-asked-${scheme}.png` });
  await asked(page).getByRole('button', { name: 'Change it', exact: true }).click();
  await asked(page).waitFor({ state: 'detached' });
  await until('maker to run on Quick', async () => (await ask('maker')).model === 'quick' || (await ask('maker')).model);
  await until('its line to say Quick, in place of its editing', async () => (await lineOf(page, 'runs').count()) === 1 && (await lineOf(page, 'runs').innerText()) === 'Stand · Quick');
  // Its next turn runs on it.
  await cli('post', 'studio', '@maker', 'which', 'model?');
  await page.locator('.channel .body', { hasText: 'On quick.' }).waitFor({ timeout: 30_000 });

  // ---- asked and not answered, nothing changes ---------------------------------------------------------
  await lineOf(page, 'may').click();
  const may = facts(page).locator('.fact-edit[data-fact="may"]');
  await may.getByLabel(/^Approval mode, set by /).selectOption('full');
  await may.getByRole('button', { name: 'Change…', exact: true }).click();
  await asked(page).waitFor();
  const full = await asked(page).locator('.fact-asked-said').allInnerTexts();
  expect(`leave to do anything to say what it lets its program do, got ${JSON.stringify(full)}`, full[0].startsWith('From its next turn its program may do full: anything, unasked.') && full.some((one) => one.includes('asks nobody first')));
  await asked(page).getByRole('button', { name: 'Cancel', exact: true }).click();
  await asked(page).waitFor({ state: 'detached' });
  await may.getByRole('button', { name: 'Cancel', exact: true }).click();
  await lineOf(page, 'may').waitFor();
  expect('it to be held as it was', (await ask('maker')).permission_mode === 'edit');
  // No wall, the same: said as `mw help wall` says it, and not answered.
  await lineOf(page, 'sees').click();
  await facts(page).getByLabel('What its program sees of this device').selectOption('none');
  await facts(page).getByRole('button', { name: 'Change…', exact: true }).click();
  await asked(page).waitFor();
  const open = await asked(page).locator('.fact-asked-said').allInnerTexts();
  expect(`no wall to say what it lets its program see, got ${JSON.stringify(open)}`, open[0].includes('seeing this device as whoever runs the daemon does: it could read what they can, their keys') && open[1].includes('each conversation begins afresh'));
  await page.keyboard.press('Escape');
  await asked(page).waitFor({ state: 'detached' });
  await page.keyboard.press('Escape');
  await lineOf(page, 'sees').waitFor();
  expect('its wall to be as it was', (await ask('maker')).wall === true);

  // ---- the web, then another project -------------------------------------------------------------------
  await lineOf(page, 'web').click();
  await facts(page).getByLabel('Whether it may use the web unasked').selectOption('yes');
  await facts(page).getByRole('button', { name: 'Change…', exact: true }).click();
  await asked(page).waitFor();
  expect('the web to be said as its brief says it', (await asked(page).locator('.fact-asked-said').first().innerText()) === 'From its next turn its program may use the web unasked: search it and fetch pages.');
  await asked(page).getByRole('button', { name: 'Change it', exact: true }).click();
  await until('maker to use the web', async () => (await ask('maker')).web === true || (await ask('maker')).web);
  await until('the model it was given to stay', async () => (await ask('maker')).model === 'quick' || (await ask('maker')).model);
  await lineOf(page, 'works').click();
  await facts(page).getByLabel('The project it works in').selectOption({ label: 'Cafe' });
  await facts(page).getByRole('button', { name: 'Change…', exact: true }).click();
  await asked(page).waitFor();
  const moved = await asked(page).locator('.fact-asked-said').allInnerTexts();
  expect(`a move to say what becomes of its conversations, got ${JSON.stringify(moved)}`, moved[1] === 'What its program remembers of a conversation is kept with the folder it was held in, so the conversations held in Shop’s folder begin afresh where it works now.');
  await asked(page).getByRole('button', { name: 'Change it', exact: true }).click();
  await until('maker to work on Cafe', async () => (await ask('maker')).project === 'cafe' || (await ask('maker')).project);
  await until('its line to say Cafe', async () => (await lineOf(page, 'works').innerText()) === 'Cafe');

  // ---- to somebody who may not change agents, words only ----------------------------------------------
  const theirs = await opened(['channels', 'board', 'records', 'agents:read']);
  expect('no line to be pressed, the ? beside its approval mode alone', (await facts(theirs).locator('button:not(.about-mark-press)').count()) === 0);
  const said = await facts(theirs).innerText();
  expect(`the lines to be there as words, got ${said}`, said.includes('Stand · Quick') && said.includes('Cafe') && said.includes('may use it'));
  await sound(theirs, 'the lines as words');
  await theirs.screenshot({ path: `${out}/agentfacts-3-words-${scheme}.png` });
  console.log('agentfacts: an agent’s lines changed where they are shown, each asked once; words only to whoever may not');
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/agentfacts-0-failed.png` }).catch(() => {});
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
