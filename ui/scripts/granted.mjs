// Grants in the client (`views/grants.tsx`, decision 0029): Settings › Grants says there are none; a grant given
// there to an agent of a channel, addressed to another member, is listed with how long it lasts; one given with no end
// says so; a message the agent posts under it is drawn as Ada's, through the agent, apart from the agent's own, and
// counted on the grant's line; the grant's page lists that use and opens its message; one withdrawn says so and offers nothing more; and nothing of the panel is over
// anything else at a wide window and a phone's.
//
//   DAEMON=../target/debug/factory node scripts/granted.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readFile, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';
import { settingsAt } from './settingsat.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'granted-data');
const home = join(out, 'granted-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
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
  await cli('project', 'create', 'Shop');
  await cli('channel', 'create', 'general', '--project', 'shop');
  for (const name of ['helper', 'reviewer']) {
    const asked = { name, project: 'shop', channel: 'general', scopes: ['channels', 'projects:read'] };
    await cli('api', 'POST', '/api/agents', '--body', JSON.stringify(asked));
  }
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await page.getByRole('button', { name: 'System', exact: true }).click();
  await settingsAt(page, 'grants');
  const panel = page.locator('.grants-panel');
  await panel.getByRole('heading', { name: 'Grants' }).waitFor();
  await panel.locator('.grants-none').waitFor();

  // Given from the panel, for three days: listed with when it ends.
  const form = panel.locator('.grants-give');
  await form.getByLabel('Agent').fill('helper');
  await form.getByLabel('Channel').fill('#general');
  await form.getByLabel('Says to').fill('@reviewer');
  await form.getByLabel('Days').fill('3');
  await form.getByLabel('Why').fill('ask the reviewer for me');
  await form.getByRole('button', { name: 'Give', exact: true }).click();
  const rows = panel.locator('tr[data-grant]');
  await rows.first().waitFor();
  const first = rows.first();
  for (const said of ['helper', '@reviewer', '#general', 'Ada']) await first.getByText(said, { exact: true }).waitFor();
  await first.getByText(/^until /).waitFor();
  // One that ends once a card is done is said so on its page; one asked to end at a field the card has not got is
  // refused in the daemon's sentence, and nothing is given.
  await cli('board', 'add', 'shop', 'Glaze the mugs');
  await form.getByLabel('Agent').fill('helper');
  await form.getByLabel('Says to').fill('@reviewer');
  await form.getByLabel('Ends when').fill('shop-1:nothing=done');
  await form.getByRole('button', { name: 'Give', exact: true }).click();
  await page.locator('.toast', { hasText: 'has no field `nothing`' }).waitFor();
  await form.getByLabel('Ends when').fill('shop-1:status=done');
  await form.getByLabel('Uses').fill('3');
  await form.getByRole('button', { name: 'Give', exact: true }).click();
  await panel.getByText('0 of 3', { exact: true }).waitFor();
  const ending = rows.filter({ hasText: '0 of 3' });
  await ending.locator('.grant-open').click();
  await panel.locator('.grant-page .grant-ends', { hasText: 'Ends once shop-1 holds done in status.' }).waitFor();
  await panel.locator('.grant-page').getByRole('button', { name: 'Close', exact: true }).click();
  await ending.getByRole('button', { name: 'Withdraw', exact: true }).click();
  await ending.getByText('withdrawn', { exact: true }).waitFor();
  // Another with no end.
  await form.getByLabel('Agent').fill('helper');
  await form.getByLabel('Says to').fill('@reviewer');
  await form.getByText('No end').click();
  await form.getByRole('button', { name: 'Give', exact: true }).click();
  await panel.getByText('until withdrawn', { exact: true }).waitFor();
  expect('three grants listed', (await rows.count()) === 3);
  await page.screenshot({ path: `${out}/granted-0-listed.png` });
  const crowded = await pageCrowded(page, '.grants-panel');
  expect(`nothing of the panel over anything else: ${crowded.join('; ')}`, crowded.length === 0);

  // The agent says something under the first: in the channel it is Ada's, through the agent, never grouped with the
  // agent's own.
  const listed = JSON.parse((await cli('grant', 'list', '--json')).stdout).grants;
  const dated = listed.find((one) => one.until !== null && one.withdrawn === null);
  const helper = (await readFile(join(data, 'slots', 'helper', 'token'), 'utf8')).trim();
  await cli('post', 'general', 'agent', 'note', '--token', helper);
  await cli('post', 'general', '@reviewer', 'could', 'you', 'look', 'at', 'the', 'mugs?', '--grant', dated.id, '--token', helper);
  await page.goto(`${url}/channels/${encodeURIComponent(dated.channel)}`);
  const vouched = page.locator('.message', { hasText: 'could you look at the mugs?' });
  await vouched.locator('.said-for .who', { hasText: 'Ada' }).waitFor();
  await vouched.locator('.said-for .through', { hasText: '· through helper' }).waitFor();
  const own = page.locator('.message', { hasText: 'agent note' });
  expect('the agent\'s own message is drawn as its own', (await own.locator('.said-for').count()) === 0);
  await page.screenshot({ path: `${out}/granted-2-message.png` });
  await page.goto(`${url}/system/grants`);
  await settingsAt(page, 'grants');
  await rows.first().waitFor();
  await panel.locator(`tr[data-grant="${dated.id}"]`).getByText('1', { exact: true }).waitFor();

  // The grant's page: what it lets the agent say, for whom, and each use with the message it made, opened from there.
  await panel.locator(`tr[data-grant="${dated.id}"] .grant-open`).click();
  const grantPage = panel.locator(`.grant-page[data-grant-page="${dated.id}"]`);
  await grantPage.getByText('helper says things to @reviewer in #general, for Ada').waitFor();
  await grantPage.getByText('ask the reviewer for me').waitFor();
  await grantPage.locator('tr[data-use="made"]').waitFor();
  await page.screenshot({ path: `${out}/granted-3-page.png` });
  const onPage = await pageCrowded(page, '.grants-panel');
  expect(`nothing of the grant's page over anything else: ${onPage.join('; ')}`, onPage.length === 0);
  await grantPage.getByRole('button', { name: 'Open the message', exact: true }).click();
  await page.locator('.message', { hasText: 'could you look at the mugs?' }).waitFor();
  await page.goto(`${url}/system/grants`);
  await settingsAt(page, 'grants');
  await rows.first().waitFor();

  // Withdrawn: says so, and offers Withdraw no more.
  const lastingId = await rows.filter({ hasText: 'until withdrawn' }).getAttribute('data-grant');
  const lasting = panel.locator(`tr[data-grant="${lastingId}"]`);
  await lasting.getByRole('button', { name: 'Withdraw', exact: true }).click();
  await lasting.getByText('withdrawn', { exact: true }).waitFor();
  expect('one Withdraw left', (await panel.getByRole('button', { name: 'Withdraw', exact: true }).count()) === 1);

  // On a phone's width, with the side panel put away as a phone has it.
  await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).first().click();
  await sideSettled(page);
  await page.setViewportSize({ width: 390, height: 844 });
  await settingsAt(page, 'grants');
  await panel.locator('tr[data-grant]').first().waitFor();
  const onPhone = await pageCrowded(page, '.grants-panel');
  expect(`nothing of the panel over anything else on a phone: ${onPhone.join('; ')}`, onPhone.length === 0);
  await page.screenshot({ path: `${out}/granted-1-phone.png` });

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
