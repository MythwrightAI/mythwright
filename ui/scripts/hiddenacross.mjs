// A card that waits on a card of another board that whoever reads it may not read (card 1119), in its form, at a
// desk's width and a phone's.
//
//   DAEMON=../target/debug/factory node scripts/hiddenacross.mjs [out-dir]
//
// Ada's factory has Shop in her usual workspace and Office in Lab; Grace is given Shop alone. Shop's first card waits
// on Office's card and on Shop's second. Grace opens Shop's first card from its board: its Waits on lists Shop's card
// by its title and the other as "A card you cannot read", with nothing of it said anywhere in the drawer (not its id,
// its project or its title) and nothing to press or remove, within the screen. At the desk she takes Shop's card out
// and saves: Office's card is still waited on, as the terminal reads it, and the phone shows it alone. The environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'hiddenacross-data');
const home = join(out, 'hiddenacross-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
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
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const signedIn = await fetch(`${url}/api/auth/login`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ email: 'ada@example.com', password: 'correct horse' }) });
  const token = (await signedIn.json()).token;
  const asked = async (method, path, body) => {
    const answer = await fetch(`${url}/api${path}`, {
      method,
      headers: { authorization: `Bearer ${token}`, ...(body === undefined ? {} : { 'content-type': 'application/json' }) },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    const said = await answer.json().catch(() => null);
    expect(`${method} ${path} to be answered, got ${answer.status} ${JSON.stringify(said)}`, answer.ok);
    return said;
  };
  // Shop in Ada's usual workspace, Office in Lab.
  const usual = (await asked('GET', '/workspaces')).usual;
  await asked('POST', '/workspaces', { name: 'Lab' });
  await cli('project', 'create', 'Shop', '--workspace', usual, '--without', 'docs');
  await cli('project', 'create', 'Office', '--workspace', 'lab', '--without', 'docs');
  await cli('board', 'add', 'office', 'Sign the contract');
  await cli('board', 'add', 'shop', 'Ship the release');
  await cli('board', 'add', 'shop', 'Write the notes');
  await asked('PATCH', '/board/items/shop-1', { fields: { after: ['office-1', 'shop-2'] } });
  // Each project's agents narrowed to it first: one that opened more could not work a board for a member who opens less.
  for (const agent of (await asked('GET', '/agents')).agents ?? []) await cli('agent', 'narrow', agent.name);
  // Grace, given Shop alone.
  const code = JSON.parse((await cli('invite', '--json')).stdout).code;
  const joined = await fetch(`${url}/api/auth/register`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ email: 'grace@example.com', name: 'Grace', password: 'correct horse', invite: code }),
  });
  expect(`Grace to have registered, got ${joined.status}`, joined.ok);
  const grace = `user:${(await joined.json()).account.id}`;
  await asked('PUT', `/workspaces/${usual}/members/${grace}`, { reach: 'named' });
  await asked('PUT', `/projects/shop/members/${grace}`);
  await asked('DELETE', `/workspaces/lab/members/${grace}`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  /** Whether `box` is within a screen `width` wide. */
  const within = (box, width) => box && box.x >= 0 && box.x + box.width <= width + 1;

  for (const [width, height, at] of [
    [1280, 1000, 'desk'],
    [390, 844, 'phone'],
  ]) {
    const page = await browser.newPage({ viewport: { width, height }, colorScheme: process.env.SCHEME ?? 'dark' });
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('grace@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.evaluate(() => (location.hash = '#/board/shop'));
    await page.locator('.board [data-card="shop-1"]').waitFor();
    const open = async () => {
      await page.locator('.board [data-card="shop-1"]').click();
      const drawer = drawerAtRest(page);
      await drawer.getByLabel('Title', { exact: true }).waitFor();
      return drawer;
    };
    let drawer = await open();
    const waits = drawer.locator('.field-relation', { has: page.getByRole('combobox', { name: 'Waits on', exact: true }) });
    const hidden = waits.locator('.link-pick-withheld');
    await hidden.waitFor();
    expect('the card she may not read to be said only so', (await hidden.innerText()).trim() === 'A card you cannot read');
    expect('nothing to press or remove on it', (await hidden.locator('button').count()) === 0);
    // At the desk, Shop's card beside it; on the phone, after it was taken out there, it alone.
    if (at === 'desk') await waits.locator('.link-pick-one', { hasText: 'Write the notes' }).waitFor();
    else expect('only the card she cannot read in Waits on', (await waits.locator('.link-pick-one').count()) === 1);
    const said = await drawer.innerText();
    expect(`nothing of Office's card in the drawer, got\n${said}`, !said.includes('office') && !said.includes('Office') && !said.includes('Sign the contract'));
    await hidden.scrollIntoViewIfNeeded();
    expect(`the card she may not read to be within the screen at ${width}`, within(await hidden.boundingBox(), width));
    await page.screenshot({ path: `${out}/hiddenacross-${at}-1-waits.png`, animations: 'disabled' });

    if (at === 'desk') {
      // She takes the card she reads out, and saves: the one she cannot read is still waited on.
      await waits.getByRole('button', { name: 'Remove Write the notes', exact: true }).click();
      await drawer.getByRole('button', { name: 'Save', exact: true }).click();
      await drawer.waitFor({ state: 'detached' });
      const { stdout: held } = await cli('record', 'show', 'shop-1', '--json');
      const after = JSON.parse(held).data.after;
      expect(`the card to wait on office-1 still, got ${JSON.stringify(after)}`, JSON.stringify(after) === '["office-1"]');
      drawer = await open();
      await drawer.locator('.link-pick-withheld').waitFor();
      expect('only the card she cannot read left in Waits on', (await drawer.locator('.field-relation .link-pick-one').count()) === 1);
      await page.screenshot({ path: `${out}/hiddenacross-${at}-2-saved.png`, animations: 'disabled' });
    }
    await page.keyboard.press('Escape');
    await page.close();
  }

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
