// Who a project's environments are kept to, seen by two people at once:
// Ada, who manages them, and Grace, a member of the factory. Open, Grace
// sees both environments and is told who says who their members are; Ada
// opens the page's Members from its head and adds Grace by typing part of
// her name and Enter, the page marked members-only with a lock on both
// pages; Ada keeps `prod` to an agent from its drawer's Members, its row
// marked, and `prod` goes from Grace's page with nothing read again; then
// the page kept to Ada alone, Grace's page saying it is kept from her and
// her side panel listing no Environments for the project; and nothing of
// the drawer over anything else or scrolling sideways at 1280, 640 and 390.
//
//   DAEMON=../target/debug/factory node scripts/envmembers.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'envmembers-data');
const home = join(out, 'envmembers-home');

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
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

let failed = null;
const shots = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('project', 'environment', 'shop', 'dev', 'add');
  await cli('project', 'environment', 'shop', 'prod', 'add');
  await cli('agent', 'add', 'scout', '--project', 'shop', '--environment', 'dev', '--template', 'helper', '--yes');
  const code = JSON.parse((await cli('invite', '--json')).stdout).code;
  const joined = await fetch(`${url}/api/auth/register`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ email: 'grace@example.com', name: 'Grace', password: 'correct horse', invite: code }),
  });
  expect(`a second person to have joined, got ${joined.status}`, joined.ok);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const opened = async (email) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    let reads = 0;
    page.on('domcontentloaded', () => (reads += 1));
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    const resources = page.getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await unfoldAll(page);
    await page.locator('.nav [data-project="shop"]').getByText('Environments', { exact: true }).click();
    await page.getByRole('heading', { name: 'Shop environments', level: 1 }).waitFor();
    shots.push(() => page.screenshot({ path: `${out}/envmembers-failed-${email.split('@')[0]}.png` }).catch(() => {}));
    return { page, reads: () => reads };
  };
  const ada = await opened('ada@example.com');
  const grace = await opened('grace@example.com');
  const readsBefore = grace.reads();
  const rows = (page) => page.locator('.envs-page tr[data-environment]');
  const names = async (page) => (await rows(page).evaluateAll((all) => all.map((one) => one.dataset.environment))).join(',');

  // ---- open: Grace sees both, and is told who says who the members are -------------------------
  await rows(grace.page).nth(1).waitFor();
  expect(`Grace to see both, got ${await names(grace.page)}`, (await names(grace.page)) === 'dev,prod');
  // No Members button: the gear of the page's head opens its settings, whose Details hold the members (the owner's word).
  expect('no Members button in the head', (await grace.page.locator('.view-head').getByRole('button', { name: /^Members/ }).count()) === 0);
  await grace.page.locator('.view-head').getByRole('button', { name: 'Settings', exact: true }).click();
  const graceDrawer = drawerAtRest(grace.page);
  const details = graceDrawer.locator('[data-page-details]');
  await details.getByRole('heading', { name: 'Details', level: 3 }).waitFor();
  await details.locator('[data-page-members]').getByRole('heading', { name: 'Members', level: 4 }).waitFor();
  // Everyone in the project does the standard things with no member added by hand; secrets and changes are given apart.
  await details.locator('dt', { hasText: /^Everyone in the project$/ }).waitFor();
  await details.locator('[data-standard]', { hasText: /variables and runs, and run one as its rules allow/ }).waitFor();
  await details.locator('[data-granular]', { hasText: /^Secrets and who the members are/ }).waitFor();
  await graceDrawer.locator('[data-members-said]', { hasText: /^Open: whoever may read the project/ }).waitFor();
  await grace.page.screenshot({ path: `${out}/envmembers-0-settings-open.png` });
  await graceDrawer.getByText('Whoever manages environments (who may change their secrets) says who their members are.').waitFor();
  expect('no Add member for whoever does not manage them', (await graceDrawer.getByRole('button', { name: '+ Add member' }).count()) === 0);
  await grace.page.keyboard.press('Escape');

  // ---- Ada keeps the page to Grace, by typing and Enter -----------------------------------------
  await ada.page.locator('.view-head').getByRole('button', { name: 'Settings', exact: true }).click();
  const adaDrawer = drawerAtRest(ada.page);
  const pagePart = adaDrawer.locator('[data-page-members]');
  await pagePart.waitFor();
  await pagePart.getByRole('button', { name: '+ Add member' }).click();
  await ada.page.keyboard.type('gra');
  await pagePart.locator('.envs-members-offer[data-who^="user:"]', { hasText: 'Grace' }).waitFor();
  await ada.page.keyboard.press('Enter');
  await pagePart.locator('[data-member="Grace"]').waitFor();
  await pagePart.locator('[data-members-said]', { hasText: /^Kept to one member/ }).waitFor();
  await adaDrawer.locator('[data-page-details] dt', { hasText: /^Its members$/ }).waitFor();
  await ada.page.locator('.view-head h1 .envs-kept').waitFor();
  await ada.page.screenshot({ path: `${out}/envmembers-0-page-kept.png` });
  // Grace is a member: she still sees both, and the lock that says it is members-only.
  await grace.page.locator('.view-head h1 .envs-kept').waitFor();
  expect('Grace a member of the page still sees both', (await names(grace.page)) === 'dev,prod');
  for (const [width, height] of [[1280, 860], [640, 800], [390, 844]]) {
    await ada.page.setViewportSize({ width, height });
    const wrong = await pageCrowded(ada.page, '.drawer');
    expect(`nothing of the page's members over anything else at ${width}: ${wrong.join('; ')}`, wrong.length === 0);
    await ada.page.screenshot({ path: `${out}/envmembers-1-page-${width}.png` });
  }
  await ada.page.setViewportSize({ width: 1280, height: 860 });
  await ada.page.keyboard.press('Escape');

  // ---- prod kept to the agent alone, from its drawer: absent from Grace's page --------------------
  await rows(ada.page).filter({ has: ada.page.locator('code', { hasText: /^prod$/ }) }).click();
  // An environment's members are a section of its drawer's Details.
  const prod = drawerAtRest(ada.page).locator('[data-opened="prod"] [data-env-details] [data-env-members]');
  await prod.waitFor();
  await drawerAtRest(ada.page).locator('[data-opened="prod"] [data-env-details]').getByRole('heading', { name: 'Details', level: 3 }).waitFor();
  await prod.getByRole('heading', { name: 'Members', level: 4 }).waitFor();
  await prod.locator('[data-members-said]', { hasText: /^Open: whoever sees the project's environments sees prod/ }).waitFor();
  await prod.getByRole('button', { name: '+ Add member' }).click();
  await ada.page.keyboard.type('sco');
  await prod.locator('.envs-members-offer[data-who="agent:scout"]').click();
  await prod.locator('[data-member="scout"]', { hasText: 'agent' }).waitFor();
  await ada.page.locator('.envs-page tr[data-environment="prod"] .envs-kept').waitFor();
  await ada.page.screenshot({ path: `${out}/envmembers-2-prod-kept.png` });
  await rows(grace.page).filter({ has: grace.page.locator('code', { hasText: /^prod$/ }) }).waitFor({ state: 'detached' });
  expect(`Grace to see dev alone, got ${await names(grace.page)}`, (await names(grace.page)) === 'dev');
  await grace.page.screenshot({ path: `${out}/envmembers-3-grace-without-prod.png` });
  for (const [width, height] of [[1280, 860], [640, 800], [390, 844]]) {
    await ada.page.setViewportSize({ width, height });
    const wrong = await pageCrowded(ada.page, '.drawer');
    expect(`nothing of the environment's drawer over anything else at ${width}: ${wrong.join('; ')}`, wrong.length === 0);
    await ada.page.screenshot({ path: `${out}/envmembers-4-prod-${width}.png` });
  }
  await ada.page.setViewportSize({ width: 1280, height: 860 });
  await ada.page.keyboard.press('Escape');

  // ---- the page kept to Ada alone: refused to Grace, with a sentence, and gone from her side panel ----
  await ada.page.locator('.view-head').getByRole('button', { name: 'Settings', exact: true }).click();
  await pagePart.getByRole('button', { name: '+ Add member' }).click();
  await ada.page.keyboard.type('ada');
  await pagePart.locator('.envs-members-offer', { hasText: 'Ada' }).click();
  await pagePart.locator('[data-member="Ada"]').waitFor();
  await pagePart.getByRole('button', { name: 'Remove Grace', exact: true }).click();
  await pagePart.locator('[data-member="Grace"]').waitFor({ state: 'detached' });
  await grace.page.locator('[data-kept-from]', { hasText: 'The environments of `shop` are kept to their members, and you are not one' }).waitFor();
  expect('no settings gear for whoever the page is kept from', (await grace.page.locator('.view-head').getByRole('button', { name: 'Settings', exact: true }).count()) === 0);
  await grace.page.locator('.nav [data-project="shop"]').getByText('Environments', { exact: true }).waitFor({ state: 'detached' });
  expect('nothing of the page read again on Grace\'s side', grace.reads() === readsBefore);
  await grace.page.screenshot({ path: `${out}/envmembers-5-grace-kept-from.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const shot of shots) await shot();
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
