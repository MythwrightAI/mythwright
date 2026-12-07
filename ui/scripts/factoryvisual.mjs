// A visual of a page of no project (card 870, A2): made by an agent of the
// factory's, kept as an attachment of the page, and played in the drawer in
// the box any attached page is shown in (`ViewFrame`), by the same protocol
// a project's visual is played by in its own (`LiveFrame`).
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/factoryvisual.mjs [out-dir]
//
// Ada's factory has a project, Learn, whose tutor is the stand-in, and a
// tutor of no project made from the template Visual maker, the stand-in
// too, both answering every turn with the same small page that follows the
// protocol (`simpage.mjs`). A page of Learn and a page of no project each
// say the same words. Simulate on each: the drawer opens at Visual and
// plays what was made at once; Pause, and the scrub bar moved half way,
// are told it and said back the same by both; the frame is the same box in
// both. The page of no project's was made by the factory's tutor, and Made
// again by offers the factory's agents and none of Learn's; it offers no Put
// in page. Its attachment taken away by hand, the drawer says so and Remove
// takes the visual away. At 1280 wide and at a phone's 390. No agent's real
// program is run.
import { execFile, spawn } from 'node:child_process';
import { access, mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { simPage } from './simpage.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'factoryvisual-data');
const home = join(out, 'factoryvisual-home');
const ID = /^id = "(.*)"$/m.exec(await readFile(join(repo, 'brand.toml'), 'utf8'))[1];

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const answer = join(home, 'answer.txt');
await writeFile(answer, `Here is the visual.\n\n\`\`\`html\n${simPage(ID, 'A point moves', 4, [1, 2, 4], true)}\n\`\`\`\n`);

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `visualiser=${standin} swallow says ${answer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });
const BODY = 'A matrix moves every point of the plane at once.\n\nEach column says where one of the unit steps lands.\n';

let failed = null;
let shownLast = null;
const problems = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Learn');
  await cli('agent', 'add', 'tutor', '--adapter', 'visualiser', '--project', 'learn', '--role', 'tutor', '--template', 'helper', '--yes');
  await cli('agent', 'add', 'maker', '--adapter', 'visualiser', '--template', 'visual-maker', '--yes');
  const inLearn = JSON.parse((await cli('page', 'make', 'In Learn', '--body', BODY, '--project', 'learn', '--json')).stdout).id;
  const loose = JSON.parse((await cli('page', 'make', 'Of no project', '--body', BODY, '--json')).stdout).id;
  const visualsOf = async (page) => JSON.parse((await cli('page', 'show', page, '--json')).stdout).page?.data?.visuals ?? [];

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const shown = async (locator, what, timeout = 15000) => {
    await locator.waitFor({ timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  // What a locator says now, without waiting for it to be there.
  const saysNow = async (locator) => ((await locator.count()) > 0 ? ((await locator.first().textContent({ timeout: 1000 }).catch(() => '')) ?? '') : '');
  const until = async (what, ok) => {
    for (let tries = 0; tries < 150; tries++) {
      if (await ok()) return;
      await new Promise((then) => setTimeout(then, 100));
    }
    throw new Error(`expected ${what}`);
  };

  for (const width of [1280, 390]) {
    const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
    // Nothing waits long by itself: what a step waits for it says.
    context.setDefaultTimeout(10000);
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/${encodeURIComponent('In Learn')}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'moves every point' }), 'signed in, at the page In Learn');
    const pane = page.locator('.visual-pane');
    const choose = async (words) => {
      for (let tries = 0; tries < 3; tries++) {
        await page.evaluate((words) => {
          const root = document.querySelector('.topic-post .ProseMirror');
          const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
          for (let text = walk.nextNode(); text; text = walk.nextNode()) {
            const at = text.textContent.indexOf(words);
            if (at < 0) continue;
            root.focus();
            const range = document.createRange();
            range.setStart(text, at);
            range.setEnd(text, at + words.length);
            document.getSelection().removeAllRanges();
            document.getSelection().addRange(range);
            return;
          }
        }, words);
        const now = await page
          .waitForFunction((words) => document.getSelection()?.toString() === words && document.querySelector('.select-bar:not([hidden])') !== null, words, { timeout: 3000 })
          .then(
            () => true,
            () => false,
          );
        if (now) return;
      }
      throw new Error(`expected “${words}” chosen, with the bar over them`);
    };

    /** Simulate on `title`'s words, played: paused, moved half way, and what the drawer says of it and its frame's box. */
    const played = async (title) => {
      await page.goto(`${url}/topic/${encodeURIComponent(title)}`);
      await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'moves every point' }), `the page ${title}`);
      await choose('moves every point');
      await page.locator('.select-bar:not([hidden])').getByRole('button', { name: 'Simulate', exact: true }).click();
      await shown(page.locator('.visual-pane[data-status="made"] .visual-stage iframe'), `${title}'s visual made and playing in a frame of its own`, 30000);
      const said = pane.locator('.sim-said');
      await until(`${title}'s visual playing at once, said ${await saysNow(said)}`, async () => (await saysNow(said)).startsWith('Playing'));
      await pane.getByRole('button', { name: 'Pause', exact: true }).click();
      await pane.getByRole('slider', { name: 'How far through' }).fill('500', { timeout: 5000 });
      const scrub = pane.getByRole('slider', { name: 'How far through' });
      await until(`${title}'s visual paused half way`, async () => (await saysNow(said)) === 'Paused · step 1 of 4 · speed 1×' && (await scrub.inputValue({ timeout: 1000 })) === '500');
      const box = await page.locator('.visual-stage iframe').boundingBox();
      return { said: await said.textContent(), box };
    };

    const learn = await played('In Learn');
    const nowhere = await played('Of no project');
    expect(`the same state said by both, got ${learn.said} and ${nowhere.said}`, learn.said === nowhere.said);
    const near = (a, b) => Math.abs(a - b) <= 1;
    expect(
      `the same box for both, got ${JSON.stringify(learn.box)} and ${JSON.stringify(nowhere.box)}`,
      near(learn.box.x, nowhere.box.x) && near(learn.box.y, nowhere.box.y) && near(learn.box.width, nowhere.box.width) && near(learn.box.height, nowhere.box.height),
    );
    const made = (await visualsOf(loose)).at(-1);
    expect(`the page of no project's visual made by the factory's tutor and kept as an attachment, got ${JSON.stringify(made)}`, made?.made_by === 'maker' && made?.attached && made?.project === '');
    const makers = await pane.locator('.visual-maker option').allTextContents();
    expect(`Made again by offering the factory's agents and none of Learn's, got ${makers}`, makers.includes('maker') && !makers.includes('tutor'));
    expect('no Put in page on a page of no project', (await pane.getByRole('button', { name: 'Put in page', exact: true }).count()) === 0);
    await page.screenshot({ path: `${out}/factoryvisual-${width}.png` });

    // Its attachment taken away by hand: the drawer says so, and Remove takes the visual away.
    await cli('record', 'detach', loose, made.attached);
    await page.reload();
    await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'moves every point' }), 'the page of no project read again');
    await choose('moves every point');
    await page.locator('.select-bar:not([hidden])').getByRole('button', { name: 'Simulate', exact: true }).click();
    await shown(pane.getByText('Its page is no longer attached here: make it again, or remove it.'), 'the drawer saying its page is no longer attached');
    expect('Make again offered', await pane.getByRole('button', { name: 'Make again', exact: true }).isVisible());
    await page.screenshot({ path: `${out}/factoryvisual-${width}-detached.png` });
    await pane.getByRole('button', { name: 'Remove', exact: true }).click();
    await until('the visual taken away', async () => (await visualsOf(loose)).length === 0);
    // And Learn's, so that each width has both made anew, played at once as they are made.
    await cli('page', 'unvisualise', inLearn, 'v1');
    await context.close();
  }
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/factoryvisual-failed.png` }).catch(() => undefined);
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
