// A council's seats beyond the agents named (card 1334): drawn ones in the add dialog, what lets each seat see past
// it on the council's card, and a blind council's seat channels under it in the side panel.
//
//   DAEMON=../target/debug/factory node scripts/councilseats.mjs [out-dir]
//
// Ada owns the factory, started with no walls. Shop has a channel, #shop, with ann and bo in it, and cy, a
// reviewer who holds private:councils and is in no channel. From Add or invite channel member she picks A council,
// checks ann and bo and presses One of those checked: the seat says "one of ann and bo", and neither is checked any
// more; she adds Any reviewer from the roles, and chooses how a drawn seat is chosen, Each in turn. Added, the
// council's settings are the two drawn seats and that pick. Its line under #shop pressed, its card in the Tools
// panel says per seat what lets each agent see past its seat: ann and bo read #shop and have no wall; cy holds
// private:councils and has no wall. Two channels kept to her, called as the council's seat channels are
// (`@review in #shop · ann`, `· bo`), are drawn under the council in the Channels panel, each by its agent with
// its lock, one line of the tree running down to them from the council's name (card 1565), and not among the
// project's channels; pressed, one opens; a kept channel of another name stays among
// them. Nothing of the dialog lies over anything else at the desk's width or a phone's. The environment variables
// are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openAdding, pickLine } from './adding.mjs';
import { pageCrowded } from './crowded.mjs';
import { sideSettled, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'councilseats-data');
const home = join(out, 'councilseats-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('channel', 'create', 'shop', '--project', 'shop');
  for (const agent of ['ann', 'bo']) await cli('agent', 'add', agent, '--project', 'shop', '--channel', 'shop', '--template', 'helper', '--yes');
  const cy = { name: 'cy', adapter: 'builtin', project: 'shop', role: 'reviewer', scopes: ['channels', 'private:councils'] };
  await cli('api', 'POST', '/api/agents', '--body', JSON.stringify(cy));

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
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  // #shop, from the Channels panel by the rail, with what is under each branch unfolded, as a person finds it.
  const shop = async (page, tap = false) => {
    const press = (locator) => (tap ? locator.tap() : locator.click());
    if (!(await page.locator('.rail').isVisible())) await press(page.getByRole('button', { name: 'Expand the side panel', exact: true }));
    await sideSettled(page);
    const rail = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await press(rail);
    await unfoldChannels(page);
    await press(page.locator('.nav').getByText('shop', { exact: true }).first());
    await page.locator('.channel .view-head h1', { hasText: 'shop' }).waitFor();
  };
  const apart = async (page, within, what) => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing over anything else ${what}, got ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };

  // ── Seats drawn each session, from the add dialog ───────────────────────────
  const page = await signedIn({ viewport: { width: 1280, height: 860 } });
  await shop(page);
  const dialog = await openAdding(page);
  await pickLine(dialog, 'A council');
  const form = dialog.locator('.add-council');
  await form.waitFor();
  const seat = (name) => form.locator('.council-seats label', { hasText: name }).getByRole('checkbox');
  const among = form.getByRole('button', { name: 'One of those checked', exact: true });
  expect('One of those checked not pressable with fewer than two checked', await among.isDisabled());
  await seat('ann').check();
  await seat('bo').check();
  await among.click();
  const drawn = form.locator('.council-drawn-seat .grow');
  await drawn.first().waitFor();
  expect(`a seat drawn among ann and bo, got ${await drawn.allInnerTexts()}`, (await drawn.allInnerTexts()).join() === 'one of ann and bo');
  expect('ann and bo no longer seated each on their own', !(await seat('ann').isChecked()) && !(await seat('bo').isChecked()));
  const roles = form.locator('.council-drawn-add select');
  const offered = await roles.locator('option').allInnerTexts();
  expect(`the role of an agent here offered, got ${offered}`, offered.includes('Any reviewer'));
  await roles.selectOption('reviewer');
  await page.waitForFunction(() => document.querySelectorAll('.add-council .council-drawn-seat').length === 2);
  expect(`and any reviewer, got ${await drawn.allInnerTexts()}`, (await drawn.allInnerTexts()).join() === 'one of ann and bo,any reviewer');
  await form.locator('label', { hasText: 'How a drawn seat is chosen' }).locator('select').selectOption('turn');
  await form.locator('label', { hasText: 'Where each answers' }).locator('select').selectOption('no');
  const add = form.getByRole('button', { name: 'Add council', exact: true });
  expect('Add council pressable with drawn seats alone', !(await add.isDisabled()));
  await apart(page, '.modal', 'in the dialog at the desk');
  await page.screenshot({ path: `${out}/councilseats-1-drawn.png` });
  await add.click();
  await dialog.waitFor({ state: 'detached' });
  const { stdout } = await cli('bots', '--json');
  const council = JSON.parse(stdout).bots.find((one) => one.actor === 'council:review');
  expect(`the council applied with the drawn seats and the pick, got ${JSON.stringify(council?.settings)}`, council?.settings?.seats?.join() === 'among:ann bo,role:reviewer' && council?.settings?.pick === 'turn');

  // ── What lets each seat see past it, on the council's card ──────────────────
  const line = page.locator('.nav .nav-who.council', { hasText: 'review' });
  await line.waitFor();
  await line.click();
  const card = toolsAtRest(page).locator('.council-seen');
  await card.locator('.council-past').waitFor();
  const past = async (agent) => card.locator(`.council-past li[data-agent="${agent}"]`).first().innerText();
  for (const agent of ['ann', 'bo']) {
    const said = await past(agent);
    expect(`${agent} reading #shop and having no wall, got "${said}"`, said.includes('reads #shop') && said.includes('has no wall') && !said.includes('private:councils'));
  }
  const hers = await past('cy');
  expect(`cy holding private:councils, got "${hers}"`, hers.includes('holds private:councils') && hers.includes('has no wall'));
  const seats = await card.locator('.council-past-who').allInnerTexts();
  expect(`a line for each seat, got ${seats}`, seats.join() === 'one of ann and bo,any reviewer');
  await apart(page, '.council-seen', 'in the card at the desk');
  await page.screenshot({ path: `${out}/councilseats-2-past.png` });

  // ── A blind council's seat channels, under it in the side panel ─────────────
  for (const agent of ['ann', 'bo']) await cli('channel', 'create', `@review in #shop · ${agent}`, '--project', 'shop', '--kept');
  await cli('channel', 'create', 'Pay review', '--project', 'shop', '--kept');
  await unfoldChannels(page);
  const under = page.locator('.nav .seat-channels .seat-channel');
  await page.waitForFunction(() => document.querySelectorAll('.nav .seat-channels .seat-channel').length === 2, null, { timeout: 10_000 });
  expect(`ann's and bo's seat channels under the council, got ${await under.allInnerTexts()}`, (await under.allInnerTexts()).map((one) => one.trim()).join() === 'ann,bo');
  expect('each with its lock', (await under.locator('.kept-lock').count()) === 2);
  // Under the council's line, in #shop's Councils.
  const nested = await page.evaluate(() => {
    const seats = document.querySelector('.nav .seat-channels');
    const council = [...document.querySelectorAll('.nav .nav-who.council')].find((one) => one.textContent?.includes('review'));
    return !!seats && !!council && council.parentElement === seats.parentElement && council.nextElementSibling === seats;
  });
  expect('the seat channels drawn just under the council', nested);
  // One line of the tree runs down from the council's name to its first seat, not two side by side (card 1565): the
  // lines are the tree's rules (a pseudo-element's left border), counted by their boxes where they pass between the
  // middle of the council's line and the middle of its first seat's, right of the line that comes to the council.
  const linesOf = (at) => at.evaluate(() => {
    const council = [...document.querySelectorAll('.nav .nav-who.council')].find((one) => one.textContent?.includes('review'));
    const seat = document.querySelector('.nav .seat-channels .seat-channel');
    if (!council || !seat) return [];
    const from = council.getBoundingClientRect();
    const to = seat.getBoundingClientRect();
    const [top, bottom] = [from.top + from.height / 2 + 1, to.top + to.height / 2 - 1];
    const found = new Set();
    for (const one of document.querySelectorAll('.nav *')) {
      for (const pseudo of ['::before', '::after']) {
        const style = getComputedStyle(one, pseudo);
        if (style.content === 'none' || style.position !== 'absolute' || !(parseFloat(style.borderLeftWidth) > 0)) continue;
        const box = one.getBoundingClientRect();
        const x = box.left + parseFloat(style.left);
        const y = box.top + parseFloat(style.top);
        const height = parseFloat(style.height);
        if (y < bottom && y + height > top && x > from.left - 12 && x < to.left) found.add(Math.round(x));
      }
    }
    return [...found];
  });
  const desk = await linesOf(page);
  await page.locator('.nav').screenshot({ path: `${out}/councilseats-3-lines-desk.png` });
  expect('no seat channel among the project’s channels', (await page.locator('.nav').getByText('@review in #shop · ann', { exact: true }).count()) === 0);
  await page.locator('.nav').getByText('Pay review', { exact: true }).first().waitFor();
  await page.screenshot({ path: `${out}/councilseats-3-side-panel.png` });
  await under.filter({ hasText: 'ann' }).locator('button').click();
  await page.locator('.channel .view-head h1', { hasText: '@review in #shop · ann' }).waitFor();

  // ── A phone's width, by touch ───────────────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await shop(phone, true);
  const small = await openAdding(phone, { tap: true });
  await pickLine(small, 'A council');
  await small.locator('.add-council .council-drawn').waitFor();
  await apart(phone, '.modal', "in the dialog at a phone's width");
  await phone.screenshot({ path: `${out}/councilseats-4-phone.png` });
  // The same lines at a phone's width, in the side panel brought back over the page.
  await phone.keyboard.press('Escape');
  await small.waitFor({ state: 'detached' });
  if (!(await phone.locator('.rail').isVisible())) await phone.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
  await sideSettled(phone);
  await phone.locator('.nav .seat-channels .seat-channel').first().waitFor();
  await phone.locator('.nav .seat-channels').scrollIntoViewIfNeeded();
  // A card about whoever the press came to rest over is put away first, so that the picture is of the tree.
  await phone.mouse.move(1, 1);
  await phone.locator('.who-card').waitFor({ state: 'detached' });
  const small390 = await linesOf(phone);
  // The council's group, from its fold to its last seat, as a picture of its own.
  const around = await phone.evaluate(() => {
    const nav = document.querySelector('.nav').getBoundingClientRect();
    const seats = document.querySelector('.nav .seat-channels').getBoundingClientRect();
    return { x: nav.left, y: Math.max(0, seats.top - 90), width: nav.width, height: seats.bottom - seats.top + 100 };
  });
  await phone.screenshot({ path: `${out}/councilseats-5-lines-phone.png`, clip: around });
  expect(`one line from the council to its first seat at the desk, got ${desk.length} at ${desk}`, desk.length === 1);
  expect(`one line from the council to its first seat at a phone's width, got ${small390.length} at ${small390}`, small390.length === 1);

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
