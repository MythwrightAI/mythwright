// A commit of a project's repository named in what somebody wrote, as a
// link that opens it on the project's Git page (`src/commitlinked.ts`,
// `src/commitsknown.ts`, `views/pathlink.tsx`, `views/gitcommit.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/commitlinks.mjs [out-dir]
//
// Ada has a project, Shop, whose folder is a repository with three
// commits, the second of them also on `origin/main` as a fetch would
// leave it, `origin` being at a host's address. On a card she comments
// that the work landed at the second commit, by the first eight letters
// of it, beside a word of hex that is no commit. The commit is a link and
// the other word is words, the page having asked the daemon about both
// in one request. Pressed, the link opens the Git page at the commit's
// own tab, its address `#commit:<id>`: its message drawn as Markdown,
// who wrote it, its parent, the branches that hold it, Open on the host
// (a plain link out), Copy id, and the file it added with its line. Its
// parent pressed opens the parent's view. Nothing scrolls sideways, at
// three widths and a phone's. The environment variables are those of
// walkthrough.mjs.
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
const data = join(out, 'commitlinks-data');
const home = join(out, 'commitlinks-home');
const shop = join(out, 'commitlinks-shop');

await mkdir(out, { recursive: true });
for (const dir of [data, home, shop]) await rm(dir, { recursive: true, force: true });
await mkdir(shop, { recursive: true });
await mkdir(home, { recursive: true });
const git = async (...args) => (await run('git', args, { cwd: shop })).stdout.trim();
await git('init', '--quiet', '-b', 'main', '.');
await git('config', 'user.name', 'Ada');
await git('config', 'user.email', 'ada@example.com');
const commits = [];
for (const [file, words, message] of [
  ['README.md', '# Shop\n', 'The first'],
  ['cart.rs', 'fn cart() {}\n', 'Add the cart\n\nIt holds what is **bought**, and nothing else.'],
  ['README.md', '# Shop\n\nWhat it sells.\n', 'Say what the shop sells'],
]) {
  await writeFile(join(shop, file), words);
  await git('add', '-A');
  await git('commit', '--quiet', '-m', message);
  commits.push(await git('rev-parse', 'HEAD'));
}
await git('remote', 'add', 'origin', 'https://example.org/acme/shop.git');
await git('update-ref', 'refs/remotes/origin/main', commits[1]);
const [first, cart] = commits;
const NOT_A_COMMIT = 'deadbeef0';

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop', '--path', shop);
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Sell a cart');
  await cli('record', 'comment', 'shop-1', `Landed on release at ${cart.slice(0, 8)}: the cart. ${NOT_A_COMMIT} is nothing.`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** Every batch of words the page asked the daemon about, as it asked them. */
  const asked = [];
  const signedIn = async (how = { viewport: { width: 1280, height: 860 } }) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    lastPage = page;
    page.on('pageerror', (err) => problems.push(err.message));
    page.on('request', (request) => {
      if (request.url().endsWith('/git/commits/known')) asked.push(JSON.parse(request.postData() ?? '{}').words);
    });
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  const at = (page, hash) => page.evaluate((to) => (location.hash = to), hash);
  /** Nothing of the page scrolling sideways, and each box of `part` in the window. */
  const laid = (page, part, when) =>
    part.evaluate((box) => {
      const own = box.getBoundingClientRect();
      return { right: own.right, sideways: document.documentElement.scrollWidth - innerWidth };
    }).then((now) => {
      expect(`nothing to scroll sideways ${when}, got ${now.sideways}`, now.sideways <= 0);
      expect(`the part to be inside the window ${when}, got its right at ${now.right}`, now.right <= page.viewportSize().width + 0.5);
    });
  const view = (page) => page.locator('.git-commit-view').filter({ visible: true });

  // ── A card's comment, in its drawer ─────────────────────────────────────
  const page = await signedIn();
  await at(page, '#/board/shop');
  await page.locator('.card', { hasText: 'Sell a cart' }).click();
  const drawer = drawerAtRest(page);
  await drawer.getByRole('tab', { name: 'Comments', exact: true }).click();
  const comment = drawer.locator('.journey-words', { hasText: 'Landed on release' });
  await comment.locator('a.commit-link').first().waitFor();
  const links = await comment.locator('a.commit-link').evaluateAll((all) => all.map((one) => `${one.textContent}=${one.dataset.commit}`));
  expect(`the commit named by eight letters to be the one link, to the commit whole, got ${links.join(' | ')}`, links.join('|') === `${cart.slice(0, 8)}=${cart}`);
  expect('a word of hex that is no commit to be words', (await comment.innerText()).includes(NOT_A_COMMIT) && (await comment.locator('a.commit-link', { hasText: NOT_A_COMMIT }).count()) === 0);
  expect(`both words asked of the daemon in one request, got ${JSON.stringify(asked)}`, asked.some((words) => words.includes(cart.slice(0, 8)) && words.includes(NOT_A_COMMIT)));
  const href = await comment.locator('a.commit-link').getAttribute('href');
  expect(`the link's address to be the commit's on the Git page, got ${href}`, href === `/shop/git#commit:${cart}`);
  await page.screenshot({ path: `${out}/commitlinks-1-comment.png` });

  // ── Pressed: the Git page at the commit ─────────────────────────────────
  await comment.locator('a.commit-link').click();
  await view(page).waitFor();
  const shown = view(page);
  expect('the commit\'s tab to be the one chosen', (await page.locator(`[data-git-tab="commit:${cart}"][role="tab"]`).getAttribute('aria-selected')) === 'true');
  expect('its first line as the heading', (await shown.locator('.git-commit-subject').innerText()) === 'Add the cart');
  expect('the rest of its message drawn as Markdown', (await shown.locator('.git-message strong', { hasText: 'bought' }).count()) === 1);
  expect('its id whole, and who wrote it', (await shown.locator('.git-whole').innerText()) === cart && (await shown.locator('.git-facts').innerText()).includes('Ada'));
  expect('the branches that hold it', (await shown.locator('.git-holders [data-branch]').evaluateAll((all) => all.map((one) => one.dataset.branch))).join(' ') === 'main origin/main');
  const hosted = shown.locator('a.git-hosted');
  expect(`Open on the host as a plain link out, got ${await hosted.getAttribute('href')}`, (await hosted.innerText()) === 'Open on example.org' && (await hosted.getAttribute('href')) === `https://example.org/acme/shop/commit/${cart}` && (await hosted.getAttribute('target')) === '_blank');
  expect('Copy id', (await shown.getByRole('button', { name: 'Copy id' }).count()) === 1);
  const file = shown.locator('.git-file[data-path="cart.rs"]');
  expect('the file it added, with its line', (await file.locator('.git-file-head').innerText()).includes('added, +1 −0') && (await file.locator('.git-diff-added .git-diff-text').innerText()) === 'fn cart() {}');
  expect(`the address to say the commit, got ${await page.evaluate(() => location.pathname + location.hash)}`, (await page.evaluate(() => location.pathname + location.hash)) === `/shop/git#commit:${cart}`);
  for (const width of [1280, 900, 640]) {
    await page.setViewportSize({ width, height: 860 });
    await laid(page, shown, `in a commit's view at ${width} wide`);
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.screenshot({ path: `${out}/commitlinks-2-commit.png` });

  // ── Its parent ──────────────────────────────────────────────────────────
  await shown.locator(`a.git-parent[data-commit="${first}"]`).click();
  await page.locator(`.git-commit-view[data-commit="${first}"]`).filter({ visible: true }).waitFor();
  expect('the parent\'s view, of the first commit', (await view(page).locator('.git-commit-subject').innerText()) === 'The first' && (await view(page).locator('.git-parents').innerText()).includes('none'));
  expect('the address to say the parent', (await page.evaluate(() => location.hash)) === `#commit:${first}`);
  await page.screenshot({ path: `${out}/commitlinks-3-parent.png` });

  // ── Opened by its address, on a phone ───────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await phone.goto(`${url}/shop/git#commit:${cart.slice(0, 8)}`);
  await view(phone).waitFor();
  expect('the commit named by its first letters in the address shown', (await view(phone).getAttribute('data-commit')) === cart);
  await laid(phone, view(phone), "at a phone's width");
  await phone.screenshot({ path: `${out}/commitlinks-4-phone.png`, fullPage: true });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/commitlinks-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, shop]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
