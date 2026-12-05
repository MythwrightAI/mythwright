// A visual watched as it is made (`views/visualmaking.tsx`, `making.ts`).
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/visualmaking.mjs [out-dir]
//
// Ada's project Learn has a tutor whose program is a stand-in that answers
// in steps, through a package of the check's own as an agent's program's
// does (what it prints read a line at a time, each said as it is printed):
// its plan, then the page begun, then the whole answer with what it cost,
// waiting at a place this check holds between each (`held`), so that each
// step is seen before the next. Words chosen and Visualise pressed, the
// drawer's Visual says each stage as it comes (reading the passage,
// planning what to show with the plan in a sentence or three and a
// skeleton of it, drawing with a sketch of the page as far as it is
// written), how long it has taken, and, once made, plays it at once. Asked
// again for other words and stopped while it plans, the turn ends and the
// page says it was stopped and by whom. Asked for a third while its program
// says it has hit its spend limit, the drawer says it was not made and why
// (that first line alone), stops counting, and offers Make again. In dark
// and in light, and at a phone's width. No agent's real program is run.
import { execFile, spawn } from 'node:child_process';
import { access, chmod, mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:net';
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
const data = join(out, 'visualmaking-data');
const home = join(out, 'visualmaking-home');
const ID = /^id = "(.*)"$/m.exec(await readFile(join(repo, 'brand.toml'), 'utf8'))[1];

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

// Where the stand-in waits between its steps: each comes, says where it is, and goes on when it is let go.
const waiting = [];
const coming = [];
const holds = createServer((socket) => {
  let said = '';
  socket.on('data', (chunk) => {
    said += chunk;
    if (!said.includes('\n')) return;
    const one = { who: said.trim(), socket };
    const wanted = coming.findIndex((want) => want.who === one.who);
    if (wanted >= 0) coming.splice(wanted, 1)[0].then(one);
    else waiting.push(one);
  });
  socket.on('error', () => {});
});
await new Promise((up) => holds.listen(0, '127.0.0.1', up));
const holdAt = `127.0.0.1:${holds.address().port}`;
/** The stand-in waiting at `who`, once it is there. */
const came = (who) => {
  const there = waiting.findIndex((one) => one.who === who);
  if (there >= 0) return Promise.resolve(waiting.splice(there, 1)[0]);
  return new Promise((then, fail) => {
    coming.push({ who, then });
    setTimeout(() => fail(new Error(`expected the stand-in to come to ${who}`)), 30000).unref();
  });
};

// The stand-in's steps: its plan, the page begun, and the whole answer with what it cost.
const PLAN = 'Plan: A point crosses the plane, one step at a time. Each step says where the unit steps land.';
const PAGE = simPage(ID, 'A point moves', 4, [1, 2, 4], true);
const BEGUN = '```html\n<!doctype html><meta charset="utf-8"><style>body{font:14px sans-serif}</style><p id="said">A point moves across the plane, sketched.</p>';
const quoted = (value) => `'${JSON.stringify(value).replaceAll("'", "'\\''")}'`;
const maker = join(home, 'maker.sh');
// While this file is there the stand-in says what a program out of what its account may spend says, and ends.
const spent = join(home, 'spent');
await writeFile(
  maker,
  `#!/bin/sh
cat >/dev/null
if [ -e '${spent}' ]; then printf '%s\\n' '{"error":"You have hit your spend limit.\\nIt resets at 5pm."}'; exit 1; fi
printf '%s\\n' ${quoted({ show: PLAN })}
'${standin}' held ${holdAt} planned
printf '%s\\n' ${quoted({ show: BEGUN })}
'${standin}' held ${holdAt} drawing
printf '%s\\n' ${quoted({ reply: `${PLAN}\n\`\`\`html\n${PAGE}\n\`\`\``, cost: 0.03 })}
`,
);
await chmod(maker, 0o755);
const PACKAGE = `extension: stepper
title: stepper
description: A stand-in that makes a visual in steps.
agent:
  program: ${maker}
  input: \${ turn.prompt }
  output:
    - when: \${ event.show != null }
      show: \${ event.show }
    - when: \${ event.reply != null }
      reply: \${ event.reply }
      cost_usd: \${ event.cost }
    - when: \${ event.error != null }
      failed: true
      error: \${ event.error }
`;

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

const ARTICLE = ['A matrix moves every point of the plane at once.', '', 'Each column says where one of the unit steps lands.', ''].join('\n');

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await mkdir(join(home, 'stepper'), { recursive: true });
  await writeFile(join(home, 'stepper', 'extension.yaml'), PACKAGE);
  await cli('package', 'add', join(home, 'stepper'));
  await cli('project', 'create', '--bare', 'Learn');
  await cli('agent', 'add', 'tutor', '--adapter', 'stepper', '--project', 'learn', '--role', 'tutor', '--template', 'helper', '--yes');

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

  for (const [scheme, width] of [
    ['dark', 1440],
    ['light', 1440],
    ['dark', 390],
  ]) {
    const look = `${scheme}${width < 600 ? '-phone' : ''}`;
    const title = `Linear maps ${look}`;
    await cli('page', 'make', '--discussion', title, '--body', ARTICLE, '--project', 'learn');
    const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: scheme });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/${encodeURIComponent(title)}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.locator('.topic-post .ProseMirror p', { hasText: 'moves every point' }), 'the article, written in place');
    const pane = page.locator('.visual-pane');
    const making = pane.locator('.visual-making');
    // Taken once the drawer is where it will be: it slides in as it opens.
    const shot = async (name) => {
      await shown(drawerAtRest(page), 'the drawer at rest');
      await page.screenshot({ path: `${out}/visualmaking-${look}-${name}.png` });
    };

    /** Chooses `words` in the article, and presses Simulate on the bar over them. */
    const visualise = async (words) => {
      for (let tries = 0; ; tries++) {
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
        const bar = page.locator('.select-bar:not([hidden])');
        const now = await bar.getByRole('button', { name: 'Simulate', exact: true }).waitFor({ timeout: 3000 }).then(
          () => true,
          () => false,
        );
        if (now) return bar.getByRole('button', { name: 'Simulate', exact: true }).click();
        expect(`“${words}” chosen, with Simulate on the bar over them`, tries < 3);
      }
    };
    const stageNow = (stage) => shown(making.locator(`.making-stages li[data-stage="${stage}"][aria-current="step"]`), `the stage ${stage} as the one it is at`);

    // ── Each stage as it comes, and the plan before the visual ─────────────
    await visualise('moves every point');
    await shown(making, 'the visual being made, to be watched');
    const planned = await came('planned');
    await stageNow('planning');
    await shown(making.locator('.making-plan', { hasText: 'A point crosses the plane, one step at a time.' }), 'the plan, as the turn said it');
    expect('no label on the plan', !(await making.locator('.making-plan').textContent()).includes('Plan:'));
    await shown(making.locator('.making-skeleton li', { hasText: 'Each step says where' }), 'a skeleton of the plan where nothing of the page is written');
    await shown(making.locator('.making-elapsed'), 'how long it has taken');
    expect('no cost said while it is made: it is not shown by default', (await making.locator('.making-cost').count()) === 0);
    await shown(drawerAtRest(page), 'the drawer at rest');
    const crowdedNow = await pageCrowded(page, '.topic-page');
    expect(`nothing of the page over anything else while it is made: ${crowdedNow.join('; ')}`, crowdedNow.length === 0);
    await shot('planning');
    planned.socket.end('go\n');
    const drawing = await came('drawing');
    await stageNow('drawing');
    await shown(making.locator('.making-stages li.done[data-stage="planning"]'), 'planning done');
    const sketch = page.frameLocator('.making-frame');
    await shown(sketch.locator('#said', { hasText: 'sketched' }), 'a sketch of the page as far as it is written');
    await shot('drawing');
    drawing.socket.end('go\n');

    // ── Made, it plays at once ────────────────────────────────────────────
    await shown(pane.locator('.visual-stage[data-sim="sim"]'), 'the visual made, in a frame that answers', 30000);
    await shown(pane.locator('.visual-stage .sim-said', { hasText: 'Playing' }), 'the visual playing at once');
    const strip = await pane.locator('.visual-strip').textContent();
    expect(`no cost in the strip: it is not shown by default, got ${strip}`, !strip.includes('$0.03') && !/Cost/.test(strip));
    const wrong = await pageCrowded(page, '.topic-page');
    expect(`nothing of the page over anything else: ${wrong.join('; ')}`, wrong.length === 0);
    await shot('playing');

    // ── Stopped while it plans: the turn ends, and the page says so ───────
    await visualise('Each column says');
    const again = await came('planned');
    await stageNow('planning');
    const ended = new Promise((gone) => again.socket.on('close', gone));
    await making.getByRole('button', { name: 'Stop', exact: true }).click();
    await shown(pane.locator('.visual-standing.failed', { hasText: 'Stopped by Ada.' }), 'the visual said stopped, and by whom');
    await ended;
    await shot('stopped');

    // ── Its program out of what it may spend: not made, why, and Make again ─
    await writeFile(spent, '');
    await visualise('the unit steps lands');
    const refused = pane.locator('.visual-standing.failed', { hasText: 'You have hit your spend limit.' });
    await shown(refused, 'the visual said not made, with what its program said', 30000);
    const why = await refused.textContent();
    expect(`said not made, got ${why}`, why.startsWith('Not made:'));
    expect(`its first line alone, got ${why}`, !why.includes('resets') && !why.includes('behind a wall') && !why.includes('step `'));
    expect('no longer counted as being made', (await pane.locator('.visual-making, .making-elapsed').count()) === 0);
    await shown(pane.getByRole('button', { name: 'Make again', exact: true }), 'Make again, offered');
    await rm(spent);
    await shot('spent');
    await context.close();
  }
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/visualmaking-failed.png` }).catch(() => undefined);
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const one of waiting) one.socket.destroy();
  holds.close();
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
