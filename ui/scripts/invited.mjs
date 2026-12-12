// A channel's invitations in the client (card 278).
//
//   DAEMON=../target/debug/factory node scripts/invited.mjs [out-dir]
//
// Ada owns the factory and makes `porch`; Nell has an account. In the
// Channel tab of the Tools panel Ada, who manages `porch`, chooses that its
// invitations are Asked first (a choice nobody else is offered: Nell reads
// the words). In the one dialog, Add or invite channel member, the person
// part's button says Invite Nell; pressed, Nell is invited and not in it,
// and the tab lists her as invited with Remove. An invitation to register
// made there says registering asks them to join `porch`, and Pia, who
// registers with it from a terminal, has a line in her inbox that asks.
// On Nell's page the inbox has a line headed Invitation; pressed, its page
// says who invited her, with Accept and Decline; Accept brings her into
// `porch`, which she reads among her channels from then, the line saying
// so with nothing to press, and Ada's tab no longer lists her as invited.
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openAdding, pickLine, shownForm } from './adding.mjs';
import { toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'invited-data');
const home = join(out, 'invited-home');
const hers = join(out, 'invited-home-nell');
const pias = join(out, 'invited-home-pia');

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers, pias]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers, pias]) await mkdir(dir, { recursive: true });
// The daemon and each command line are given a home of their own, so that nothing here reads or writes what a
// factory already on this machine keeps.
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
const pia = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(pias) });

let failed = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('channel', 'create', 'general');
  await cli('channel', 'add', 'general', 'Nell');
  await cli('channel', 'create', 'porch');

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

  const page = await opened('ada@example.com', 'porch');
  const theirs = await opened('nell@example.com', 'general');

  // ── How porch's invitations go: Ada manages it and chooses; Nell, who manages nothing, reads the words ──
  const way = invitations(page).getByLabel('Invitations', { exact: true });
  expect('the choice to say Added straight away as a channel is made', (await way.inputValue()) === 'added');
  expect('Nell to read the words of general, with no choice', (await invitations(theirs).locator('select').count()) === 0 && (await invitations(theirs).innerText()).includes('Added straight away'));
  await way.selectOption('asked');
  await page.waitForFunction(() => document.querySelector('.context .channel-invitations select')?.value === 'asked' && document.querySelector('.context .channel-invitations p')?.textContent.includes('joins once they accept'));
  const kept = JSON.parse((await cli('api', 'GET', '/api/channels/porch')).stdout);
  expect(`the daemon to hold that porch asks first, got ${JSON.stringify(kept.asks_first)}`, kept.asks_first === true);

  // ── The dialog: the person part's button says Invite, and Nell is invited, not in it ──────────
  let dialog = await openAdding(page);
  await pickLine(dialog, 'A person');
  const form = shownForm(dialog);
  await form.locator('.add-person-line[data-actor] input').first().check();
  const invite = dialog.getByRole('button', { name: 'Invite Nell', exact: true });
  await invite.waitFor();
  await page.screenshot({ path: `${out}/invited-1-dialog.png` });
  await invite.click();
  await dialog.waitFor({ state: 'detached' });
  const listed = invitations(page).locator('.channel-invited-line', { hasText: 'Nell' });
  await listed.waitFor();
  expect('Nell to be listed as invited by Ada, with Remove', (await listed.innerText()).includes('invited by Ada') && (await listed.getByRole('button', { name: 'Remove' }).count()) === 1);
  const members = JSON.parse((await cli('api', 'GET', '/api/channels/porch')).stdout).members.map((one) => one.name);
  expect(`Nell not to be in porch yet, got ${members.join(', ')}`, !members.includes('Nell'));

  // ── An invitation to register made in the dialog names porch; whoever registers with it is asked ─────
  dialog = await openAdding(page);
  await pickLine(dialog, 'A person');
  await dialog.getByRole('button', { name: 'Make an invitation' }).click();
  const shown = dialog.locator('.invite-code');
  await shown.waitFor();
  const said = await dialog.locator('.invited-person').innerText();
  expect(`the dialog to say registering asks them to join porch, got "${said}"`, said.includes('asked in their inbox to join #porch'));
  const theCode = (await shown.innerText()).trim();
  await dialog.locator('.modal-foot').getByRole('button', { name: /^(Done|Cancel)$/ }).click();
  await pia('register', '--email', 'pia@example.com', '--name', 'Pia', '--password', 'correct horse', '--invite', theCode);
  const hersListed = (await pia('inbox')).stdout;
  expect(`Pia's inbox to ask her into porch, got ${hersListed}`, hersListed.includes('invited you to #porch'));

  // ── Nell's inbox: the line asks; its page offers Accept and Decline; Accept brings her in ───────
  await theirs.locator('.rail .rail-inbox').click();
  const line = theirs.getByRole('navigation', { name: 'Inbox' }).locator('.inbox-line[data-kind="invited"]', { hasText: 'invited you to #porch' });
  await line.waitFor();
  expect('the line to be headed Invitation', (await line.locator('.inbox-from').innerText()).trim() === 'Invitation');
  await theirs.screenshot({ path: `${out}/invited-2-inbox.png` });
  await line.locator('.inbox-open').click();
  const asked = theirs.locator('.inbox-invitation');
  await asked.waitFor();
  expect('the page to say Ada invited her', (await asked.innerText()).includes('Ada invited you to #porch'));
  expect('Accept and Decline on its page', (await asked.getByRole('button', { name: 'Accept' }).count()) === 1 && (await asked.getByRole('button', { name: 'Decline' }).count()) === 1);
  await theirs.screenshot({ path: `${out}/invited-3-page.png` });
  await asked.getByRole('button', { name: 'Accept' }).click();
  await theirs.locator('.inbox-invitation[data-status="accepted"]').waitFor();
  expect('the page to say she is in porch, with nothing to accept', (await asked.innerText()).includes('You accepted, and are in #porch.') && (await asked.getByRole('button', { name: 'Accept' }).count()) === 0);
  await asked.getByRole('button', { name: 'Open #porch' }).click();
  await theirs.getByRole('heading', { name: '# porch' }).waitFor();
  await theirs.screenshot({ path: `${out}/invited-4-in.png` });
  // Ada's tab follows: Nell is invited no longer.
  await listed.waitFor({ state: 'detached' });

  console.log("invited: a channel's invitations go as its managers choose, Invite in the dialog keeps an invitation, an invitation to register brings the channel's ask, and Accept on the inbox line's page brings the invitee in");
  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [index, one] of pages.entries()) await one.screenshot({ path: `${out}/invited-failed-${index}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers, pias]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
