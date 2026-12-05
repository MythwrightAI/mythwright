// Who has a card while the fleet's agents work it, and who is here on it
// (`views/holding.tsx` over `ui/src/holding.ts`, `GET
// /api/board/{project}/holding`; `views/present.tsx` over
// `ui/src/present.ts`).
//
//   DAEMON=../target/debug/factory node scripts/heldby.mjs [out-dir]
//
// A shop with a fleet whose worker and reviewer are the stand-in program
// (`STANDIN`, `crates/hosting/standin`, built with the command line's
// tests: `cargo test -p cli --no-run`), each held where this check
// listens; no agent's real program is started. Ada moves a card to ready:
// while the worker has it its face says "Being worked by shop-worker-1",
// after a reload as well, and its form says it under Assigned to; handed
// on, "Its command is running" while the review's stage runs a command
// for it, then "In review with shop-reviewer-1"; approved and done,
// neither. Then she names the worker on it in its Comments, and it answers:
// the card's face has two faces, and its Comments say "2 members are here",
// which opens to Ada (said something) and the worker (said something,
// follows). A second card, given to the worker, with a label and a
// comment, being worked: its face's foot, whom it is assigned to with
// their face first and Ada's after, who has it, and its labels, each line
// the same way apart, at the usual density, compact and roomy, and at a
// phone's width, nothing of it over anything else. A third card given to
// the worker and talked on by nobody has the worker's face all the same,
// in the same place on its face as the second's; pressing it opens the
// worker and not the card. The environment variables are those of walkthrough.mjs;
// `SHOTS_TO` copies the pictures there.
import { execFile, spawn } from 'node:child_process';
import { access, chmod, copyFile, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:net';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'heldby-data');
const home = join(out, 'heldby-home');

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };

/** A place a stand-in waits at to be let go: it comes, says who it is, and goes on when it is told a line (`held` of the stand-in). */
async function holdAt() {
  const came = [];
  let heard = null;
  const server = createServer((socket) => {
    socket.once('data', () => {
      came.push(socket);
      heard?.();
    });
  });
  await new Promise((listening) => server.listen(0, '127.0.0.1', listening));
  // Waited for as long as the page's own waits are, and then said by what it was waiting for.
  const next = (what) =>
    came.length
      ? Promise.resolve(came.shift())
      : new Promise((there, failed) => {
          const late = setTimeout(() => failed(new Error(`timed out waiting for ${what}`)), 30_000);
          heard = () => {
            heard = null;
            clearTimeout(late);
            there(came.shift());
          };
        });
  return { server, at: `127.0.0.1:${server.address().port}`, next };
}
const work = await holdAt();
const look = await holdAt();
const check = await holdAt();
/** A program that runs the stand-in with these words, each whole: a daemon splits what it is told to run at its spaces. */
async function program(name, words) {
  const path = join(home, name);
  const quoted = words.map((word) => `'${word.replaceAll("'", "'\\''")}'`).join(' ');
  await writeFile(path, `#!/bin/sh\nexec '${standin}' ${quoted}\n`);
  await chmod(path, 0o755);
  return path;
}
const writer = await program('writer', ['swallow', 'held', work.at, 'worker', 'append', 'CHANGES.md', 'changed', 'say', 'I changed it.']);
const critic = await program('critic', ['swallow', 'held', look.at, 'reviewer', 'say', 'It does what the card asks.', 'say', 'DECISION: approve']);

const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `writer=${writer}`, '--command', `critic=${critic}`], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const git = (dir, ...args) => run('git', args, { cwd: dir, env });

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const projects = JSON.parse((await cli('project', 'list', '--json')).stdout);
  const dir = (projects.projects ?? projects).find((one) => one.id === 'shop').path;
  await git(dir, 'init', '--quiet', '.');
  await git(dir, 'config', 'user.name', 'Ada');
  await git(dir, 'config', 'user.email', 'ada@example.com');
  await git(dir, 'commit', '--quiet', '--allow-empty', '-m', 'first');
  await cli('apply', 'std/board', '--project', 'shop', '--param', 'columns=["draft","ready","doing","review","done"]');
  const agents = [
    { title: 'worker', role: 'worker', count: 1, adapter: 'writer' },
    { title: 'reviewer', role: 'reviewer', count: 1, adapter: 'critic', permission: 'read' },
  ];
  const stages = [
    // What its worker reports goes to the channel, as it did before the card was where it went first: who is
    // here on a card is what this looks at, and the worker is here once it is asked there, not before.
    { title: 'work', column: 'ready', does: 'work', role: 'worker', pass: 'review', asks_first: 'channel' },
    { title: 'review', column: 'review', does: 'review', role: 'reviewer', pass: 'done', fail: 'doing', rounds: 2, merge: true },
  ];
  await cli('apply', 'std/fleet', '--project', 'shop', '--param', 'project=shop', '--param', `agents=${JSON.stringify(agents)}`, '--param', `stages=${JSON.stringify(stages)}`, '--param', 'push=false');
  // A command the review's stage runs for a card before anybody looks at it, held here as the agents are.
  await cli('record', 'add', 'shop', 'segments', 'title=Tests', 'stage=review', 'order=5', 'does=std/run', `command=${standin} held ${check.at} check`);
  await cli('board', 'add', 'shop', 'Add a cart', '--body', 'A cart for the shop.');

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
  const shots = [];
  const shoot = async (target, name) => {
    const path = `${out}/heldby-${name}.png`;
    await target.screenshot({ path });
    shots.push(path);
  };
  const signIn = async (context) => {
    const opened = await context.newPage();
    opened.on('pageerror', (err) => problems.push(err.message));
    await opened.goto(url);
    await opened.getByLabel('Email').fill('ada@example.com');
    await opened.getByLabel('Password').fill('correct horse');
    await opened.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await opened.locator('.rail').first().waitFor({ state: 'attached' });
    await opened.evaluate(() => (location.hash = '#/board/shop'));
    return opened;
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await signIn(context);
  const face = (id) => page.locator(`.board .card[data-card="${id}"]`);
  const heldOn = (id) => face(id).locator('.card-held');
  const column = (name) => page.locator('.board .column', { has: page.locator('.column-name > span', { hasText: new RegExp(`^${name}$`) }) });
  /** Waits for a card to be in a column, come to rest there. */
  const restsIn = async (id, name) => {
    await column(name).locator(`.card[data-card="${id}"]`).waitFor();
    await page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'));
  };
  await face('shop-1').waitFor();
  expect('nobody said to have a card nobody has taken', (await heldOn('shop-1').count()) === 0);

  // ── Being worked: its face says by whom, after a reload too, and its form ─
  await cli('board', 'move', 'shop-1', 'ready');
  const worker = await work.next('the worker to be given the card');
  await restsIn('shop-1', 'doing');
  await heldOn('shop-1').filter({ hasText: 'Being worked by shop-worker-1' }).waitFor();
  await shoot(face('shop-1'), '0-worked');
  // The command line says the same, from the same reading.
  const said = (await cli('board', 'holding', 'shop')).stdout;
  expect(`the command line to say the worker has it, got ${JSON.stringify(said)}`, /shop-1\s+is with shop-worker-1 \(lane:shop-1\)/.test(said));
  await page.reload();
  await heldOn('shop-1').filter({ hasText: 'Being worked by shop-worker-1' }).waitFor();
  await face('shop-1').click();
  const drawer = drawerAtRest(page);
  await drawer.locator('.card-held-now', { hasText: 'Being worked by shop-worker-1' }).waitFor();
  await shoot(drawer, '1-worked-form');
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });

  // ── Its command: no agent's, said all the same ───────────────────────────
  worker.write('go\n');
  const tests = await check.next('the command to be run for the card');
  await restsIn('shop-1', 'review');
  await heldOn('shop-1').filter({ hasText: 'Its command is running' }).waitFor();
  await heldOn('shop-1').filter({ hasText: 'Being worked by' }).waitFor({ state: 'detached' });
  await shoot(face('shop-1'), '1-command');

  // ── In review: its face says with whom ───────────────────────────────────
  tests.write('go\n');
  const reviewer = await look.next('the reviewer to be given the card');
  await heldOn('shop-1').filter({ hasText: 'In review with shop-reviewer-1' }).waitFor();
  // Its command over: said no more once the instance that ran it has ended, which is heard apart from the turn.
  await heldOn('shop-1').filter({ hasText: 'Its command' }).waitFor({ state: 'detached' });
  await shoot(face('shop-1'), '2-in-review');

  // ── Done: neither ────────────────────────────────────────────────────────
  reviewer.write('go\n');
  await restsIn('shop-1', 'done');
  await heldOn('shop-1').first().waitFor({ state: 'detached' });

  // ── Named on it, the worker answers: who is here ─────────────────────────
  await face('shop-1').click();
  const tabOf = (name) => drawer.getByRole('tab', { name: new RegExp(`^${name}`) });
  await tabOf('Comments').click();
  expect('nobody said to be here before anybody said anything', (await drawer.locator('.card-here').count()) === 0);
  await drawer.getByLabel('Say something on this card').fill('@shop-worker-1 is anything left to do here?');
  await drawer.getByRole('button', { name: 'Say', exact: true }).click();
  const answering = await work.next('the worker to be asked on the card');
  // Answering, the worker is here already, beside Ada.
  await drawer.locator('.card-here .participants[aria-label="2 members are here"]').waitFor();
  answering.write('go\n');
  await drawer.locator('.journey-spoken', { hasText: 'I changed it.' }).waitFor();
  const here = drawer.locator('.card-here .participants[aria-label="2 members are here"]');
  await here.waitFor();
  const words = (await here.locator(':scope > span').last().innerText()).replace(/\s+/g, ' ').trim();
  expect(`the words "2 members are here" beside two faces, got "${words}"`, words === '2 members are here' && (await here.locator('.faces .avatar').count()) === 2);
  await here.click();
  const list = drawer.getByRole('menu', { name: 'Members here' });
  await list.waitFor();
  const people = (await list.locator('.person .person-said').allInnerTexts()).map((one) => one.replace(/\s+/g, ' ').trim());
  expect(`Ada and the worker listed, each marked as which, got ${JSON.stringify(people)}`, people.length === 2 && people[0] === 'Ada human · you · said something' && people[1].startsWith('shop-worker-1 agent · said something · follows'));
  const wrong = await pageCrowded(page, '.drawer');
  expect(`nothing of the drawer over anything else, got ${wrong.join('; ')}`, wrong.length === 0);
  await shoot(drawer, '3-members');
  await page.keyboard.press('Escape');
  await list.waitFor({ state: 'detached' });
  await page.keyboard.press('Escape');
  // Gone whole, slid away and not only no longer at rest, before the card under it is looked at.
  await page.locator('.drawer').waitFor({ state: 'detached' });
  await page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'));
  const faces = face('shop-1').locator('.card-here-line');
  await faces.waitFor();
  expect(`two faces on its face, got ${await faces.getAttribute('data-here')}`, (await faces.getAttribute('data-here')) === '2' && (await faces.locator('.avatar').count()) === 2);
  // The fleet's bot gave it to its worker as it took it: whom it is assigned to is said, the worker's face counted once.
  expect('whom it is assigned to said on a card the bot gave its worker', (await faces.locator('.card-assigned-said').count()) === 1);
  await shoot(face('shop-1'), '4-faces');

  // ── A face's foot: whom it is given to, who has it, who talks, its labels ─
  await cli('board', 'add', 'shop', 'Add a till', '--label', 'checkout');
  await cli('board', 'give', 'shop-2', 'shop-worker-1');
  await cli('record', 'comment', 'shop-2', 'The till takes cards as well as cash.');
  await cli('board', 'move', 'shop-2', 'ready');
  const till = await work.next('the worker to be given the second card');
  await restsIn('shop-2', 'doing');
  const foot = face('shop-2');
  await foot.locator('.card-held', { hasText: 'Being worked by shop-worker-1' }).waitFor();
  await foot.locator('.card-here-line .card-faces').waitFor();
  await foot.locator('.card-assigned', { hasText: 'Assigned to' }).first().waitFor();
  const first = await foot.locator('.card-here-line > .card-face').first().getAttribute('data-actor');
  expect(`the assignee's face first on the line, got ${first}`, first === 'agent:shop-worker-1');
  expect('the assignee counted once, Ada after them', (await foot.locator('.card-here-line').getAttribute('data-here')) === '2');
  await foot.locator('.card-tags').waitFor();
  /** The gaps between the lines of the face's foot, top to bottom, in pixels. */
  const gaps = () =>
    foot.evaluate((card) => {
      const lines = [...card.querySelectorAll(':scope > .row > .card-here-line, :scope > .row > .card-held, :scope > .row > .card-tags')];
      const boxes = lines.map((line) => line.getBoundingClientRect());
      return boxes.slice(1).map((box, at) => Math.round((box.top - boxes[at].bottom) * 10) / 10);
    });
  for (const [density, called] of [
    ['1', 'usual'],
    ['0.8', 'compact'],
    ['1.25', 'roomy'],
  ]) {
    await page.evaluate((value) => document.documentElement.style.setProperty('--density', value), density);
    const between = await gaps();
    // The labels stand further from the line over them than the other lines do (6px and 4px more, by the density).
    const want = [6 * Number(density), 10 * Number(density)];
    expect(`three lines in the foot at ${called} density, ${want.join('px and ')}px apart, got ${JSON.stringify(between)}`, between.length === 2 && between.every((gap, at) => Math.abs(gap - want[at]) <= 1));
    const crowded = await pageCrowded(page, `.board .card[data-card="shop-2"]`);
    expect(`nothing of the card over anything else at ${called} density, got ${crowded.join('; ')}`, crowded.length === 0);
    await shoot(foot, `5-foot-${called}`);
  }
  await page.evaluate(() => document.documentElement.style.removeProperty('--density'));

  // ── A card given to the same agent and talked on by nobody: the face all the same, in the same place ─
  await cli('board', 'add', 'shop', 'Count the till');
  await cli('board', 'give', 'shop-3', 'shop-worker-1');
  const quiet = face('shop-3');
  await quiet.locator('.card-here-line > .card-face[data-actor="agent:shop-worker-1"]').waitFor();
  expect('only the assignee on a card nobody talked on', (await quiet.locator('.card-here-line').getAttribute('data-here')) === '1');
  /** Where the assignee's face is on a card, from the card's left and from the top of its line. */
  const placed = (card) =>
    card.evaluate((one) => {
      const [box, line, at] = [one.getBoundingClientRect(), one.querySelector('.card-here-line').getBoundingClientRect(), one.querySelector('.card-here-line > .card-face').getBoundingClientRect()];
      return { left: Math.round(at.left - box.left), top: Math.round(at.top - line.top), width: Math.round(at.width) };
    });
  const [talked, untalked] = [await placed(foot), await placed(quiet)];
  expect(`the assignee's face in the same place on both cards, got ${JSON.stringify({ talked, untalked })}`, JSON.stringify(talked) === JSON.stringify(untalked) && talked.width > 0);
  await quiet.locator('.card-here-line > .card-face').click();
  const opened = drawerAtRest(page);
  await opened.locator('.drawer-head h2', { hasText: /^shop-worker-1$/ }).waitFor();
  expect('the face opened the worker and not the card', (await opened.locator('form.card-form').count()) === 0);
  await shoot(quiet, '5-quiet');
  await page.keyboard.press('Escape');
  await page.locator('.drawer').waitFor({ state: 'detached' });

  // ── At a phone's width ───────────────────────────────────────────────────
  const small = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: process.env.SCHEME ?? 'dark' });
  const phone = await signIn(small);
  const onPhone = phone.locator('.board .card[data-card="shop-2"]');
  await onPhone.locator('.card-held', { hasText: 'Being worked by shop-worker-1' }).waitFor();
  await onPhone.scrollIntoViewIfNeeded();
  const box = await onPhone.boundingBox();
  expect(`the card within the phone's width, at ${JSON.stringify(box)}`, box && box.x >= 0 && box.x + box.width <= 390.5);
  const crowded = await pageCrowded(phone, `.board .card[data-card="shop-2"]`);
  expect(`nothing of the card over anything else on a phone, got ${crowded.join('; ')}`, crowded.length === 0);
  await onPhone.screenshot({ path: `${out}/heldby-6-phone.png` });
  shots.push(`${out}/heldby-6-phone.png`);
  till.write('go\n');

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  if (process.env.SHOTS_TO) for (const shot of shots) await copyFile(shot, join(process.env.SHOTS_TO, shot.slice(out.length + 1)));
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/heldby-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const hold of [work, look, check]) hold.server.close();
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
