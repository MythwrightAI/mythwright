// Groups at the door and on view (card 1065, `views/heldby.tsx` over
// `src/heldby.ts`). The owner adds an agent from the Agents tab's dialog,
// choosing a group there (and confirming it's them, since putting
// somebody in a group hands power on), and invites one from outside from
// the same dialog in it too; the agent's line says the group,
// and its permissions pressed there, and its details beside a channel,
// say the group gives it `search` and that leaving it takes that. The owner invites a person from Members'
// People with another group chosen; once she registers, her line says the
// group and her details say which group gives what. A group the owner
// does not hold all of would be closed in the dialog. Nothing of the
// dialog, the list or the details is over anything else or scrolls
// sideways, at 1280 and at a phone's 390 (`groupsdoor-*.png`).
//
//   DAEMON=../target/debug/factory node scripts/groupsdoor.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { confirmItsYou } from './confirming.mjs';
import { toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'groupsdoor-data');
const home = join(out, 'groupsdoor-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

let failed = null;
/** The owner's page, pictured as it stood where the check failed. */
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await cli('group', 'make', 'Reviewers', '--scope', 'search');
  await cli('group', 'make', 'Deploys', '--scope', 'environments:secrets');
  await cli('channel', 'create', 'studio');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  /** Nothing within `what` over anything else, and the page not scrolling sideways, at the width it is. */
  const tidy = async (what, width) => {
    const wrong = await pageCrowded(page, what);
    expect(`nothing of ${what} over anything else at ${width}: ${wrong.join('; ')}`, wrong.length === 0);
    const wide = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`the page not to scroll sideways at ${width}, got ${wide}px`, wide <= 0);
  };

  // ---- The Agents tab's dialog: a group chosen, closed where it is not the owner's to give ---------------
  /** The dialog that adds an agent this factory runs, opened from the Agents tab. */
  const dialogAt = async (width, height) => {
    await page.setViewportSize({ width, height });
    await page.goto(`${url}/agents`);
    await page.getByRole('button', { name: 'Add or invite an agent' }).click();
    const modal = page.locator('.modal.add-or-invite');
    await modal.waitFor();
    await modal.getByText('An agent run here', { exact: true }).click();
    const picked = modal.locator('.groups-pick');
    await picked.waitFor();
    return { modal, picked };
  };
  const { modal, picked } = await dialogAt(1280, 860);
  const offered = await picked.locator('.groups-pick-one').evaluateAll((all) => all.map((one) => one.dataset.group));
  expect(`both groups offered, by name, got ${offered}`, offered.join(',') === 'Deploys,Reviewers');
  await picked.getByText('search', { exact: true }).waitFor();
  await modal.getByLabel('Name', { exact: true }).fill('checker');
  await picked.locator('.groups-pick-one[data-group="Reviewers"] input').check();
  await tidy('.modal', 1280);
  await page.screenshot({ path: `${out}/groupsdoor-0-dialog-1280.png` });
  await modal.getByRole('button', { name: 'Add agent', exact: true }).click();
  // Putting it in a group hands power on: the owner confirms it's her, and the add is asked once more.
  await confirmItsYou(page, { password: 'correct horse' });
  await modal.waitFor({ state: 'detached' });
  const line = page.locator('.agent-line[data-agent="checker"]');
  await line.locator('.held-groups-line[data-groups="Reviewers"]').waitFor();
  /** The agent's permissions pressed on its line: the whole by area, and which group gives what. */
  const permissions = async (width) => {
    const may = page.locator('.agent-line[data-agent="checker"] button.agent-may');
    const said = await may.getAttribute('aria-label');
    expect(`its permissions in a few words to say its group, got "${said}"`, said === 'Permissions of checker: nothing, and by Reviewers');
    await may.click();
    const panel = page.getByRole('dialog', { name: 'Permissions of checker' });
    const from = (await panel.locator('.held-by tr[data-scope="search"] td').innerText()).trim();
    expect(`search said in the permissions to be given by Reviewers at ${width}, got "${from}"`, from === 'Reviewers');
    await panel.locator('.held-by-group[data-group="Reviewers"]').getByText('Leaving it takes search.').waitFor();
    const box = await panel.boundingBox();
    expect(`the permissions inside the window at ${width}, got ${JSON.stringify(box)}`, box !== null && box.x >= 0 && box.x + box.width <= width + 1);
    const wrong = await pageCrowded(page, '.agent-holds');
    expect(`nothing of the permissions over anything else at ${width}: ${wrong.join('; ')}`, wrong.length === 0);
    await panel.locator('.held-by').evaluate((one) => one.scrollIntoView({ block: 'center' }));
    return panel;
  };
  // One from outside, invited from the same dialog, is put in the group chosen there too.
  await page.getByRole('button', { name: 'Add or invite an agent' }).click();
  const outside = page.locator('.modal.add-or-invite');
  await outside.getByText('An agent from outside', { exact: true }).click();
  await outside.getByLabel("The agent's name").fill('scout');
  await outside.locator('.groups-pick-one[data-group="Reviewers"] input').check();
  await outside.getByRole('button', { name: 'Invite', exact: true }).click();
  await page.getByRole('button', { name: 'Done', exact: true }).click();
  await page.locator('.agent-line[data-agent="scout"] .held-groups-line[data-groups="Reviewers"]').waitFor();
  await tidy('.members-page', 1280);
  await page.screenshot({ path: `${out}/groupsdoor-1-agents-1280.png` });
  await permissions(1280);
  await page.screenshot({ path: `${out}/groupsdoor-1-permissions-1280.png` });
  await page.keyboard.press('Escape');

  // ---- Its details beside a channel: which group gives what, and what leaving it takes ---------------
  await cli('channel', 'add', 'studio', 'agent:checker');
  const openMember = async (name) => {
    const rail = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
    await unfoldChannels(page);
    await page.locator('.nav').getByText('studio', { exact: true }).first().click();
    await page.getByRole('heading', { name: '# studio' }).waitFor();
    if ((await page.locator('.context').count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
    await toolsAtRest(page).waitFor();
    const tab = page.locator('.context').getByRole('tab', { name: /^Channel\b/ });
    if ((await tab.getAttribute('aria-selected')) !== 'true') await tab.click();
    await page.locator('.context').getByRole('region', { name: 'Members of this channel' }).locator('.context-member', { hasText: name }).first().click();
    const held = page.locator('.context .held-by');
    await held.waitFor();
    return held;
  };
  const agentHeld = await openMember('checker');
  await agentHeld.locator('.held-by-group[data-group="Reviewers"]').getByText('Leaving it takes search.').waitFor();
  const searchFrom = (await agentHeld.locator('tr[data-scope="search"] td').innerText()).trim();
  expect(`search said to be given by Reviewers, got "${searchFrom}"`, searchFrom === 'Reviewers');
  await agentHeld.evaluate((one) => one.scrollIntoView({ block: 'center' }));
  await page.screenshot({ path: `${out}/groupsdoor-2-agent-details-1280.png` });

  // ---- An invitation with a group, from Members' People: she is in it once she registers ---------------
  await page.goto(`${url}/#/members`);
  const people = page.locator('.people-listed');
  const invitePick = people.locator('.groups-pick');
  await invitePick.waitFor();
  await invitePick.locator('.groups-pick-one[data-group="Deploys"] input').check();
  await people.getByRole('button', { name: 'Invite someone', exact: true }).click();
  const code = (await people.locator('.code-box').innerText()).trim();
  const joined = await fetch(`${url}/api/auth/register`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ email: 'grace@example.com', name: 'Grace', password: 'correct horse', invite: code }),
  });
  expect(`Grace to have registered, got ${joined.status}`, joined.ok);
  const grace = `user:${(await joined.json()).account.id}`;
  await page.goto(`${url}/#/members`);
  await page.locator(`.person-line[data-actor="${grace}"] .held-groups-line[data-groups="Deploys"]`).waitFor();
  await page.screenshot({ path: `${out}/groupsdoor-3-people-1280.png` });
  await cli('channel', 'add', 'studio', grace);
  const hers = await openMember('Grace');
  const secretsFrom = (await hers.locator('tr[data-scope="environments:secrets"] td').innerText()).trim();
  expect(`the environments' secrets said to be given by Deploys, got "${secretsFrom}"`, secretsFrom === 'Deploys');
  await hers.locator('.held-by-group[data-group="Deploys"]').getByText('Leaving it takes environments:secrets.').waitFor();
  await hers.evaluate((one) => one.scrollIntoView({ block: 'center' }));
  await page.screenshot({ path: `${out}/groupsdoor-4-person-details-1280.png` });

  // ---- At a phone's width: the dialog, the agents' lines and the details, nothing over anything else ---------------
  const phone = await dialogAt(390, 844);
  await phone.picked.locator('.groups-pick-one[data-group="Reviewers"] input').check();
  await tidy('.modal', 390);
  const box = await phone.modal.boundingBox();
  expect(`the dialog inside the window at 390, got ${JSON.stringify(box)}`, box !== null && box.x >= 0 && box.x + box.width <= 391);
  await phone.picked.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${out}/groupsdoor-5-dialog-390.png` });
  await phone.modal.getByRole('button', { name: 'Cancel', exact: true }).click();
  await page.locator('.agent-line[data-agent="checker"] .held-groups-line').waitFor();
  await tidy('.members-page', 390);
  await page.screenshot({ path: `${out}/groupsdoor-6-agents-390.png` });
  await permissions(390);
  await page.screenshot({ path: `${out}/groupsdoor-6-permissions-390.png` });
  await page.keyboard.press('Escape');
  await page.goto(`${url}/#/members`);
  await page.locator(`.person-line[data-actor="${grace}"] .held-groups-line`).waitFor();
  await tidy('.members-page', 390);
  await page.screenshot({ path: `${out}/groupsdoor-7-people-390.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/groupsdoor-failed.png` }).catch(() => undefined);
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
