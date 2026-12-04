// A project trusted from the side panel (card 827: `src/views/trusted.tsx`):
// its not-trusted mark, and its menu there.
//
//   DAEMON=../target/debug/factory node scripts/trustmark.mjs [out-dir]
//
// Shop is made of a folder of the check's own (`project create --path`),
// so it is not trusted. For Ada, who owns the factory, the mark at the end
// of its row in the side panel is a button that says so and opens the
// question that says what trusting does; Cancel changes nothing, and Trust
// it trusts it once she says it is her: the mark goes on her page and on
// Nell's, neither read again. Shop's menu there then offers Stop trusting…,
// which asks and brings the mark back, and then Trust this resource group… again.
// For Nell, who does not manage the factory, the mark is no button: it says
// who may trust it, and Shop's menu offers neither. The mark is whole, in
// its row, over neither the name nor the menu, at three widths and a
// phone's, and so is the question. The environment variables are those of
// walkthrough.mjs; `LOOK` is worn as every check wears it.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { confirmItsYou } from './confirming.mjs';
import { pageCrowded } from './crowded.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'trustmark-data');
const home = join(out, 'trustmark-home');
const hers = join(out, 'trustmark-home-nell');
const shopDir = join(out, 'trustmark-shop');

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers, shopDir]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers, shopDir]) await mkdir(dir, { recursive: true });
await writeFile(join(shopDir, 'README.md'), '# Shop\n\nA folder that was here before the factory.\n');
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env: as(home),
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('project', 'create', '--bare', 'Shop', '--path', shopDir);
  const trusted = async () => !(await cli('project', 'list')).stdout.split('\n').some((one) => /\bshop\b/.test(one) && one.includes('not trusted'));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const touching = (page) => !!page.context()._options?.hasTouch;
  const press = (page, locator) => (touching(page) ? locator.tap() : locator.click());

  /** Somebody's page, signed in, with the Resources panel showing and Shop's row in it. */
  const signedIn = async (email, how = { viewport: { width: 1280, height: 860 } }) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    if (how.isMobile) {
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(page);
    }
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await press(page, resources);
    await unfoldAll(page);
    await row(page).waitFor();
    return page;
  };
  const row = (page) => resourcesOf(page).locator('[data-project="shop"] > .nav-row');
  const mark = (page) => row(page).locator('.not-trusted');
  const dialog = (page) => page.locator('.modal .trust-asked');
  const rowMenu = (page) => page.locator('.row-menu:not(.row-beside)');
  /** Shop's menu in the side panel, and its lines. */
  const shopMenu = async (page) => {
    await press(page, resourcesOf(page).getByRole('button', { name: 'More for Shop', exact: true }));
    await rowMenu(page).waitFor();
    const lines = (await rowMenu(page).locator(':scope > button .truncate').allTextContents()).map((one) => one.trim());
    return lines;
  };
  const putAway = async (page) => {
    await page.keyboard.press('Escape');
    await rowMenu(page).waitFor({ state: 'detached' });
  };
  const settled = (page) => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  /** The mark whole, inside its row, and over neither the name nor the menu's button; by the boxes. */
  const whole = async (page, what) => {
    await mark(page).waitFor();
    const wrong = await row(page).evaluate((line) => {
      const box = (one) => one?.getBoundingClientRect();
      const [it, name, more, panel] = [box(line.querySelector('.not-trusted')), box(line.querySelector('.nav-item')), box(line.querySelector('.row-more')), box(line.closest('.nav'))];
      const over = (one, two) => one && two && Math.min(one.right, two.right) - Math.max(one.left, two.left) > 0.5 && Math.min(one.bottom, two.bottom) - Math.max(one.top, two.top) > 0.5;
      const said = [];
      const row = box(line);
      if (it.left < row.left - 0.5 || it.right > row.right + 0.5 || it.right > panel.right + 0.5) said.push('it leaves its row');
      if (over(it, name)) said.push('it lies over the name');
      if (over(it, more)) said.push("it lies over the menu's button");
      const cut = line.querySelector('.not-trusted');
      if (cut.scrollWidth > cut.clientWidth + 0.5) said.push('its words are cut');
      return said;
    });
    expect(`the mark ${what} to be whole in its row, got ${wrong.join('; ')}`, wrong.length === 0);
  };
  const crowded = async (page, what) => {
    const wrong = await pageCrowded(page, '.modal');
    expect(`${what}: nothing over anything else or past its sides, got ${wrong.join('; ')}`, wrong.length === 0);
  };

  expect('Shop, made of a folder that was already there, not to be trusted', (await trusted()) === false);
  const page = await signedIn('ada@example.com');
  const theirs = await signedIn('nell@example.com');

  // ── For whoever manages the factory, the mark asks ──────────────────────
  expect('the mark to be a button for Ada', (await mark(page).evaluate((one) => one.tagName)) === 'BUTTON');
  expect(`the mark to say what it does, got ${await mark(page).getAttribute('aria-label')}`, (await mark(page).getAttribute('aria-label')) === 'Shop is not trusted. Trust it…');
  for (const width of [1280, 1000, 800]) {
    await page.setViewportSize({ width, height: 860 });
    await settled(page);
    await whole(page, `at ${width} wide`);
  }
  await page.screenshot({ path: `${out}/trustmark-a-row.png` });
  await mark(page).click();
  await dialog(page).getByRole('heading', { name: 'Trust Shop?' }).waitFor();
  const asked = (await dialog(page).innerText()).replace(/\s+/g, ' ');
  expect(`the question to say what trusting does, got "${asked}"`, asked.includes('It says that whoever wrote its folder is trusted here.'));
  await crowded(page, 'the question');
  await page.screenshot({ path: `${out}/trustmark-b-asked.png` });
  await dialog(page).getByRole('button', { name: 'Cancel', exact: true }).click();
  await dialog(page).waitFor({ state: 'detached' });
  expect('Shop to be untrusted still after Cancel', (await trusted()) === false && (await mark(page).count()) === 1);
  await mark(page).click();
  await dialog(page).getByRole('button', { name: 'Trust it', exact: true }).click();
  await confirmItsYou(page, { password: 'correct horse' });
  await dialog(page).waitFor({ state: 'detached' });
  await page.getByText('Shop is trusted.').waitFor();
  for (const one of [page, theirs]) await mark(one).waitFor({ state: 'detached' });
  expect('the daemon to say Shop is trusted', (await trusted()) === true);

  // ── Shop's menu: taking it back, and trusting it again ──────────────────
  let lines = await shopMenu(page);
  expect(`Shop's menu to offer Stop trusting… once, and not trusting it, got ${lines.join(', ')}`, lines.filter((one) => one === 'Stop trusting…').length === 1 && !lines.includes('Trust this resource group…'));
  await press(page, rowMenu(page).getByRole('menuitem', { name: 'Stop trusting…', exact: true }));
  await dialog(page).getByRole('heading', { name: 'Stop trusting Shop?' }).waitFor();
  await dialog(page).getByRole('button', { name: 'Stop trusting', exact: true }).click();
  await dialog(page).waitFor({ state: 'detached' });
  for (const one of [page, theirs]) await mark(one).waitFor();
  expect('the daemon to say Shop is not trusted', (await trusted()) === false);
  lines = await shopMenu(page);
  expect(`Shop's menu to offer trusting it again, got ${lines.join(', ')}`, lines.includes('Trust this resource group…') && !lines.includes('Stop trusting…'));
  await page.screenshot({ path: `${out}/trustmark-c-menu.png` });
  await putAway(page);

  // ── For anybody else, a plain mark that says who may ───────────────────
  expect('the mark to be no button for Nell', (await mark(theirs).evaluate((one) => one.tagName)) === 'SPAN');
  const says = await mark(theirs).getAttribute('title');
  expect(`the mark to say who may trust it, got ${says}`, says.includes('Only somebody who manages this factory may trust it.'));
  await whole(theirs, "on Nell's page");
  const hersLines = await shopMenu(theirs);
  expect(`Nell's menu to offer nothing of trusting, got ${hersLines.join(', ')}`, !hersLines.includes('Trust this resource group…') && !hersLines.includes('Stop trusting…'));
  await putAway(theirs);

  // ── A phone's width ─────────────────────────────────────────────────────
  const phone = await signedIn('ada@example.com', { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await whole(phone, "at a phone's width");
  await mark(phone).tap();
  await dialog(phone).getByRole('heading', { name: 'Trust Shop?' }).waitFor();
  await settled(phone);
  await crowded(phone, "the question at a phone's width");
  await phone.screenshot({ path: `${out}/trustmark-d-phone.png` });
  await dialog(phone).getByRole('button', { name: 'Cancel', exact: true }).tap();
  await dialog(phone).waitFor({ state: 'detached' });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers, shopDir]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
