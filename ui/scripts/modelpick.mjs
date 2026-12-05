// Choosing an agent's model (`ModelPicker` in `views/addagent.tsx`, over
// `choices` in `src/models.ts`).
//
//   DAEMON=../target/debug/factory node scripts/modelpick.mjs [out-dir]
//
// A stand-in package lists its models as a program's own picker does: its
// usual one by a word of its own ("Default (recommended)") that names one
// of the list (Otter 5.5), then the rest. Held here:
//
// - an agent added with the dialog's model left as it opened is given the
//   model its first line names, by that model's id (`otter-5-5`): what is
//   shown is what runs;
// - its setup in the drawer shows that line chosen again, and an agent
//   given no model shows Default, the line that names none, last;
// - a list longer than five shows its first five as the program lists
//   them, See more and Another model; See more shows the rest in place,
//   what was chosen staying chosen; one chosen further down is kept in
//   sight beside the five (card 830);
//
// The environment variables are those of walkthrough.mjs; the stand-in is
// a few lines of shell, and no agent's real program is started.
import { execFile, spawn } from 'node:child_process';
import { chmod, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openAdding, pickLine } from './adding.mjs';
import { openMenu } from './agentmenu.mjs';
import { agentsPage } from './apart.mjs';
import { DRAWER_AT_REST } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'modelpick-data');
const home = join(out, 'modelpick-home');
const scheme = process.env.SCHEME ?? 'dark';

/** What the stand-in lists, as its program would: its usual one first, by a word of its own naming Otter 5.5. */
const MODELS = [
  { id: 'default', label: 'Default (recommended)', note: 'Otter 5.5 · for most things', default: true },
  { id: 'otter-5-5', label: 'Otter 5.5', note: 'For most things' },
  { id: 'quick', label: 'Quick', note: 'For quick answers' },
  { id: 'heron-3', label: 'Heron 3', note: 'For long work' },
  { id: 'heron-2', label: 'Heron 2', note: 'The one before' },
  { id: 'otter-5', label: 'Otter 5', note: 'The one before' },
  { id: 'otter-4-5', label: 'Otter 4.5', note: 'Older' },
  { id: 'otter-4', label: 'Otter 4', note: 'Older' },
  { id: 'old', label: 'Old', note: 'The oldest' },
];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(join(home, 'stand'), { recursive: true });
const program = join(home, 'stand', 'stand');
await writeFile(
  program,
  `#!/bin/sh
if [ "$1" = models ]; then printf '%s\\n' '${JSON.stringify({ models: MODELS })}'; exit 0; fi
cat > /dev/null
printf '{"kind":"end","text":"Done."}\\n'
`,
);
await chmod(program, 0o755);
await writeFile(
  join(home, 'stand', 'extension.yaml'),
  `extension: stand
title: Stand
description: A stand-in that lists models as a program's own picker does.
agent:
  program: ${program}
  args:
    - ["turn"]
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
  await cli('channel', 'create', 'studio');
  // One given no model, as agents made before were.
  await cli('agent', 'add', 'plain', '--adapter', 'stand', '--channel', 'studio', '--template', 'helper', '--yes');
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
  page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme })).newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  const rail = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfoldChannels(page);
  await page.locator('.nav').getByText('studio', { exact: true }).click();
  await page.getByRole('heading', { name: '# studio' }).waitFor();

  const slotOf = async (name) =>
    (await page.evaluate(async () => (await fetch('/api/agents', { headers: { 'x-page-key': localStorage.getItem('page-key') ?? '' } })).json())).agents.find((one) => one.name === name);
  /** The model select of a form, once its list is read, and the words of each of its lines. */
  const modelSelect = async (within) => {
    const select = within.locator('label', { hasText: /^Model/ }).locator('select');
    await page.waitForFunction((root) => [...root.querySelectorAll('select')].some((one) => [...one.options].some((option) => option.textContent === 'Quick')), await within.elementHandle());
    return select;
  };
  const chosenLine = (select) => select.evaluate((one) => one.selectedOptions[0]?.textContent ?? null);

  // ---- added with the model as the dialog opened: the model its first line names ----------------
  const dialog = await openAdding(page);
  // What is added is picked first, then filled (card 829).
  await pickLine(dialog, 'An agent run here');
  await dialog.getByLabel('Name', { exact: true }).fill('Maker');
  await dialog.getByLabel('Name', { exact: true }).press('Escape');
  await dialog.getByLabel('Runs on').selectOption('stand');
  let select = await modelSelect(dialog);
  const FIVE = ['Otter 5.5 (recommended)', 'Quick', 'Heron 3', 'Heron 2', 'Otter 5'];
  const WHOLE = [...FIVE, 'Otter 4.5', 'Otter 4', 'Old', 'Default', 'Another model'];
  const linesOf = (select) => select.locator('option').allTextContents();
  await until('the first line to be chosen as the list is read', async () => (await chosenLine(select)) === 'Otter 5.5 (recommended)' || (await chosenLine(select)));
  let lines = await linesOf(select);
  expect(`the usual one and the model it names to be one line, first, then four more as listed, See more and Another model, got ${lines}`, lines.join('|') === [...FIVE, 'See more', 'Another model'].join('|'));
  expect('its note to be said under it', (await dialog.locator('label', { hasText: /^Model/ }).locator('.muted').innerText()) === 'For most things');
  await page.screenshot({ path: `${out}/modelpick-1-first-line-${scheme}.png` });
  // See more: the rest in place, the line chosen staying chosen and nothing saved by it.
  await select.selectOption({ label: 'See more' });
  await until('the rest to be shown', async () => (await linesOf(select)).join('|') === WHOLE.join('|') || (await linesOf(select)).join('|'));
  expect(`the line chosen before to stay chosen, got ${await chosenLine(select)}`, (await chosenLine(select)) === 'Otter 5.5 (recommended)');
  await page.screenshot({ path: `${out}/modelpick-3-see-more-${scheme}.png` });
  await dialog.getByRole('button', { name: 'Add agent', exact: true }).click();
  await dialog.waitFor({ state: 'detached' });
  await until('maker to be given the model its line named, by its id', async () => (await slotOf('maker'))?.model === 'otter-5-5' || (await slotOf('maker'))?.model);

  // ---- its setup shows that line chosen again; one given no model, Default --------------------------
  await agentsPage(page, out);
  const setup = async (name) => {
    await openMenu(page, name);
    await page.getByRole('menuitem', { name: 'Edit…', exact: true }).click();
    const drawer = page.locator(DRAWER_AT_REST);
    await drawer.locator('.agent-setup[data-setup="hand"]').waitFor();
    return drawer;
  };
  let drawer = await setup('maker');
  select = await modelSelect(drawer);
  expect(`maker's setup to show the line it was given chosen, got ${await chosenLine(select)}`, (await chosenLine(select)) === 'Otter 5.5 (recommended)');
  expect('nothing to be changed by showing it', await drawer.getByRole('button', { name: 'Save', exact: true }).isDisabled());
  // Put on another program and back, it is back on the model it was given, and nothing is changed.
  await drawer.getByLabel('Runs on').selectOption('builtin');
  await until('no model to be asked of the built-in assistant', async () => (await drawer.locator('label', { hasText: /^Model/ }).count()) === 0);
  await drawer.getByLabel('Runs on').selectOption('stand');
  select = await modelSelect(drawer);
  await until('the model it was given to be chosen again', async () => (await chosenLine(select)) === 'Otter 5.5 (recommended)' || (await chosenLine(select)));
  expect('nothing to be changed by going and coming back', await drawer.getByRole('button', { name: 'Save', exact: true }).isDisabled());
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });
  drawer = await setup('plain');
  select = await modelSelect(drawer);
  expect(`plain, given no model, to show Default chosen, got ${await chosenLine(select)}`, (await chosenLine(select)) === 'Default');
  lines = await linesOf(select);
  expect(`Default, chosen and further down, to be kept in sight beside the five, got ${lines}`, lines.join('|') === [...FIVE, 'Default', 'See more', 'Another model'].join('|'));
  expect('nothing to be changed by showing it', await drawer.getByRole('button', { name: 'Save', exact: true }).isDisabled());
  await page.screenshot({ path: `${out}/modelpick-2-given-none-${scheme}.png` });
  // One chosen from the rest, saved: shown again beside the five.
  await select.selectOption({ label: 'See more' });
  await until('the rest to be shown in the setup', async () => (await linesOf(select)).includes('Otter 4') || (await linesOf(select)).join('|'));
  await select.selectOption({ label: 'Otter 4' });
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await until('plain to be given Otter 4', async () => (await slotOf('plain'))?.model === 'otter-4' || (await slotOf('plain'))?.model);
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });
  drawer = await setup('plain');
  select = await modelSelect(drawer);
  lines = await linesOf(select);
  expect(`Otter 4, chosen, to be kept in sight beside the five, got ${lines}`, lines.join('|') === [...FIVE, 'Otter 4', 'See more', 'Another model'].join('|') && (await chosenLine(select)) === 'Otter 4');
  console.log('modelpick: the first line names the model it shows and saves it; one given none shows Default; five, then See more');
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/modelpick-0-failed.png` }).catch(() => {});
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
