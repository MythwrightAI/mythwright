// What follows a channel's invitations in the client (card 1349).
//
//   DAEMON=../target/debug/factory node scripts/uninvited.mjs [out-dir]
//
// Ada owns the factory and makes `porch`, which asks first; Nell has an
// account. Ada invites Nell; on Nell's page the inbox line's page offers
// Decline, which she presses: the page says she declined, and Ada's inbox
// has a line headed Declined that says so, whose page says what came of it
// with nothing to press, and Ada's tab lists Nell no longer. Invited again,
// Nell is listed with Remove, which Ada presses. Two invitations to
// register name `porch`, one alone and one with `general` too: Ada's tab
// lists both by email under Invited to register, inside the Tools panel at
// 1280, 1000 and 800 wide. Remove takes `porch` from the one that names
// `general` too, which still waits in `general`, and withdraws the one that
// names `porch` alone, which nobody registers with since.
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'uninvited-data');
const home = join(out, 'uninvited-home');
const hers = join(out, 'uninvited-home-nell');
const kits = join(out, 'uninvited-home-kit');

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers, kits]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers, kits]) await mkdir(dir, { recursive: true });
// The daemon and each command line are given a home of their own, so that nothing here reads or writes what a
// factory already on this machine keeps.
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
const kit = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(kits) });
const codeOf = (said) => said.stdout.split('\n')[0].replace('invitation code: ', '').trim();

let failed = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', codeOf(await cli('invite', 'nell@example.com')));
  await cli('channel', 'create', 'general');
  await cli('channel', 'add', 'general', 'Nell');
  await cli('channel', 'create', 'porch');
  await cli('channel', 'invitations', 'porch', 'asked');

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
  const row = (one, called) =>
    one.getByRole('navigation', { name: 'Channels' }).locator('.grouped-channel', { has: one.locator('.nav-item .truncate', { hasText: new RegExp(`^${called}$`) }) });
  const invitations = (one) => one.locator('.context .channel-invitations');
  /** Somebody's page, signed in, with `channel` open and the Channel tab of the Tools panel showing. */
  const opened = async (email, channel) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const one = await context.newPage();
    pages.push(one);
    one.setDefaultTimeout(20_000);
    one.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await one.goto(url);
    await one.getByLabel('Email').fill(email);
    await one.getByLabel('Password').fill('correct horse');
    await one.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await one.locator('.rail').waitFor();
    await showChannel(one, channel);
    return one;
  };
  const showChannel = async (one, channel) => {
    const rail = one.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
    await unfoldChannels(one);
    await row(one, channel).locator('.nav-item').first().click();
    await one.getByRole('heading', { name: `# ${channel}` }).waitFor();
    if ((await one.locator('.context').count()) === 0) await one.getByRole('button', { name: 'Expand the tools panel' }).click();
    await toolsAtRest(one).waitFor();
    const tab = one.locator('.context').getByRole('tab', { name: /^Channel\b/ });
    if ((await tab.getAttribute('aria-selected')) !== 'true') await tab.click();
    await invitations(one).waitFor();
  };
  /** The line of `one`'s inbox of a channel's invitation that says `words`, the inbox showing. */
  const inboxLine = async (one, words) => {
    await one.locator('.rail .rail-inbox').click();
    const line = one.getByRole('navigation', { name: 'Inbox' }).locator('.inbox-line[data-kind="invited"]', { hasText: words });
    await line.waitFor();
    return line;
  };

  const page = await opened('ada@example.com', 'porch');
  const theirs = await opened('nell@example.com', 'general');

  // ── Decline: Nell declines on her line's page, and Ada, who invited her, is told ───────────────
  await cli('channel', 'invite', 'porch', 'Nell');
  const listedNell = invitations(page).locator('.channel-invited-line[data-invitation]', { hasText: 'Nell' });
  await listedNell.waitFor();
  const asking = await inboxLine(theirs, 'invited you to #porch');
  await asking.locator('.inbox-open').click();
  const asked = theirs.locator('.inbox-invitation');
  await asked.getByRole('button', { name: 'Decline' }).click();
  await theirs.locator('.inbox-invitation[data-status="declined"]').waitFor();
  expect('her page to say she declined, with nothing to press', (await asked.innerText()).includes('You declined the invitation to #porch.') && (await asked.getByRole('button').count()) === 0);
  await theirs.screenshot({ path: `${out}/uninvited-1-declined.png` });
  await listedNell.waitFor({ state: 'detached' });
  const told = await inboxLine(page, 'Nell declined your invitation to #porch');
  expect('the line to be headed Declined', (await told.locator('.inbox-from').innerText()).trim() === 'Declined');
  await page.screenshot({ path: `${out}/uninvited-2-told.png` });
  await told.locator('.inbox-open').click();
  const came = page.locator('.inbox-invitation[data-status="declined"]');
  await came.waitFor();
  expect('its page to say Nell declined, with nothing to press', (await came.innerText()).includes('Nell declined the invitation to #porch.') && (await came.getByRole('button').count()) === 0);
  const nothing = await nell('inbox');
  expect(`Nell not to be told of her own declining, got ${nothing.stdout}`, !nothing.stdout.includes('declined'));

  // ── Remove: invited again, Nell is listed with Remove, which Ada presses ───────────────────
  await showChannel(page, 'porch');
  await cli('channel', 'invite', 'porch', 'Nell');
  await listedNell.waitFor();
  await listedNell.getByRole('button', { name: 'Remove' }).click();
  await listedNell.waitFor({ state: 'detached' });
  const waiting = JSON.parse((await cli('api', 'GET', '/api/channels/porch/invitations')).stdout);
  expect(`no invitation of a person to wait, got ${JSON.stringify(waiting.invitations)}`, waiting.invitations.length === 0);

  // ── Invited to register: listed by email, inside the panel at three widths ───────────────
  const alone = codeOf(await cli('channel', 'invite', 'porch', '--email', 'kit@example.com'));
  await cli('invite', 'lee@example.com', '--channel', 'porch', '--channel', 'general');
  const registering = invitations(page).locator('.channel-registering');
  const kitLine = registering.locator('.channel-registering-line', { hasText: 'kit@example.com' });
  const leeLine = registering.locator('.channel-registering-line', { hasText: 'lee@example.com' });
  await kitLine.waitFor();
  await leeLine.waitFor();
  expect('the list to be called Invited to register', (await registering.getAttribute('aria-label')) === 'Invited to register');
  expect('each to say who invited them', (await kitLine.innerText()).includes('to register, invited by Ada'));
  // What Remove says of itself: its title, held as `data-title` while the pointer rests on it and the client says it (`tips.ts`).
  const titled = (line) => line.getByRole('button', { name: 'Remove' }).evaluate((button) => button.getAttribute('title') ?? button.getAttribute('data-title') ?? '');
  expect("Remove's title to say what it does", (await titled(kitLine)).includes('names #porch alone') && (await titled(leeLine)).startsWith('Take #porch from'));
  for (const width of [1280, 1000, 800]) {
    await page.setViewportSize({ width, height: 860 });
    await toolsAtRest(page).waitFor();
    const crowded = await pageCrowded(page, '.context');
    expect(`at ${width} wide nothing of the Tools panel over anything else, got ${crowded.join('; ')}`, crowded.length === 0);
    // By the boxes as they settle: the panel slides to its place as the window narrows.
    const inside = () => {
      const panel = document.querySelector('.context')?.getBoundingClientRect();
      const lines = [...document.querySelectorAll('.context .channel-registering-line')];
      return (
        panel &&
        lines.length === 2 &&
        lines.every((line) => {
          const box = line.getBoundingClientRect();
          const button = line.querySelector('button')?.getBoundingClientRect();
          return box.left >= panel.left - 0.5 && box.right <= panel.right + 0.5 && button && button.width > 0 && button.right <= box.right + 0.5 && button.left >= box.left;
        })
      );
    };
    await registering.scrollIntoViewIfNeeded();
    const settled = await page.waitForFunction(inside, null, { timeout: 5_000 }).then(
      () => true,
      () => false,
    );
    const boxes = await page.evaluate(() => [document.querySelector('.context'), ...document.querySelectorAll('.context .channel-registering-line, .context .channel-registering-line button')].map((one) => JSON.stringify(one.getBoundingClientRect())));
    expect(`at ${width} wide each line and its Remove inside the panel, got ${boxes.join(' ')}`, settled);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`at ${width} wide nothing scrolling sideways, got ${sideways}px`, sideways <= 0);
    await page.screenshot({ path: `${out}/uninvited-3-registering-${width}.png` });
  }
  await page.setViewportSize({ width: 1280, height: 860 });

  // ── Remove takes porch from Lee's, which still waits in general, and withdraws Kit's ────────
  await leeLine.getByRole('button', { name: 'Remove' }).click();
  await leeLine.waitFor({ state: 'detached' });
  await page.locator('.toast', { hasText: 'Registering no longer brings lee@example.com into #porch' }).waitFor();
  const general = JSON.parse((await cli('api', 'GET', '/api/channels/general/invitations')).stdout);
  expect(`Lee's to wait in general still, got ${JSON.stringify(general.registering)}`, general.registering.some((one) => one.email === 'lee@example.com'));
  await kitLine.getByRole('button', { name: 'Remove' }).click();
  await kitLine.waitFor({ state: 'detached' });
  await page.locator('.toast', { hasText: 'The invitation to register of kit@example.com is withdrawn' }).waitFor();
  expect('nothing under Invited to register', (await registering.count()) === 0);
  const refused = await kit('register', '--email', 'kit@example.com', '--name', 'Kit', '--password', 'correct horse', '--invite', alone).then(
    () => null,
    (err) => err,
  );
  expect('nobody to register with the one withdrawn', refused !== null);

  console.log("uninvited: Decline is told to whoever invited, Remove withdraws an invitation, and invitations to register are listed with their channel, inside the panel, and have the channel taken from them");
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [index, one] of pages.entries()) await one.screenshot({ path: `${out}/uninvited-failed-${index}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers, kits]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
