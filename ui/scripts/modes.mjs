// An agent's approval mode is its program's own (card 918; the owner, 2026-12-04): `ProgramFields` in
// `views/addagent.tsx`, over what each package says of its program's modes (`agent.modes`).
//
//   DAEMON=../target/debug/factory node scripts/modes.mjs [out-dir]
//
// Two stand-in packages say their programs' modes, each in its own words: Loom's `look`, `tidy` (its default) and
// `anything`; Kiln's `peek` (its default) and `wild`. In the dialog that adds an agent, on Loom the mode is labelled
// "Approval mode, set by Loom" with a ? that says the program enforces it, not the factory, apart from what the agent
// holds and its wall; it offers Loom's three, `tidy` chosen. Chosen `look` and the program changed to Kiln, Kiln's two
// are offered and `peek`, which does as little, is kept; back on Loom, `look`. `tidy`, which Kiln has nothing like,
// becomes `peek` on Kiln, never one that does more. Pictures are `modes-*.png`. The environment variables are those of
// walkthrough.mjs; the stand-ins are never started.
import { execFile, spawn } from 'node:child_process';
import { chmod, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openAdding, pickLine } from './adding.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `modes-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

/** A stand-in package called `name` whose program has these modes, each `[its word, the factory's, what it says, default]`. */
async function standIn(name, title, modes) {
  const dir = join(home, name);
  await mkdir(dir, { recursive: true });
  const program = join(dir, name);
  await writeFile(program, '#!/bin/sh\ncat > /dev/null\nprintf \'{"kind":"end","text":"Done."}\\n\'\n');
  await chmod(program, 0o755);
  const said = modes.map(([word, is, says, usual]) => `    - name: ${word}\n      is: ${is}\n${usual ? '      default: true\n' : ''}      says: '${says}'`).join('\n');
  await writeFile(
    join(dir, 'extension.yaml'),
    `extension: ${name}
title: ${title}
description: A stand-in whose program has approval modes of its own.
agent:
  program: ${program}
  modes:
${said}
  args:
    - ["turn"]
  input: \${ turn.prompt }
  output:
    - when: \${ event.kind == "end" }
      reply: \${ event.text }
`,
  );
  return dir;
}

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const loom = await standIn('loom', 'Loom', [
  ['look', 'read', 'It looks, and changes nothing.', false],
  ['tidy', 'edit', 'It changes files where it works, unasked.', true],
  ['anything', 'full', 'It does anything, unasked.', false],
]);
const kiln = await standIn('kiln', 'Kiln', [
  ['peek', 'read', 'It reads, and changes nothing.', true],
  ['wild', 'full', 'It runs any command, unasked.', false],
]);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('package', 'add', loom);
  await cli('package', 'add', kiln);
  await cli('channel', 'create', 'studio');
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' })).newPage();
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

  const dialog = await openAdding(page);
  await pickLine(dialog, 'An agent run here');
  await dialog.getByLabel('Name', { exact: true }).fill('Maker');
  await dialog.getByLabel('Name', { exact: true }).press('Escape');
  /** The mode's select of the program `title`, its lines' words and the one chosen. */
  const modes = async (title) => {
    const label = dialog.locator('label.program-mode', { hasText: `Approval mode, set by ${title}` });
    await label.waitFor();
    const select = label.locator('select');
    const lines = await select.evaluate((one) => [...one.options].map((option) => option.textContent.split(':')[0]));
    const chosen = await select.evaluate((one) => one.selectedOptions[0]?.textContent.split(':')[0] ?? null);
    return { select, lines, chosen };
  };

  // ---- Loom: its own three, labelled as its own, `tidy` its default
  await dialog.getByLabel('Runs on').selectOption('loom');
  let now = await modes('Loom');
  expect(`Loom's three modes, tidy chosen, got ${JSON.stringify(now)}`, JSON.stringify(now.lines) === JSON.stringify(['look', 'tidy', 'anything']) && now.chosen === 'tidy');
  // The ? says which enforces what.
  const mark = dialog.locator('label.program-mode .about-mark-press');
  await mark.click();
  const about = await dialog.locator('label.program-mode .about-mark-said').innerText();
  expect(`the ? to say Loom enforces it and not the factory, apart from what it holds and its wall, got ${JSON.stringify(about)}`, /Loom enforces, not the factory/.test(about) && /what the agent holds/.test(about) && /its wall/.test(about) && /which the daemon enforces/.test(about) && /which the system enforces/.test(about));
  const [note, box] = [await dialog.locator('label.program-mode .about-mark-said').boundingBox(), await dialog.boundingBox()];
  expect(`the ?'s words inside the dialog, got ${JSON.stringify({ note, box })}`, note.x >= box.x && note.x + note.width <= box.x + box.width + 0.5);
  await page.screenshot({ path: `${out}/modes-1-loom.png` });
  await mark.click();

  // ---- `look`, then Kiln: its two, and `peek`, which does as little, kept; back on Loom, `look`
  await now.select.selectOption({ label: 'look: It looks, and changes nothing.' });
  await dialog.getByLabel('Runs on').selectOption('kiln');
  now = await modes('Kiln');
  expect(`Kiln's two modes, peek kept, got ${JSON.stringify(now)}`, JSON.stringify(now.lines) === JSON.stringify(['peek', 'wild']) && now.chosen === 'peek');
  await page.screenshot({ path: `${out}/modes-2-kiln.png` });
  await dialog.getByLabel('Runs on').selectOption('loom');
  now = await modes('Loom');
  expect(`look kept back on Loom, got ${now.chosen}`, now.chosen === 'look');

  // ---- `tidy`, which Kiln has nothing like: the nearest that does no more, never one that does more
  await now.select.selectOption({ label: 'tidy: It changes files where it works, unasked.' });
  await dialog.getByLabel('Runs on').selectOption('kiln');
  now = await modes('Kiln');
  expect(`peek on Kiln for tidy, got ${now.chosen}`, now.chosen === 'peek');

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`an agent's approval mode labelled as its program's own, with its ?, its program's modes offered and the nearest kept as the program changes; pictures are in ${out}`);
