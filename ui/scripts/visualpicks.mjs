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
// off, as `mw topic visuals` reads it. In dark and in light, and at a
// phone's width. No agent's real program is run.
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
    '${binary}' topic make "$title" --body "$(cat '${join(home, 'article.md')}')" --project "$project" >/dev/null && echo "I wrote $title."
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
  const shown = await cli('topic', 'show', title, '--json').catch(() => null);
  if (!shown) return null;
  return (JSON.parse(shown.stdout).topic?.data?.visuals ?? []).map((one) => (typeof one === 'string' ? JSON.parse(one) : one));
};

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  for (const name of ['Learn', 'Quiet']) await cli('project', 'create', '--bare', name);
  await cli('agent', 'add', 'tutor', '--adapter', 'visualiser', '--project', 'learn', '--role', 'tutor');
  await cli('agent', 'add', 'writer', '--adapter', 'writes', '--project', 'learn');
  await cli('agent', 'add', 'scribe', '--adapter', 'writes', '--project', 'quiet');
  await cli('topic', 'visuals', 'quiet', 'off');
  expect('Learn giving its pages visuals as they are written, as a project does unless it says not', (await cli('topic', 'visuals', 'learn')).stdout.includes('up to 3'));
  // The factory's topics are set up by whoever manages it, with its first page.
  await cli('topic', 'make', 'Notes', '--body', 'First.', '--project', 'learn');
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
      await until('the most set to 2', async () => (await cli('topic', 'visuals', 'learn')).stdout.includes('up to 2'));
      const on = page.getByRole('checkbox', { name: "Visuals as this project's pages are written" });
      await on.uncheck();
      await until('turned off', async () => (await cli('topic', 'visuals', 'learn')).stdout.includes('no visuals'));
      await shown(page.locator('.visual-written input[type="number"]:disabled'), 'how many at most put away while it is off');
      await on.check();
      await until('turned on again', async () => (await cli('topic', 'visuals', 'learn')).stdout.includes('up to 2'));
    }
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
