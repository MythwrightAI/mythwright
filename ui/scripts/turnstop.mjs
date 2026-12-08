// Stop on an agent's turn in hand (card 715; `views/turnstop.tsx`).
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/turnstop.mjs [out-dir]
//
// Ada's channel has an agent, maker, whose program is a stand-in that waits
// at a place this check holds until it is let go. Asked twice, the first is
// in hand and the second waits. Over the box, "1 agent at work" opens the
// list with maker's line, which has Stop beside Ask. Stop asks first, in a
// dialog that says what it does ("Stop maker's turn?"); Cancel leaves the
// turn in hand. Stop turn calls it off: the dialog goes, the channel says
// "maker could not answer: Ada called it off", the turn is failed saying so,
// maker is still active, and the turn that waited is begun. At a phone's
// width the same, the line's Stop and the dialog whole on the screen, and its
// Stop big enough to touch. And from maker's menu on the Agents page, Stop
// turn… asks the same and calls off the turn in hand. At 1280 and at 390. No
// agent's real program is run.
import { execFile, spawn } from 'node:child_process';
import { access, mkdir, readdir, rm } from 'node:fs/promises';
import { createServer } from 'node:net';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openMenu } from './agentmenu.mjs';
import { agentsPage } from './apart.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'turnstop-data');
const home = join(out, 'turnstop-home');

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

// Where the stand-in waits: each comes, says who it is, and goes on when it is let go.
const waiting = [];
const coming = [];
const holds = createServer((socket) => {
  let said = '';
  socket.on('data', (chunk) => {
    said += chunk;
    if (!said.includes('\n')) return;
    const one = { who: said.trim(), socket };
    if (coming.length > 0) coming.shift()(one);
    else waiting.push(one);
  });
  socket.on('error', () => {});
});
await new Promise((up) => holds.listen(0, '127.0.0.1', up));
const holdAt = `127.0.0.1:${holds.address().port}`;
/** The next stand-in to come to the hold, once it is there. */
const came = () => {
  if (waiting.length > 0) return Promise.resolve(waiting.shift());
  return new Promise((then, fail) => {
    coming.push(then);
    setTimeout(() => fail(new Error('expected maker\'s program to be started and come to the hold')), 30000).unref();
  });
};

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const waits = `waiter=${standin} swallow held ${holdAt} maker say done`;
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', waits], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

let failed = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const channel = JSON.parse((await cli('channel', 'create', 'general', '--json')).stdout);
  const channelId = channel.id ?? channel.channel?.id;
  await cli('agent', 'add', 'maker', '--adapter', 'waiter', '--channel', 'general', '--no-wall');
  /** maker's turns, the newest first. */
  const turns = async () => JSON.parse((await cli('--json', 'agent', 'turns', 'maker')).stdout).turns;
  /** Waits until the turn asked `nth` (from 1) stands as `status`, and gives it. */
  const stands = async (nth, status) => {
    for (let tries = 0; ; tries++) {
      const all = await turns();
      const turn = all[all.length - nth];
      if (turn?.status === status) return turn;
      if (tries > 150) throw new Error(`expected turn ${nth} to be ${status}, and it is ${turn?.status}`);
      await new Promise((then) => setTimeout(then, 100));
    }
  };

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
  /** A page signed in as Ada with the channel open. */
  const opened = async (viewport) => {
    const context = await browser.newContext({ viewport });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/channels/${channelId}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await shown(page.getByRole('heading', { name: '# general' }), 'the channel, open');
    return page;
  };
  /** Whether a box is whole within the page's width and height. */
  const whole = (box, viewport) => box && box.x >= 0 && box.y >= 0 && box.x + box.width <= viewport.width + 0.5 && box.y + box.height <= viewport.height + 0.5;
  const asked = (page) => page.getByRole('dialog', { name: "Stop maker's turn" });
  /** maker's line in the list of agents at work, opened from the words over the box. */
  const listedLine = async (page) => {
    const pill = page.locator('.channel > .split .agents-pill.busy');
    await shown(pill, 'the words saying an agent is at work');
    await pill.click();
    const line = page.getByRole('dialog', { name: 'Agents of this channel at work' }).getByRole('group', { name: 'maker' });
    await shown(line, "maker's line in the list of agents at work");
    return line;
  };

  // ── At 1280: Stop on the line, asked first, Cancel leaves it ──────────
  const wide = { width: 1280, height: 860 };
  const narrow = { width: 390, height: 844 };
  const page = await opened(wide);
  const phone = await opened(narrow);
  await cli('post', 'general', '@maker make the cart');
  const first = await came();
  await cli('post', 'general', '@maker and the till');
  await stands(2, 'queued');
  let line = await listedLine(page);
  const stop = line.getByRole('button', { name: 'Stop', exact: true });
  await shown(stop, 'Stop on the line of the agent at work');
  expect('Stop beside Ask, after it', (await line.locator('.agents-line-do button').allInnerTexts()).map((one) => one.trim()).join() === 'Ask,Stop,Details');
  await page.screenshot({ path: `${out}/turnstop-1-line.png` });
  await stop.click();
  const dialog = asked(page);
  await shown(dialog, 'Stop to ask first, in a dialog');
  const words = (await dialog.innerText()).replace(/\s+/g, ' ');
  expect(`the dialog to say what it does, got "${words}"`, words.includes("Stop maker's turn?") && words.includes('maker stays, and goes on to what waits for it'));
  expect('the dialog whole on the page at 1280', whole(await dialog.boundingBox(), wide));
  await page.screenshot({ path: `${out}/turnstop-2-asked.png` });
  await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
  await dialog.waitFor({ state: 'detached' });
  expect('Cancel to leave the turn in hand', (await stands(1, 'running')).status === 'running');

  // ── Stop turn: called off, said, the agent kept, the next begun ───────
  line = await listedLine(page);
  await line.getByRole('button', { name: 'Stop', exact: true }).click();
  await asked(page).getByRole('button', { name: 'Stop turn', exact: true }).click();
  await asked(page).waitFor({ state: 'detached' });
  await shown(page.locator('.message', { hasText: 'maker could not answer: Ada called it off' }), 'the channel to say who called it off');
  const ended = await stands(1, 'failed');
  expect(`the turn failed saying who called it off, got "${ended.error}"`, ended.error === 'Ada called it off');
  first.socket.destroy();
  const second = await came();
  await stands(2, 'running');
  const listed = (await cli('agent', 'list')).stdout;
  expect(`maker still active, got ${listed}`, /maker.*active/.test(listed));
  await page.screenshot({ path: `${out}/turnstop-3-called-off.png` });

  // ── At 390: the same, whole on the screen and big enough to touch ─────
  line = await listedLine(phone);
  const small = line.getByRole('button', { name: 'Stop', exact: true });
  const box = await small.boundingBox();
  expect(`the line's Stop whole and big enough to touch at 390, got ${JSON.stringify(box)}`, whole(box, narrow) && box.height >= 36);
  await phone.screenshot({ path: `${out}/turnstop-4-phone-line.png` });
  await small.click();
  await shown(asked(phone), 'Stop to ask first at 390');
  expect('the dialog whole on the screen at 390', whole(await asked(phone).boundingBox(), narrow));
  await phone.screenshot({ path: `${out}/turnstop-5-phone-asked.png` });
  await asked(phone).getByRole('button', { name: 'Stop turn', exact: true }).click();
  await asked(phone).waitFor({ state: 'detached' });
  expect('the second turn called off from the phone', (await stands(2, 'failed')).error === 'Ada called it off');
  second.socket.destroy();

  // ── From maker's menu on the Agents page ──────────────────────────────
  await cli('post', 'general', '@maker and the shelves');
  const third = await came();
  await stands(3, 'running');
  await agentsPage(page, out);
  await openMenu(page, 'maker');
  const item = page.getByRole('menu').getByRole('menuitem', { name: 'Stop turn…', exact: true });
  await shown(item, "Stop turn… in maker's menu while it is at work");
  await page.screenshot({ path: `${out}/turnstop-6-menu.png` });
  await item.click();
  await asked(page).getByRole('button', { name: 'Stop turn', exact: true }).click();
  await asked(page).waitFor({ state: 'detached' });
  expect('the third turn called off from the menu', (await stands(3, 'failed')).error === 'Ada called it off');
  third.socket.destroy();
  // With nothing in hand its menu offers no Stop turn….
  await openMenu(page, 'maker');
  await page.getByRole('menu').getByRole('menuitem', { name: 'History', exact: true }).waitFor();
  expect('no Stop turn… with nothing in hand', (await page.getByRole('menu').getByRole('menuitem', { name: 'Stop turn…' }).count()) === 0);

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [n, page] of pages.entries()) await page.screenshot({ path: `${out}/turnstop-failed-${n}.png` }).catch(() => undefined);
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
