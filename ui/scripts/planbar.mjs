// What an agent at work is doing, as a bar on its line among a channel's
// members and in its About (`views/planbar.tsx`, over `ui/src/planbar.ts`).
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/planbar.mjs [out-dir]
//
// Ada's channel has an agent, planner, whose program is a stand-in under a
// package of this check's own that says how its program tells its list of
// tasks (`plan`), as a real program's package does: asked for listed work
// it says a plan of four tasks and advances it twice, waiting at a place
// this check holds after each, so that each is seen; asked for bare work it
// says only a tool it reached for (`[Bash]`), and waits. In the Tools
// panel's Channel tab, planner's line shows a bar of four segments, the
// one being done lit and the rest waiting, then one done and the next lit,
// then two; the bar says "1 of 4 done: …" to whoever reads it out, and a
// segment pointed at shows its task's words and where it stands. In its
// About the same bar, each segment reached by the keyboard, shows its card
// as it is reached. Its answer given, the line says idle and shows no bar.
// Asked for bare work, the line shows a thin bar that says it is running
// Bash, pointed at too. Then its setup: Ask it to list its steps before it
// starts, off, turned on and saved, the daemon keeps it, and its next turn's
// program is started as the package says such a turn is. Over the box, an
// agent at work is never said to be typing: with none at work nothing is
// there (card 876); from the moment planner's turn begins the words "1
// agent at work", underlined, the app's mark breathing in grey on their
// left, open a list of those at work with planner's line in it, and open by the
// keyboard at its first line with the plan's bar there, Escape puts it
// away, and Ask puts "@planner " in the box; the tools under the box have
// no @; and as its turn ends its line leaves the open list, which says
// none is at work again. Three agents at work at once are those words,
// "3 agents at work", with none of their names over the box, and its
// list says who, with no bot, the arrows going from line to line. In dark
// at 1440, and in light at a phone's width,
// where the pill is big enough to touch. No agent's real program is run.
import { execFile, spawn } from 'node:child_process';
import { access, chmod, mkdir, readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:net';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openMenu } from './agentmenu.mjs';
import { agentsPage } from './apart.mjs';
import { pageCrowded } from './crowded.mjs';
import { DRAWER_AT_REST, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'planbar-data');
const home = join(out, 'planbar-home');

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

// Where the stand-in waits: each comes, says where it is, and goes on when it is let go.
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
const letGo = (one) => one.socket.end('go\n');

const TASKS = ['Read the cart', 'Add the total', 'Write the tests', 'Run the tests'];
const planned = (done) => ({ plan: TASKS.map((what, at) => ({ what, state: at < done ? 'done' : at === done ? 'doing' : 'pending' })) });
const quoted = (value) => `'${JSON.stringify(value).replaceAll("'", "'\\''")}'`;
const program = join(home, 'planner.sh');
const told = join(home, 'steps-said');
await writeFile(
  program,
  `#!/bin/sh
asked=$(cat)
printf '%s' "\${PLANNER_STEPS:-no}" > '${told}'
case "$asked" in
  *BARE-WORK*)
    printf '%s\\n' ${quoted({ show: '[Bash]' })}
    '${standin}' held ${holdAt} bare
    printf '%s\\n' ${quoted({ reply: 'Looked.' })}
    ;;
  *)
    printf '%s\\n' ${quoted(planned(0))}
    '${standin}' held ${holdAt} first
    printf '%s\\n' ${quoted({ show: '[Edit]' })}
    printf '%s\\n' ${quoted(planned(1))}
    '${standin}' held ${holdAt} second
    printf '%s\\n' ${quoted(planned(2))}
    '${standin}' held ${holdAt} third
    printf '%s\\n' ${quoted({ reply: 'The cart adds up.' })}
    ;;
esac
`,
);
await chmod(program, 0o755);
const PACKAGE = `extension: planner
title: planner
description: A stand-in that lists its steps.
agent:
  program: ${program}
  input: \${ turn.prompt }
  env:
    - when: \${ turn.steps == true }
      set: { PLANNER_STEPS: "yes" }
  output:
    - when: \${ event.plan != null }
      plan:
        tasks: \${ event.plan }
        words: \${ task.what }
        state: \${ task.state }
    - when: \${ event.show != null }
      show: \${ event.show }
    - when: \${ event.reply != null }
      reply: \${ event.reply }
`;

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

let failed = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await mkdir(join(home, 'planner'), { recursive: true });
  await writeFile(join(home, 'planner', 'extension.yaml'), PACKAGE);
  await cli('package', 'add', join(home, 'planner'));
  const channel = JSON.parse((await cli('channel', 'create', 'general', '--json')).stdout);
  const channelId = channel.id ?? channel.channel?.id;
  await cli('agent', 'add', 'planner', '--adapter', 'planner', '--channel', 'general', '--template', 'helper', '--yes');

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

  /** A page signed in as Ada with the channel open and its Tools panel at its Channel tab. */
  const opened = async (scheme, viewport) => {
    const context = await browser.newContext({ viewport, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/channels/${channelId}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.getByRole('heading', { name: '# general' }), 'the channel, open');
    const panel = page.getByRole('complementary', { name: 'Tools' });
    if ((await panel.count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
    await toolsAtRest(page).waitFor();
    await panel.getByRole('tab', { name: /^Channel/ }).click();
    await shown(panel.locator('.context-member.context-agent', { hasText: 'planner' }), "planner's line among the channel's members");
    return page;
  };
  const line = (page) => page.getByRole('complementary', { name: 'Tools' }).locator('.context-member.context-agent', { hasText: 'planner' });
  /** The states of the segments of a bar, in order. */
  const states = (bar) => bar.locator('.plan-segment').evaluateAll((all) => all.map((one) => one.dataset.is));
  /** The card a part of the bar shows, once it shows it. */
  const tip = async (page, words) => {
    const card = page.locator('.plan-tip[role="tooltip"]');
    await shown(card.filter({ hasText: words }), `a card that says "${words}"`);
    return (await card.innerText()).replace(/\s+/g, ' ').trim();
  };
  /** Waits for the bar on a page's line to stand as `want`, its states in order, and to say `label`. */
  const stands = async (page, want, label) => {
    const bar = line(page).locator('.plan-bar[data-tasks]');
    await shown(bar, 'a bar of the plan on its line');
    for (let tries = 0; ; tries++) {
      const now = await states(bar);
      if (now.join() === want.join() && (await bar.getAttribute('aria-label')) === label) return bar;
      expect(`the bar to stand as ${want.join()} saying "${label}", and it is ${now.join()} saying "${await bar.getAttribute('aria-label')}"`, tries < 150);
      await page.waitForTimeout(100);
    }
  };

  const page = await opened('dark', { width: 1440, height: 900 });
  const phone = await opened('light', { width: 390, height: 844 });
  expect('no bar on the line of an agent that is not at work', (await line(page).locator('.plan-bar').count()) === 0 && (await line(page).locator('.context-doing', { hasText: 'idle' }).count()) === 1);

  // ── Over the box while nothing is at work: nothing (card 876); then the words as planner's turn begins ──
  const composer = page.locator('.channel > .split');
  const pill = composer.locator('.agents-pill');
  const listed = page.getByRole('dialog', { name: 'Agents of this channel at work' });
  const mine = listed.getByRole('group', { name: 'planner' });
  const called = async (what) => {
    const said = [await pill.innerText(), await pill.getAttribute('aria-label'), await pill.getAttribute('title')];
    expect(`the words to say "${what}", read out and pointed at the same, got ${said.join(' | ')}`, said[0].trim() === what && said[1] === what && said[2] === what);
  };
  expect('nothing over the box while none of its agents is at work', (await pill.count()) === 0);

  // ── Listed work: four segments, advancing ────────────────────────────
  await cli('post', 'general', '@planner LISTED-WORK: make the cart add up');
  await shown(composer.locator('.agents-pill.busy'), 'the words once its turn has begun');
  await called('1 agent at work');
  // Words, not a pill: underlined as the app's links are, nothing behind them, the app's own mark on their left in
  // the faint grey, breathing.
  const looks = await pill.evaluate((one) => {
    const probe = document.body.appendChild(document.createElement('i'));
    probe.style.color = 'var(--faint)';
    const faint = getComputedStyle(probe).color;
    probe.style.color = 'var(--text)';
    const text = getComputedStyle(probe).color;
    probe.remove();
    const words = one.querySelector('.agents-pill-words');
    // The quiet dot beside them, lit and breathing while an agent works (the app's mark taken back out, 2026-12-07).
    const dot = one.querySelector('.agents-pill-dot');
    const own = getComputedStyle(one);
    return {
      ground: own.backgroundColor, border: own.borderTopWidth, words: getComputedStyle(words).textDecorationLine, colour: own.color, text,
      dot: dot ? getComputedStyle(dot).backgroundColor : null, faint, breathes: dot ? getComputedStyle(dot).animationName : null, left: dot ? dot.getBoundingClientRect().right <= words.getBoundingClientRect().left : false,
      marks: one.querySelectorAll('svg').length,
    };
  });
  expect(`the words underlined in the text's colour, nothing behind them, the dot lit and breathing on their left and no mark, got ${JSON.stringify(looks)}`, looks.ground === 'rgba(0, 0, 0, 0)' && looks.border === '0px' && looks.words === 'underline' && looks.colour === looks.text && looks.dot !== null && looks.dot !== looks.faint && looks.breathes === 'plan-breathe' && looks.left && looks.marks === 0);
  await pill.click();
  await shown(mine, "planner's line in the list once its turn has begun");
  expect(`only the agent at work listed, got ${(await listed.locator('.agents-line .asked-name').allTextContents()).join()}`, (await listed.locator('.agents-line .asked-name').allTextContents()).join() === 'planner');
  await page.keyboard.press('Escape');
  await listed.waitFor({ state: 'detached' });
  const first = await came('first');
  let bar = await stands(page, ['current', 'pending', 'pending', 'pending'], '0 of 4 done: Read the cart');
  await stands(phone, ['current', 'pending', 'pending', 'pending'], '0 of 4 done: Read the cart');
  expect('no tool in brackets said on the line', !(await line(page).innerText()).includes('['));
  const lit = await bar.locator('.plan-segment.current').evaluate((one) => getComputedStyle(one, '::before').animationName);
  expect(`the task being done to breathe, and it is "${lit}"`, lit === 'plan-breathe');
  await page.screenshot({ path: `${out}/planbar-1-begun.png` });

  // ── Over the box: nobody typing, and the pill of the agents ─────────────
  // Who is typing is said under the last message (card 1176).
  const typingLine = page.locator('.channel > .split .messages .typing-line');
  expect(`an agent at work never to be said to be typing, got "${await typingLine.innerText()}"`, (await typingLine.innerText()).trim() === '');
  await shown(composer.locator('.agents-pill.busy', { hasText: /^1 agent at work$/ }), 'the words to count the one at work');
  // By the keyboard: reached, opened at its first line, Escape back on the pill.
  await pill.focus();
  await page.keyboard.press('Enter');
  await shown(listed, 'the list of the agents at work, opened');
  expect(`its line to say it is answering, with what runs it, got "${(await mine.innerText()).replace(/\s+/g, ' ')}"`, (await mine.locator('.agents-line-stands').innerText()).trim() === 'answering' && (await mine.locator('.asked-under').innerText()).includes('planner'));
  expect(`its line to show the plan's bar, got "${await mine.locator('.plan-bar').getAttribute('aria-label')}"`, (await mine.locator('.plan-bar').getAttribute('aria-label')) === '0 of 4 done: Read the cart');
  const focused = () => page.evaluate(() => `${document.activeElement?.closest('.agents-line')?.getAttribute('aria-label') ?? ''} ${document.activeElement?.textContent ?? ''}`.trim());
  // Given to its first line as it is drawn.
  await page.waitForFunction(() => !!document.activeElement?.closest('.agents-line'), null, { timeout: 5000 }).catch(() => undefined);
  expect(`the keyboard to be at the first line's Ask, and it is at "${await focused()}"`, (await focused()) === 'planner Ask');
  // Its only line: there is no line after it for the arrow to go to.
  await page.keyboard.press('ArrowDown');
  expect(`the arrow to stay on the one line there is, and it is at "${await focused()}"`, (await focused()) === 'planner Ask');
  await page.screenshot({ path: `${out}/planbar-1-agents.png` });
  await page.keyboard.press('Escape');
  await listed.waitFor({ state: 'detached' });
  expect('Escape to put it away, back on the pill', await pill.evaluate((one) => document.activeElement === one));
  // Ask: its name is put in the box, to go on writing after it.
  await pill.click();
  await mine.getByRole('button', { name: 'Ask' }).click();
  const box = composer.getByLabel('Message');
  expect(`Ask to put its name in the box, got "${await box.inputValue()}"`, (await box.inputValue()) === '@planner ');
  await box.fill('');
  expect('no @ among the tools under the box any more', (await composer.locator('.composer-foot').getByRole('button', { name: /^Ask an agent/ }).count()) === 0);

  letGo(first);
  const second = await came('second');
  bar = await stands(page, ['done', 'current', 'pending', 'pending'], '1 of 4 done: Add the total');
  // Pointed at, a segment says its task and where it stands.
  await bar.locator('.plan-segment').nth(0).hover();
  expect('the first segment pointed at to say its task, done', (await tip(page, 'Read the cart')) === 'Read the cart Done · 1 of 4');
  await page.screenshot({ path: `${out}/planbar-2-pointed.png` });
  await bar.locator('.plan-segment').nth(3).hover();
  expect('the last to say it is not begun', (await tip(page, 'Run the tests')) === 'Run the tests Not begun · 4 of 4');
  await page.mouse.move(5, 5);
  await page.locator('.plan-tip').waitFor({ state: 'detached' });
  // Each segment is the same width, side by side, inside the line.
  const boxes = await bar.locator('.plan-segment').evaluateAll((all) => all.map((one) => one.getBoundingClientRect()).map(({ left, right, width }) => ({ left, right, width })));
  const card = await line(page).boundingBox();
  expect(
    `four segments side by side and inside the line, got ${JSON.stringify(boxes)}`,
    boxes.length === 4 && boxes.every((one, at) => one.width > 8 && Math.abs(one.width - boxes[0].width) < 1 && (at === 0 || one.left >= boxes[at - 1].right) && one.left >= card.x && one.right <= card.x + card.width),
  );

  // Its About: the same bar, each segment reached by the keyboard.
  await line(page).click();
  const about = page.getByRole('complementary', { name: 'Tools' }).locator('.context-about');
  const own = about.getByRole('group', { name: '1 of 4 done: Add the total' });
  await shown(own, 'the bar in its About, said as a group');
  await own.getByRole('img', { name: 'Task 1 of 4, done: Read the cart' }).focus();
  await tip(page, 'Read the cart');
  await page.keyboard.press('Tab');
  const reached = await page.evaluate(() => document.activeElement?.getAttribute('aria-label'));
  expect(`Tab to reach the next task, and it reached "${reached}"`, reached === 'Task 2 of 4, being done now: Add the total');
  expect('the card to follow the keyboard', (await tip(page, 'Add the total')) === 'Add the total Being done now · 2 of 4');
  await page.screenshot({ path: `${out}/planbar-3-about-keyboard.png` });
  await page.keyboard.press('Shift+Tab');
  await page.getByRole('complementary', { name: 'Tools' }).getByRole('navigation', { name: 'Where this is' }).getByRole('button', { name: 'Channel', exact: true }).click();

  letGo(second);
  const third = await came('third');
  await stands(page, ['done', 'done', 'current', 'pending'], '2 of 4 done: Write the tests');
  await stands(phone, ['done', 'done', 'current', 'pending'], '2 of 4 done: Write the tests');
  // At a phone's width the pill is big enough to touch, and what it opens is on the screen.
  {
    const small = phone.locator('.channel > .split .agents-pill');
    const panel = phone.getByRole('complementary', { name: 'Tools' });
    await phone.getByRole('button', { name: 'Back to the channel' }).click();
    await panel.waitFor({ state: 'detached' });
    // And the copy of it that slides away is gone too.
    await phone.locator('.context-leaving').waitFor({ state: 'detached' });
    await small.waitFor();
    const at = await small.boundingBox();
    expect(`the pill at least 40 high to touch, and it is ${at.height}`, at.height >= 39.5);
    await small.click();
    const open = phone.getByRole('dialog', { name: 'Agents of this channel at work' });
    await open.waitFor();
    const rim = await open.boundingBox();
    expect(`its list inside the screen, at ${JSON.stringify(rim)}`, rim.x >= 0 && rim.x + rim.width <= 390.5 && rim.y >= 0);
    await phone.screenshot({ path: `${out}/planbar-4-phone-agents.png` });
    await small.click();
    await open.waitFor({ state: 'detached' });
    await phone.getByRole('button', { name: 'Expand the tools panel' }).click();
    await toolsAtRest(phone).waitFor();
  }
  const crowded = await pageCrowded(phone, '.context');
  expect(`nothing over anything else at a phone's width, got ${JSON.stringify(crowded)}`, crowded.length === 0);
  const wide = await phone.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing to scroll sideways at a phone's width, and it is ${wide} too wide`, wide <= 0);
  await phone.screenshot({ path: `${out}/planbar-4-phone-light.png` });
  await page.screenshot({ path: `${out}/planbar-4-advanced.png` });

  // Its turn ends with the pill's list open: its line leaves it, and the list says none is at work again.
  await pill.click();
  await shown(mine, "planner's line in the list while it works");
  letGo(third);
  await mine.waitFor({ state: 'detached', timeout: 30000 }).catch(() => {
    throw new Error("expected planner's line to leave the open list once its turn ended");
  });
  await shown(listed.locator('.agents-none'), 'the list to say none of them is at work once its turn has ended');
  await page.screenshot({ path: `${out}/planbar-4-none-again.png` });
  await page.keyboard.press('Escape');
  await listed.waitFor({ state: 'detached' });
  await shown(line(page).locator('.context-doing', { hasText: 'idle' }), 'the line to say idle once it has answered', 30000);
  expect('no bar once it has answered', (await line(page).locator('.plan-bar').count()) === 0);

  // ── Bare work: a thin bar that says what it does ──────────────────────
  await cli('post', 'general', '@planner BARE-WORK: just look');
  const bare = await came('bare');
  const thin = line(page).locator('.plan-bar.plan-working');
  await shown(thin, 'a thin bar on its line while it works with no plan');
  await shown(line(page).locator('.plan-working[aria-label="Running Bash"]'), 'the thin bar to say it is running Bash');
  expect('no segments where it listed no steps', (await line(page).locator('.plan-segment').count()) === 0);
  await thin.hover();
  expect('the thin bar pointed at to say what it is doing', (await tip(page, 'Running Bash')) === 'Running Bash Working · no steps listed');
  await page.screenshot({ path: `${out}/planbar-5-working.png` });
  await shown(phone.getByRole('complementary', { name: 'Tools' }).locator('.plan-working[aria-label="Running Bash"]'), 'the thin bar at a phone width');
  await phone.screenshot({ path: `${out}/planbar-5-working-phone-light.png` });
  await page.mouse.move(5, 5);
  letGo(bare);
  await shown(line(page).locator('.context-doing', { hasText: 'idle' }), 'idle again', 30000);
  expect(`its program not told to keep a list, as nobody asked, and it said "${await readFile(told, 'utf8')}"`, (await readFile(told, 'utf8')) === 'no');

  // ── The setting: off, turned on, kept, and its next turn started so ────
  await agentsPage(page, out);
  await openMenu(page, 'planner');
  await page.getByRole('menuitem').first().click();
  const drawer = page.locator(DRAWER_AT_REST);
  await shown(drawer.locator('.agent-setup[data-setup="hand"]'), "planner's setup in the drawer");
  const ask = drawer.getByLabel('Ask it to list its steps before it starts');
  expect('it to be off unless somebody says so', !(await ask.isChecked()));
  const describedBy = await ask.getAttribute('aria-describedby');
  const about2 = (await drawer.locator(`[id="${describedBy}"]`).innerText()).trim();
  expect(`the setting to say that it changes what the agent is told, got "${about2}"`, about2.includes('are added to what it is told') && about2.includes('prompts/steps.md') && about2.includes('Off, nothing is added'));
  await ask.check();
  await page.screenshot({ path: `${out}/planbar-6-setting.png` });
  await drawer.getByRole('button', { name: 'Save', exact: true }).click();
  await shown(drawer.locator('.setup-said:not(.error-text)'), "the daemon's sentence for the save");
  const slot = JSON.parse((await cli('agent', 'list', '--json')).stdout).agents.find((one) => one.name === 'planner');
  expect(`the daemon to keep it, got ${JSON.stringify(slot.steps)}`, slot.steps === true);
  await cli('post', 'general', '@planner BARE-WORK: look again');
  letGo(await came('bare'));
  expect(`its next turn's program started as its package says one asked to list its steps is, and it said "${await readFile(told, 'utf8')}"`, (await readFile(told, 'utf8')) === 'yes');

  // ── Three agents at work: one pill, never their names side by side ───
  for (const name of ['scout', 'ranger']) await cli('agent', 'add', name, '--adapter', 'planner', '--channel', 'general', '--template', 'helper', '--yes');
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });
  await page.locator('.tabs .tab', { hasText: 'general' }).click();
  await cli('post', 'general', '@planner @scout @ranger BARE-WORK: all of you look');
  const three = [await came('bare'), await came('bare'), await came('bare')];
  await shown(composer.locator('.agents-pill.busy', { hasText: /^3 agents at work$/ }), 'one line of words counting three at work');
  const over = (await composer.locator('.composer-strip').innerText()).replace(/\s+/g, ' ').trim();
  expect(`over the box only the words counting them, no agent's name, got "${over}"`, over === '3 agents at work');
  await pill.focus();
  await page.keyboard.press('Enter');
  await shown(listed, 'the list of the three at work, opened');
  const each = await listed.locator('.agents-line .asked-name').allTextContents();
  expect(`its list to say who: each of the three agents at work, and no bot, got ${each.join()}`, each.length === 3 && ['planner', 'ranger', 'scout'].every((name) => each.includes(name)) && (await listed.locator('.agents-line.busy').count()) === 3 && (await listed.locator('.asking-bot').count()) === 0);
  // The arrows go from one line at work to the next, each at the same place in it, and stop at the ends.
  await page.waitForFunction(() => !!document.activeElement?.closest('.agents-line'), null, { timeout: 5000 }).catch(() => undefined);
  const lineAt = () => page.evaluate(() => `${document.activeElement?.closest('.agents-line')?.getAttribute('aria-label') ?? ''} ${document.activeElement?.textContent ?? ''}`.trim());
  expect(`the keyboard at the first line's Ask, and it is at "${await lineAt()}"`, (await lineAt()) === `${each[0]} Ask`);
  await page.keyboard.press('ArrowDown');
  expect(`the arrow down to the second line's Ask, and it is at "${await lineAt()}"`, (await lineAt()) === `${each[1]} Ask`);
  // A line at work offers Stop between Ask and Details (card 715).
  await page.keyboard.press('Tab');
  expect(`Tab to its Stop, and it is at "${await lineAt()}"`, (await lineAt()) === `${each[1]} Stop`);
  await page.keyboard.press('Tab');
  expect(`Tab to its Details, and it is at "${await lineAt()}"`, (await lineAt()) === `${each[1]} Details`);
  await page.keyboard.press('ArrowDown');
  expect(`the arrow down to the third line's Details, the same place in it, and it is at "${await lineAt()}"`, (await lineAt()) === `${each[2]} Details`);
  await page.keyboard.press('ArrowDown');
  expect(`the arrow to stay on the last line, and it is at "${await lineAt()}"`, (await lineAt()) === `${each[2]} Details`);
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowUp');
  expect(`the arrow up twice back to the first line's Details, and it is at "${await lineAt()}"`, (await lineAt()) === `${each[0]} Details`);
  await page.screenshot({ path: `${out}/planbar-7-three-agents.png` });
  await page.keyboard.press('Escape');
  await listed.waitFor({ state: 'detached' });
  for (const one of three) letGo(one);
  await composer.locator('.agents-pill').waitFor({ state: 'detached', timeout: 30000 });

  // ── Waiting, and none at work: the list, open as it is stopped, says none is, with the one waiting under it ───
  await cli('post', 'general', '@planner BARE-WORK: look once more');
  await came('bare');
  await cli('post', 'general', '@planner BARE-WORK: and after that');
  await shown(composer.locator('.agents-pill.busy', { hasText: /^1 agent at work$/ }), 'the words to count the one at work');
  await pill.click();
  await shown(mine, "planner's line in the list while it works");
  await cli('agent', 'stop', 'planner', '--queue', 'keep');
  await shown(listed.locator('.agents-none'), 'the list to say none of them is at work');
  await shown(mine, 'the one with something waiting, under it');
  expect('only that one listed, and not as at work', (await listed.locator('.agents-line').count()) === 1 && (await listed.locator('.agents-line.busy').count()) === 0);
  // Nothing of the chip or its list is in the theme's accent.
  const accented = await page.evaluate(() => {
    const probe = document.body.appendChild(document.createElement('i'));
    probe.style.color = 'var(--accent)';
    const accent = getComputedStyle(probe).color;
    probe.remove();
    const parts = [...document.querySelectorAll('.agents-pill, .agents-pill *, .agents-list, .agents-list *')];
    return parts.filter((one) => [getComputedStyle(one).color, getComputedStyle(one).backgroundColor, getComputedStyle(one).borderTopColor].includes(accent)).map((one) => one.className);
  });
  expect(`nothing of the chip or its list in the accent, got ${accented.join(', ')}`, accented.length === 0);
  await page.screenshot({ path: `${out}/planbar-8-waiting.png` });
  await page.keyboard.press('Escape');
  await listed.waitFor({ state: 'detached' });
  // Closed with none at work, nothing is left over the box.
  await composer.locator('.agents-pill').waitFor({ state: 'detached' });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [n, page] of pages.entries()) await page.screenshot({ path: `${out}/planbar-failed-${n}.png` }).catch(() => undefined);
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
