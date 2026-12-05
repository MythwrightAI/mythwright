// A card in review read as a pull request (card 921; the owner, 2026-12-04: "i don't know exactly what im supposed
// to respond to here, did the agent actually do anything?"): `views/cardwork.tsx`.
//
//   DAEMON=../target/debug/factory node scripts/prreview.mjs [out-dir]
//
// Shop is a git repository with a fleet of nobody: its stage that reviews passes to done and merges what a person
// passes. Card shop-1 is worked on its own branch (`lane/shop-1`: a file changed, a file made, two commits, made here
// by hand) and waits in review, its worker having handed it back in three parts (said on the card by `std/asks`, as
// its round says it). Opened, its Details say at their top that it waits on Ada to review, with what its work changed
// ("2 files, +4 −1 lines") and Approve beside Send back; then what was handed back, under each part's name; then the
// two files with what each adds and takes away, folded until one is opened to its change, unified and side by side,
// the new file shown whole, the commits and the branch. In Comments the hand-back is said, not asked. Approve moves the
// card to done and its branch is merged into the project's. Pictures are `prreview-*.png`. The environment variables
// are those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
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
const own = `prreview-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

const HANDED = ['## What I did', 'Added a cart that holds what is bought.', '', '## How I checked it', 'Opened the shop and put two things in the cart.', '', '## What is left / what I need from you', 'Nothing.'].join('\n');

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const made = JSON.parse((await cli('project', 'create', '--bare', 'Shop', '--json')).stdout);
  const dir = made.path ?? made.project?.path;
  if (!dir) throw new Error(`expected the project's folder, got ${JSON.stringify(made)}`);
  const git = (...args) => run('git', args, { cwd: dir, env });
  await git('init', '--quiet', '-b', 'main', '.');
  await git('config', 'user.name', 'Ada');
  await git('config', 'user.email', 'ada@example.com');
  await writeFile(join(dir, 'shop.txt'), 'Shop\nsells things\n');
  await git('add', '-A');
  await git('commit', '--quiet', '-m', 'first');
  // The card's work, on its own branch, as its worker would have left it.
  await git('checkout', '--quiet', '-b', 'lane/shop-1');
  await writeFile(join(dir, 'shop.txt'), 'Shop\nsells things to put in a cart\n');
  await git('commit', '--quiet', '-am', 'shop-1: say what is sold goes in a cart');
  await writeFile(join(dir, 'cart.txt'), 'Cart\nholds what is bought\nuntil it is paid for\n');
  await git('add', '-A');
  await git('commit', '--quiet', '-m', 'shop-1: a cart');
  await git('checkout', '--quiet', 'main');

  await cli('apply', 'std/board', '--project', 'shop');
  const stages = [
    { title: 'work', column: 'ready', does: 'work', role: 'worker', pass: 'review' },
    { title: 'review', column: 'review', does: 'review', role: 'reviewer', pass: 'done', fail: 'doing', merge: true },
  ];
  await cli('apply', 'std/fleet', '--project', 'shop', '--param', 'project=shop', '--param', 'agents=[]', '--param', `stages=${JSON.stringify(stages)}`);
  await cli('board', 'add', 'shop', 'Add a cart', '--body', 'Customers need one.');
  await cli('board', 'move', 'shop-1', 'review');
  // Its worker, and what it handed back, said on the card as its round says it.
  await cli('agent', 'add', 'builder', '--project', 'shop', '--yes');
  await cli('apply', 'std/asks', '--project', 'shop', '--param', 'project=shop', '--param', 'item=shop-1', '--param', 'by=builder', '--param', 'kind=report', '--param', `says=${HANDED}`, '--param', 'first=card', '--param', 'wait=', '--param', 'then=nowhere', '--param', 'asking=handed');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/shop/board#shop-1`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const drawer = drawerAtRest(page);

  // ---- at the top of Details: it waits on Ada, with what its work changed, and Approve beside Send back
  const waiting = drawer.locator('.card-waiting');
  await waiting.getByText('Waiting on you to review').waitFor();
  await waiting.getByText('2 files, +4 −1 lines').waitFor();
  const buttons = await waiting.locator('button').evaluateAll((all) => all.map((one) => one.textContent.trim()));
  expect(`Approve beside Send back, got ${JSON.stringify(buttons)}`, buttons.indexOf('Send back') === buttons.indexOf('Approve') + 1);
  const order = [];
  for (const one of [drawer.locator('.card-waiting'), drawer.locator('.card-handback'), drawer.locator('.card-changes'), drawer.getByLabel('Title')]) order.push((await one.boundingBox())?.y ?? null);
  expect(`waiting, then what was handed back, then the changes, then the card's fields, got ${JSON.stringify(order)}`, order.every((top) => top !== null) && order.every((top, at) => at === 0 || top > order[at - 1]));

  // ---- what its worker handed back, a part under each name
  const handed = drawer.locator('.card-handback');
  await handed.getByText('Handed back by builder').waitFor();
  const parts = await handed.locator('.card-handback-part').evaluateAll((all) => all.map((one) => one.innerText.replace(/\s+/g, ' ').trim()));
  expect(
    `the three parts, got ${JSON.stringify(parts)}`,
    JSON.stringify(parts) === JSON.stringify(['What I did Added a cart that holds what is bought.', 'How I checked it Opened the shop and put two things in the cart.', 'What is left / what I need from you Nothing.']),
  );

  // ---- what its work changed: the files, folded; one opened to its change, unified and side by side
  const changes = drawer.locator('.card-changes');
  const files = await changes.locator('.card-file > summary').evaluateAll((all) => all.map((one) => one.innerText.replace(/\s+/g, ' ').trim()));
  expect(`the two files with what each adds and takes away, got ${JSON.stringify(files)}`, JSON.stringify(files) === JSON.stringify(['cart.txt new +3 −0', 'shop.txt +1 −1']));
  expect('each file folded until it is opened', (await changes.locator('.card-file[open]').count()) === 0);
  await changes.locator('.card-file > summary', { hasText: 'cart.txt' }).click();
  const whole = changes.locator('.card-file[open] .card-diff tr.diff-add');
  await whole.first().waitFor();
  expect('the new file shown whole', JSON.stringify(await whole.evaluateAll((all) => all.map((one) => one.lastElementChild.textContent.slice(1).trim()))) === JSON.stringify(['Cart', 'holds what is bought', 'until it is paid for']));
  await changes.locator('.card-file > summary', { hasText: 'shop.txt' }).click();
  await changes.locator('.card-file[open]', { hasText: 'shop.txt' }).locator('tr.diff-del').waitFor();
  await page.screenshot({ path: `${out}/prreview-1-unified.png` });
  await changes.getByRole('button', { name: 'Side by side' }).click();
  const paired = changes.locator('.card-file[open]', { hasText: 'shop.txt' }).locator('.card-diff.paired');
  await paired.waitFor();
  const row = await paired.locator('tr').evaluateAll((all) => all.map((one) => [...one.children].map((cell) => cell.textContent)).find((cells) => cells.length === 4 && cells[1] !== cells[3]));
  expect(`what was taken away beside what came, got ${JSON.stringify(row)}`, row?.[1] === 'sells things' && row?.[3] === 'sells things to put in a cart');
  const commits = await changes.locator('.card-commits li').evaluateAll((all) => all.map((one) => one.textContent.replace(/^\S+\s/, '')));
  expect(`the two commits, newest first, got ${JSON.stringify(commits)}`, JSON.stringify(commits) === JSON.stringify(['shop-1: a cart', 'shop-1: say what is sold goes in a cart']));
  // However wide a change is, it scrolls inside its file, and nothing of it reaches past the part it is in.
  const within = await changes.evaluate((part) => {
    const edge = part.getBoundingClientRect().right;
    return [...part.querySelectorAll('.card-file')].map((one) => one.getBoundingClientRect().right - edge);
  });
  expect(`each file inside the part, got ${JSON.stringify(within)}`, within.every((past) => past <= 0.5));
  await changes.getByRole('button', { name: 'lane/shop-1' }).waitFor();
  await page.screenshot({ path: `${out}/prreview-2-paired.png` });

  // ---- in Comments the hand-back is said, not asked
  await drawer.getByRole('tab', { name: /^Comments/ }).click();
  const comment = drawer.locator('li', { hasText: 'Added a cart that holds what is bought.' }).first();
  await comment.waitFor();
  const head = await comment.innerText();
  expect(`the hand-back said in Comments by its worker, got ${JSON.stringify(head.slice(0, 80))}`, /builder/.test(head) && /\bsaid\b/.test(head) && !/\basked\b/.test(head));
  await drawer.getByRole('tab', { name: 'Details' }).click();

  // ---- Approve: done, and its branch merged into the project's
  await drawer.locator('.card-waiting').getByRole('button', { name: 'Approve' }).click();
  const merged = async () => {
    for (let asked = 0; asked < 200; asked += 1) {
      const log = (await git('log', 'main', '--format=%s')).stdout;
      if (log.split('\n').some((line) => line.startsWith('shop-1:'))) return log;
      await cli('board', 'history', 'shop-1');
    }
    throw new Error(`expected lane/shop-1 merged into main, got ${(await git('log', 'main', '--format=%s')).stdout}`);
  };
  await merged();
  const card = JSON.parse((await cli('board', 'shop', '--json')).stdout).items.find((one) => one.id === 'shop-1');
  expect(`shop-1 in done, got ${card?.status}`, card?.status === 'done');
  expect('the merged file in the project', (await git('show', 'main:cart.txt')).stdout.startsWith('Cart'));

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`a card in review read as a pull request: waiting on you with Approve beside Send back, what was handed back, its files and their changes, and Approve merging it; pictures are in ${out}`);
