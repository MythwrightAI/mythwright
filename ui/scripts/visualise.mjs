// Visualise: an agent makes a moving picture of a passage of a page, shown
// in the drawer as a motion graphic.
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/visualise.mjs [out-dir]
//
// Ada owns the factory and makes a project (Learn) whose tutor is the
// stand-in (`cli-standin`, answering every turn with a small fixed page of
// HTML in a block of code), and an article in it. Words chosen have
// Visualise on the bar over them, saying what it costs; pressed, the drawer
// opens at Visual, says what is being made and by whom, and then plays it at once:
// the visual in a frame of its own, which pauses and plays again as the
// drawer's buttons are pressed and says where it is to the scrub bar; the strip says what it is
// of, who made it and what it cost. The same words chosen again open it and
// ask nothing more. Put in page writes a line under the passage that the
// page draws running. Ask for changes makes it again with what was asked.
// A heading's menu asks for a simulation of its section, and then offers
// See it in action, which opens it. Remove takes one away. No agent's real
// program is run. The environment variables are those of walkthrough.mjs
// (`SCHEME`, `LOOK` among them).
import { execFile, spawn } from 'node:child_process';
import { access, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'visualise-data');
const home = join(out, 'visualise-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

// The stand-in tutor's answer to every turn: a small motion graphic that plays, pauses and goes where it is told, and
// says where it is.
const VISUAL = `<!doctype html><meta charset="utf-8"><title>A point moves</title>
<style>body{margin:0;font:14px sans-serif;background:#16181d;color:#e8e8e8}@media (prefers-color-scheme: light){body{background:#fff;color:#111}}
#dot{position:absolute;top:45%;width:22px;height:22px;border-radius:50%;background:#e8853d}#said{margin:12px}</style>
<p id="said">A point moves across the plane.</p><div id="dot"></div>
<script>
let at = 0, playing = false;
const dot = document.getElementById('dot');
const draw = () => { dot.style.left = (8 + at * 80) + '%'; parent.postMessage({ visual: 'time', at, playing }, '*'); };
setInterval(() => { if (!playing) return; at = Math.min(1, at + 0.01); if (at >= 1) playing = false; draw(); }, 50);
addEventListener('message', (event) => {
  const said = event.data || {};
  if (said.visual === 'play') playing = true;
  if (said.visual === 'pause') playing = false;
  if (said.visual === 'seek') at = Math.max(0, Math.min(1, Number(said.at) || 0));
  draw();
});
draw();
</script>`;
const answer = join(home, 'answer.txt');
await writeFile(answer, `Here is the visual.\n\n\`\`\`html\n${VISUAL}\n\`\`\`\n`);

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `visualiser=${standin} swallow says ${answer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const ARTICLE = [
  'A matrix moves every point of the plane at once.',
  '',
  'Each column says where one of the unit steps lands.',
  '',
  '## How the ideas connect',
  '',
  'Rotating, stretching and shearing are each one matrix, and doing two is multiplying them.',
  '',
].join('\n');

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Learn');
  // A simulation here is its agent's to make in one turn (std/visualise), as under its mode agent (card 1424).
  await cli('project', 'mode', 'learn', 'agent');
  await cli('agent', 'add', 'tutor', '--adapter', 'visualiser', '--project', 'learn', '--role', 'tutor', '--template', 'helper', '--yes');
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'Linear maps', '--body', ARTICLE, '--project', 'learn', '--json')).stdout).id;
  const visualsNow = async () => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page?.data?.visuals ?? [];
  const bodyNow = async () => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page?.data?.body ?? '';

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
  const shown = async (locator, what, timeout = 15000) => {
    await locator.waitFor({ timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const gone = async (locator, what) => {
    await locator.waitFor({ state: 'detached', timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const until = async (what, ok) => {
    for (let tries = 0; tries < 150; tries++) {
      if (await ok()) return;
      await new Promise((then) => setTimeout(then, 100));
    }
    throw new Error(`expected ${what}`);
  };

  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/topic/${encodeURIComponent('Linear maps')}`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const writer = page.locator('.topic-post .ProseMirror');
  await shown(writer.locator('p', { hasText: 'moves every point' }), 'the article, written in place');
  const bar = page.locator('.select-bar:not([hidden])');
  const pane = page.locator('.visual-pane');

  /** Chooses `words` in the article, and waits until they are chosen with the bar over them. */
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

  // ── Simulate on the bar: the drawer at Visual, what is made and by whom, then it plays ──
  await choose('moves every point');
  const visualise = bar.getByRole('button', { name: 'Simulate', exact: true });
  expect('Simulate on the bar over words of an article', await visualise.isVisible());
  expect('what it costs said on its tip', ((await visualise.getAttribute('title')) ?? '').includes('one agent turn'));
  await visualise.click();
  await shown(pane, "the drawer open at Visual");
  expect('the Visual tab chosen', (await page.locator('.topic-drawer[data-pane="visual"]').count()) === 1);
  await shown(page.locator('.visual-pane[data-status="made"] .visual-stage iframe'), 'the visual made and playing in a frame of its own', 30000);
  const frame = page.frameLocator('.visual-stage iframe');
  await shown(frame.locator('#said', { hasText: 'A point moves' }), 'the visual drawn in its frame');
  const strip = pane.locator('.visual-strip');
  expect(`the strip saying what it is of and who made it, got ${await strip.textContent()}`, (await strip.textContent()).includes('moves every point') && (await strip.textContent()).includes('tutor'));
  const scrub = pane.getByRole('slider', { name: 'How far through' });
  // Watched as it was made, it plays at once: the scrub bar follows it, and Pause and Play are the drawer's.
  await until('the scrub bar to follow it as it plays at once', async () => Number(await scrub.inputValue()) > 50);
  await pane.getByRole('button', { name: 'Pause', exact: true }).click();
  await shown(pane.getByRole('button', { name: 'Play', exact: true }), 'Play again once paused');
  const paused = Number(await scrub.inputValue());
  await pane.getByRole('button', { name: 'Play', exact: true }).click();
  await until('it playing again from where it was paused', async () => Number(await scrub.inputValue()) > paused);
  await pane.getByRole('button', { name: 'Pause', exact: true }).click();
  const wrong = await pageCrowded(page, '.topic-page');
  expect(`nothing of the page over anything else: ${wrong.join('; ')}`, wrong.length === 0);
  await page.screenshot({ path: `${out}/visualise-01-playing${looked}.png` });
  const made = await visualsNow();
  expect(`one visual kept with the page, made by the tutor: ${JSON.stringify(made)}`, made.length === 1 && made[0].status === 'made' && made[0].file === 'visuals/linear-maps-1.html');

  // ── The same words again open it, and ask nothing more ──────────────────
  // Chosen anew: the bar put away from words stays away until something else is chosen.
  await choose('Each column');
  await choose('moves every point');
  await bar.getByRole('button', { name: 'Simulate', exact: true }).click();
  await shown(page.locator('.visual-pane[data-visual="v1"]'), 'the visual made for the same words, opened again');
  expect('nothing asked again', (await visualsNow()).length === 1);

  // ── Put in page: a line under the passage that the page draws running ──
  await pane.getByRole('button', { name: 'Put in page', exact: true }).click();
  await until('the line that draws it under its passage saved in the page', async () => (await bodyNow()).includes('](/learn/repo/visuals/linear-maps-1.html)'));
  const body = await bodyNow();
  expect(`the line under the passage, got ${JSON.stringify(body)}`, body.indexOf('visuals/linear-maps-1.html') > body.indexOf('moves every point') && body.indexOf('visuals/linear-maps-1.html') < body.indexOf('Each column'));

  // ── Ask for changes: made again with what was asked ─────────────────────
  await pane.getByRole('button', { name: 'Ask for changes', exact: true }).click();
  await pane.getByRole('textbox', { name: 'What to change' }).fill('Slower, please.');
  await pane.getByRole('button', { name: 'Ask', exact: true }).click();
  await until('it asked for again with the changes, and made again', async () => {
    const now = await visualsNow();
    return now.length === 1 && now[0].asked === 'Slower, please.' && now[0].status === 'made';
  });
  await shown(page.locator('.visual-pane[data-status="made"] .visual-stage iframe'), 'made again, playing');

  // ── A heading's menu: a simulation of its section, then See it in action ──
  const heading = writer.locator('h2', { hasText: 'How the ideas connect' });
  const menu = page.getByRole('menu', { name: 'Block' });
  // The heading's menu, opened with the cursor in it by Ctrl and / (as its grip opens it).
  const openMenu = async () => {
    await heading.scrollIntoViewIfNeeded();
    // Its words chosen, as the editor has them (the bar over them is drawn from its own selection), so that the menu
    // opened is the heading's.
    await choose('ideas connect');
    await page.keyboard.press('Control+/');
    await shown(menu, "the heading's menu");
    await shown(menu.getByRole('menuitem', { name: 'Ask for a simulation' }), "Ask for a simulation in a heading's menu");
  };
  const fromMenu = async (item) => {
    await openMenu();
    await menu.getByRole('menuitem', { name: item }).click();
  };
  await openMenu();
  expect('no See it in action where nothing is known for it', (await menu.getByRole('menuitem', { name: 'See it in action' }).count()) === 0);
  await page.keyboard.press('Escape');
  await fromMenu('Ask for a simulation');
  await until('a simulation of the section made', async () => {
    const now = await visualsNow();
    return now.length === 2 && now[1].kind === 'simulation' && now[1].heading === 'How the ideas connect' && now[1].status === 'made';
  });
  await pane.locator('.visual-pick').first().click();
  await shown(page.locator('.visual-pane[data-visual="v1"]'), 'the first shown again from the list');
  await fromMenu('See it in action');
  await shown(page.locator('.visual-pane[data-visual="v2"]'), 'See it in action opening the simulation made for the section');
  await page.screenshot({ path: `${out}/visualise-02-simulation${looked}.png` });

  // ── Remove: taken away, its file into the Trash ─────────────────────────
  await pane.getByRole('button', { name: 'Remove', exact: true }).click();
  await until('the simulation taken away', async () => (await visualsNow()).length === 1);
  await gone(page.locator('.visual-pane[data-visual="v2"]'), 'the simulation no longer shown');

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/visualise-failed${looked}.png` }).catch(() => undefined);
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
