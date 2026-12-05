// A page's writer names the passages a moving picture would help most as
// it writes, and each is made a visual marked beside its words
// (`topics::picked`, `std/visualise`'s `pick`, `write/visualmarks.ts`).
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/visualpicks.mjs [out-dir]
//
// Ada's factory has two projects: Learn, whose pages are given visuals as
// they are written (as every project's are unless it says not), and Quiet,
// which says not. Each has a writer, a stand-in that writes the page it is
// asked to in a channel with the factory's own command, as an agent does,
// and, asked to name passages of it, names two; Learn has a tutor, the
// stand-in that answers every turn with a small page. Quiet's writer writes
// its page first, then Learn's. Learn's page has both passages made visuals,
// each with a play mark beside its words in the page, which pressed opens
// the drawer's Visual at it, saying what it shows; Quiet's page has none.
// The drawer's Visual sets how many a page is given at most, and turns it
// off, as `mw page visuals` reads it. In dark and in light, and at a
// phone's width.
//
// And it is a project setting (card 688), Visuals picked as a page is
// written: found by the palette on Learn's page, where it is set to one at
// most, which `mw page visuals`, `mw settings show learn pages` and the
// file `mw settings export` writes all say, with the line that asking at
// will is never limited; opened as the table it is a row of; found by
// Search everything as `visuals`. Learn's writer then writes a page and
// one of the two passages it names is made a visual; turned off, the next
// page it writes is given none, and Visualise on the bar over its words
// still makes one. No agent's real program is run.
import { execFile, spawn } from 'node:child_process';
import { access, chmod, mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { simPage } from './simpage.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'visualpicks-data');
const home = join(out, 'visualpicks-home');
const ID = /^id = "(.*)"$/m.exec(await readFile(join(repo, 'brand.toml'), 'utf8'))[1];

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

const ARTICLE = [
  '## Queues',
  '',
  'A queue grows whenever requests come faster than they are served.',
  '',
  'Nothing else is said here.',
  '',
  '## Fan-out',
  '',
  'One request asks forty shards and waits for the slowest of them.',
  '',
].join('\n');
const PICKS = [
  'PASSAGE: A queue grows whenever requests come faster than they are served.',
  'SHOWS: Requests pile up as they come faster than they leave, and drain as they slow.',
  '',
  'PASSAGE: One request asks forty shards and waits for the slowest of them.',
  'SHOWS: Forty answers come back at their own pace, and the request waits for the last.',
].join('\n');
const answer = join(home, 'answer.txt');
await writeFile(answer, `Here it is.\n\n\`\`\`html\n${simPage(ID, 'A queue grows', 3, [1, 2, 4], true)}\n\`\`\`\n`);
await writeFile(join(home, 'article.md'), ARTICLE);
await writeFile(join(home, 'picks.txt'), `${PICKS}\n`);
// The writer: writes the page it is asked to last (what was said before in the channel is in what it is asked) with
// the factory's command, as itself, and names two passages where it is asked to name some.
const writer = join(home, 'writer.sh');
await writeFile(
  writer,
  `#!/bin/sh
prompt=$(cat)
case "$prompt" in
  *PASSAGE:*) cat '${join(home, 'picks.txt')}' ;;
  *'Write the page '*)
    title=$(printf '%s\\n' "$prompt" | sed -n 's/.*Write the page "\\([^"]*\\)" in \\([a-z]*\\)\\..*/\\1/p' | tail -n 1)
    project=$(printf '%s\\n' "$prompt" | sed -n 's/.*Write the page "\\([^"]*\\)" in \\([a-z]*\\)\\..*/\\2/p' | tail -n 1)
    '${binary}' page make "$title" --body "$(cat '${join(home, 'article.md')}')" --project "$project" >/dev/null && echo "I wrote $title."
    ;;
  *) echo 'Nothing to do.' ;;
esac
`,
);
await chmod(writer, 0o755);

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `visualiser=${standin} swallow says ${answer}`, '--command', `writes=${writer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
const until = async (what, ok) => {
  for (let tries = 0; tries < 300; tries++) {
    if (await ok()) return;
    await new Promise((then) => setTimeout(then, 100));
  }
  throw new Error(`expected ${what}`);
};
const visualsOf = async (title) => {
  const shown = await cli('page', 'show', title, '--json').catch(() => null);
  if (!shown) return null;
  return (JSON.parse(shown.stdout).page?.data?.visuals ?? []).map((one) => (typeof one === 'string' ? JSON.parse(one) : one));
};

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  for (const name of ['Learn', 'Quiet']) await cli('project', 'create', '--bare', name);
  await cli('agent', 'add', 'tutor', '--adapter', 'visualiser', '--project', 'learn', '--role', 'tutor', '--template', 'helper', '--yes');
  await cli('agent', 'add', 'writer', '--adapter', 'writes', '--project', 'learn', '--template', 'helper', '--yes');
  await cli('agent', 'add', 'scribe', '--adapter', 'writes', '--project', 'quiet', '--template', 'helper', '--yes');
  await cli('page', 'visuals', 'quiet', 'off');
  expect('Learn giving its pages visuals as they are written, as a project does unless it says not', (await cli('page', 'visuals', 'learn')).stdout.includes('up to 3'));
  // The factory's topics are set up by whoever manages it, with its first page.
  await cli('page', 'make', '--discussion', 'Notes', '--body', 'First.', '--project', 'learn');
  await cli('channel', 'create', 'writing');
  for (const agent of ['writer', 'scribe']) await cli('channel', 'add', 'writing', agent);

  // Quiet's page first, then Learn's.
  await cli('post', 'writing', '@scribe Write the page "Quiet queues" in quiet.');
  await until('the page of Quiet written by its writer', async () => (await visualsOf('Quiet queues')) !== null);
  await cli('post', 'writing', '@writer Write the page "Queues and fan-outs" in learn.');
  await until('both passages its writer named made into visuals', async () => {
    const now = (await visualsOf('Queues and fan-outs')) ?? [];
    return now.length === 2 && now.every((one) => one.status === 'made');
  });
  const made = await visualsOf('Queues and fan-outs');
  expect(`each of the words named, saying what it shows, got ${JSON.stringify(made)}`, made[0].on?.quote === 'A queue grows whenever requests come faster than they are served.' && made[1].heading === 'Fan-out' && made[1].shows.startsWith('Forty answers'));
  expect('none for the page of the project that says not', (await visualsOf('Quiet queues')).length === 0);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const shown = async (locator, what, timeout = 15000) => {
    await locator.waitFor({ timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  for (const [scheme, width] of [
    ['dark', 1440],
    ['light', 1440],
    ['dark', 390],
  ]) {
    const look = `${scheme}${width < 600 ? '-phone' : ''}`;
    const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: scheme });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/${encodeURIComponent('Queues and fan-outs')}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    const writerBox = page.locator('.topic-post .ProseMirror');
    await shown(writerBox.locator('p', { hasText: 'A queue grows' }), 'the article, written in place');
    const marks = writerBox.locator('.visual-mark');
    await shown(marks.nth(1), 'a play mark beside each passage made a visual');
    expect('two marks, one a passage', (await marks.count()) === 2);
    // Each mark stands at the end of its passage, on its line.
    const placed = await page.evaluate(() =>
      [...document.querySelectorAll('.topic-post .ProseMirror .visual-mark')].map((mark) => mark.closest('p')?.textContent ?? ''),
    );
    expect(`each mark in the paragraph of its words, got ${JSON.stringify(placed)}`, placed[0].startsWith('A queue grows') && placed[1].startsWith('One request asks'));
    await page.screenshot({ path: `${out}/visualpicks-${look}-marked.png` });
    await marks.nth(1).click();
    const pane = page.locator('.visual-pane[data-visual="v2"]');
    await shown(pane.locator('.visual-stage[data-sim="sim"]'), 'the drawer at the visual of the mark pressed, playing');
    await shown(pane.locator('.visual-shows', { hasText: 'Forty answers come back' }), 'what it shows, as its writer said it');
    await shown(drawerAtRest(page), 'the drawer at rest');
    const wrong = await pageCrowded(page, '.topic-page');
    expect(`nothing of the page over anything else: ${wrong.join('; ')}`, wrong.length === 0);
    await page.screenshot({ path: `${out}/visualpicks-${look}-opened.png` });

    // Set in the drawer: how many at most, and off, as the command line reads it; and on again for the next pass.
    if (scheme === 'dark' && width > 600) {
      const most = page.getByRole('spinbutton', { name: 'How many at most a page' });
      await most.fill('2');
      await most.press('Tab');
      await until('the most set to 2', async () => (await cli('page', 'visuals', 'learn')).stdout.includes('up to 2'));
      const on = page.getByRole('checkbox', { name: 'Visuals picked as a page is written', exact: true });
      await shown(page.locator('.visual-written .visual-never', { hasText: 'Asking for a visual at will is never limited' }), 'the line beneath it: asking for one is never limited');
      await on.uncheck();
      await until('turned off', async () => (await cli('page', 'visuals', 'learn')).stdout.includes(': off.'));
      await shown(page.locator('.visual-written input[type="number"]:disabled'), 'how many at most put away while it is off');
      await on.check();
      await until('turned on again', async () => (await cli('page', 'visuals', 'learn')).stdout.includes('up to 2'));
    }
    await context.close();
  }
  // ---- a project setting: found by the palette, mirrored in the settings file, read as a writer writes ----------------
  {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/learn`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    // The palette, on Learn's page: the setting by its name.
    await page.keyboard.press('Control+Shift+KeyP');
    const command = page.getByRole('combobox', { name: 'Command', exact: true });
    await command.fill('visuals');
    await shown(page.locator('[data-command="visuals.picked"][aria-selected="true"]', { hasText: 'Visuals picked as a page is written' }), 'the setting found in the palette by `visuals`');
    await command.press('Enter');
    const setting = page.getByRole('group', { name: 'Visuals picked as a page is written', exact: true });
    await shown(setting, 'the setting in the drawer, for the project in front');
    await shown(setting.locator('.visual-never', { hasText: 'never limited' }), 'the line beneath it: asking for one is never limited');
    const most = setting.getByRole('spinbutton', { name: 'How many at most a page' });
    await most.fill('1');
    await most.press('Tab');
    await until('the most set to 1 as the command line reads it', async () => (await cli('page', 'visuals', 'learn')).stdout.includes('on, up to 1 a page'));
    // As `mw settings` says it, and as its file in Learn's folder says it once asked for.
    const said = (await cli('settings', 'show', 'learn', 'pages')).stdout;
    expect(`the setting in \`mw settings show learn pages\`, got ${said}`, said.includes('[[page-visuals]]') && said.includes('title = "Visuals picked as a page is written"\nmost = 1\non = true') && said.includes('never limited'));
    await cli('settings', 'export', 'learn', 'pages');
    const learn = JSON.parse((await cli('project', 'list', '--json')).stdout).projects.find((one) => one.id === 'learn');
    const file = await readFile(join(learn?.path ?? join(data, 'projects', 'learn'), ID, 'pages', 'learn.toml'), 'utf8');
    expect(`the TOML file saying it, got ${file}`, file === said);
    await page.screenshot({ path: `${out}/visualpicks-setting.png` });
    // The table it is a row of, opened from it.
    await setting.locator('xpath=..').getByRole('button', { name: "Open it as a table of Learn's settings", exact: true }).click();
    await shown(page.locator('.drawer').getByText('Visuals picked as a page is written').first(), 'the table of the setting, its row');
    await page.keyboard.press('Escape');
    // Search everything finds it by `visuals`.
    await page.keyboard.press('Control+KeyK');
    await page.getByRole('textbox', { name: 'Search', exact: true }).fill('visuals picked');
    await shown(page.getByRole('option', { name: /Visuals picked as a page is written/ }).first(), 'the setting found by Search everything');
    await page.keyboard.press('Escape');

    // A page its writer writes is given as many as the setting says: one of the two it names.
    const finished = async (title) => {
      const id = JSON.parse((await cli('page', 'show', title, '--json')).stdout).page.id;
      const ended = (await cli('events', '--topics', 'instance.finished', '--limit', '200', '--json')).stdout;
      return ended.split('\n').filter(Boolean).some((line) => JSON.parse(line).data?.key === `pick-${id}`);
    };
    await cli('post', 'writing', '@writer Write the page "Shards" in learn.');
    await until('the passages of Shards named, and the asking ended', async () => (await visualsOf('Shards')) !== null && (await finished('Shards')));
    await until('one visual of Shards made', async () => ((await visualsOf('Shards')) ?? []).some((one) => one.status === 'made'));
    expect(`one visual of the two passages named, got ${JSON.stringify(await visualsOf('Shards'))}`, (await visualsOf('Shards')).length === 1);

    // Off: the next page is given none, and Simulate on the bar over its words still makes one.
    await page.keyboard.press('Control+Shift+KeyP');
    await command.fill('visuals picked');
    await shown(page.locator('[data-command="visuals.picked"][aria-selected="true"]'), 'the setting first in the palette');
    await command.press('Enter');
    await setting.getByRole('checkbox', { name: 'Visuals picked as a page is written', exact: true }).uncheck();
    await until('turned off', async () => (await cli('page', 'visuals', 'learn')).stdout.includes(': off.'));
    await cli('post', 'writing', '@writer Write the page "Replicas" in learn.');
    await until('Replicas written', async () => (await visualsOf('Replicas')) !== null);
    await page.goto(`${url}/topic/${encodeURIComponent('Replicas')}`);
    const words = page.locator('.topic-post .ProseMirror p', { hasText: 'A queue grows' });
    await shown(words, 'Replicas written in place');
    await words.evaluate((paragraph) => {
      const text = paragraph.firstChild;
      paragraph.closest('.ProseMirror').focus();
      const range = document.createRange();
      range.setStart(text, 0);
      range.setEnd(text, 'A queue grows'.length);
      document.getSelection().removeAllRanges();
      document.getSelection().addRange(range);
    });
    const bar = page.locator('.select-bar:not([hidden])');
    await bar.getByRole('button', { name: 'Simulate', exact: true }).click();
    await until('the visual asked for at will made', async () => ((await visualsOf('Replicas')) ?? []).some((one) => one.status === 'made'));
    expect(`only the visual asked for at will, got ${JSON.stringify(await visualsOf('Replicas'))}`, (await visualsOf('Replicas')).length === 1 && !(await finished('Replicas')));
    await context.close();
  }
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  if (process.env.DEBUG) {
    console.error((await cli('read', 'writing').catch((e) => e)).stdout);
    console.error((await cli('events', '--limit', '30').catch((e) => e)).stdout);
  }
  await shownLast?.screenshot({ path: `${out}/visualpicks-failed.png` }).catch(() => undefined);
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
