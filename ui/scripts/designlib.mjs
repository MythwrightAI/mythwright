// A project's design library on its Design page: the line under the
// project that has one and not under the one that has none; every
// component listed, each drawn in every variant in light and in dark,
// the two different; the accent token changed in the Tokens panel
// changing the button's background in every variant drawn with it, at
// once, in light and then in dark; a token that does not check refused
// in its sentence, the frames keeping what last did; saved, and the
// tokens written by another program followed by the page; the daemon
// refusing a file that does not check; and at a phone's width nothing on
// the page over anything else or past the window. Pictures in dark and
// in light.
//
//   DAEMON=../target/debug/factory node scripts/designlib.mjs [out-dir]
//
// Shop is given the design library that ships by `design init`; Depot is
// not. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'designlib-data');
const home = join(out, 'designlib-home');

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

const ACCENT = { light: 'rgb(79, 70, 229)', dark: 'rgb(129, 140, 248)' };
const RED = 'rgb(255, 0, 0)';
const GREEN = 'rgb(0, 255, 0)';
const BLUE = 'rgb(0, 0, 255)';
/** The variants of the button drawn with the accent, and those that are not. */
const WITH_ACCENT = ['Primary', 'Small', 'Large', 'Disabled'];
const WITHOUT = ['Secondary', 'Destructive'];

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  for (const name of ['Shop', 'Depot']) await cli('project', 'create', '--bare', name);
  const { stdout: given } = await cli('design', 'init', 'shop');
  if (!given.includes('`shop` has a design library: 9 files written')) throw new Error(`design init said: ${given}`);
  const { stdout: again } = await cli('design', 'init', 'shop');
  if (!again.includes('0 files written, and left the 9 that were there as they were')) throw new Error(`design init again said: ${again}`);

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
  /** A page signed in as Ada, in a context of its own. */
  async function signedIn(options) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark', ...options });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    // Attached, not shown: at a phone's width the rail is folded away.
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  }
  const page = await signedIn({});

  // The Design line is under the project that has a library and not under the one that has none.
  const resources = page.getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await unfoldAll(page);
  const nav = page.locator('.nav');
  const project = (name) => nav.locator(':scope > .tree > [data-project]', { has: page.locator(':scope > .nav-row', { hasText: name }) });
  await project('Shop').getByRole('button', { name: 'Design', exact: true }).waitFor();
  await project('Depot').locator(':scope > .nav-row').waitFor();
  expect('Depot, which has no design library, to have no Design line', (await project('Depot').getByRole('button', { name: 'Design', exact: true }).count()) === 0);
  await project('Shop').getByRole('button', { name: 'Design', exact: true }).click();
  await page.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
  // A library with a canvas opens at its Canvas: the Library is a tab beside it.
  await page.getByRole('tab', { name: 'Library', exact: true }).click();

  // Every component, each drawn in light and in dark.
  const components = page.locator('.design-component');
  await components.nth(3).waitFor();
  const listed = await components.evaluateAll((all) => all.map((one) => one.getAttribute('data-component')));
  expect(`the five components that ship, listed (${listed})`, JSON.stringify(listed) === JSON.stringify(['article-page', 'button', 'card', 'input', 'nav-bar']));
  for (const title of ['Button', 'Input', 'Card', 'Nav bar']) {
    for (const theme of ['light', 'dark']) await page.locator(`iframe[title="${title} in ${theme}"]`).waitFor();
  }
  const frameOf = async (theme) => (await page.locator(`iframe[title="Button in ${theme}"]`).elementHandle()).contentFrame();
  /** The button's background in each variant drawn in `theme`, by the variant's name. */
  const backgrounds = async (theme) =>
    (await frameOf(theme)).evaluate(() =>
      Object.fromEntries([...document.querySelectorAll('[data-variant]')].map((one) => [one.dataset.variant, getComputedStyle(one.querySelector('[data-node="root"]')).backgroundColor])),
    );
  /** Waits until every variant drawn with the accent is `colour` in `theme`. */
  const accentIs = async (theme, colour) =>
    (await frameOf(theme)).waitForFunction(
      ([names, colour]) => names.every((name) => getComputedStyle(document.querySelector(`[data-variant="${name}"] [data-node="root"]`) ?? document.body).backgroundColor === colour),
      [WITH_ACCENT, colour],
    );
  await accentIs('light', ACCENT.light);
  await accentIs('dark', ACCENT.dark);
  const light = await backgrounds('light');
  const dark = await backgrounds('dark');
  expect(`every variant the button ships with drawn (${Object.keys(light)})`, Object.keys(light).join() === 'Primary,Secondary,Destructive,Small,Large,Disabled');
  expect(`dark to differ from light in every variant (${JSON.stringify(light)} / ${JSON.stringify(dark)})`, Object.keys(light).every((name) => light[name] !== dark[name]));
  const frameBox = await page.locator('iframe[title="Button in light"]').boundingBox();
  const drawn = await (await frameOf('light')).evaluate(() => document.documentElement.scrollHeight);
  expect(`a frame as tall as what is drawn in it (${frameBox.height} for ${drawn})`, Math.abs(frameBox.height - drawn) <= 2);
  await page.screenshot({ path: join(out, `designlib-${process.env.SCHEME ?? 'dark'}.png`) });
  await page.locator('.design-component').first().scrollIntoViewIfNeeded();
  await page.screenshot({ path: join(out, `designlib-components-${process.env.SCHEME ?? 'dark'}.png`) });

  // The accent changed in light: every variant drawn with it follows at once, and nothing else does.
  const field = (path, mode) => page.getByLabel(`${path} in ${mode}`, { exact: true });
  await field('color.accent', 'light').fill('#ff0000');
  await accentIs('light', RED);
  const changed = await backgrounds('light');
  expect(`the variants without the accent to be as they were (${JSON.stringify(changed)})`, WITHOUT.every((name) => changed[name] === light[name]));
  await accentIs('dark', ACCENT.dark);
  await field('color.accent', 'dark').fill('#00ff00');
  await accentIs('dark', GREEN);
  // The panel's own swatch follows too.
  const swatch = await page.locator('[data-token="color.accent"] [data-mode="light"] .design-swatch').evaluate((one) => getComputedStyle(one).backgroundColor);
  expect(`the accent's swatch to be what was typed (${swatch})`, swatch === RED);

  // A token that does not check is refused in its sentence, and nothing is drawn with it.
  await field('color.accent', 'light').fill('nope');
  const refusal = page.locator('.design-panel .design-wrong[role="alert"]');
  await refusal.waitFor();
  const sentence = (await refusal.textContent()).trim();
  expect(`the sentence for a colour that is not one (${sentence})`, sentence === '`color.accent` is a colour, and `nope` is not one: write `#rrggbb`, `#rrggbbaa`, or `rgb(…)`, `hsl(…)` or `oklch(…)`.');
  expect('Save to wait for tokens that check', await page.getByRole('button', { name: 'Save', exact: true }).isDisabled());
  expect('the frames to keep what last checked', (await backgrounds('light')).Primary === RED);
  await refusal.scrollIntoViewIfNeeded();
  await page.screenshot({ path: join(out, `designlib-refused-${process.env.SCHEME ?? 'dark'}.png`) });

  // Saved, the file is what the page says.
  await field('color.accent', 'light').fill('#ff0000');
  await refusal.waitFor({ state: 'detached' });
  await page.getByRole('button', { name: 'Save', exact: true }).click();
  await page.getByRole('button', { name: 'Save', exact: true }).waitFor({ state: 'detached' });
  const { stdout: written } = await cli('file', 'read', 'shop', 'design/tokens.json');
  const kept = JSON.parse(written).color.accent;
  expect(`the saved accent (${JSON.stringify(kept)})`, kept.$value === '#ff0000' && kept.$extensions.modes.dark === '#00ff00');

  // Written by another program, the page follows as it hears of it.
  const tokens = JSON.parse(written);
  tokens.color.accent.$value = '#0000ff';
  const file = join(out, 'designlib-tokens.json');
  await writeFile(file, JSON.stringify(tokens, null, 2));
  await cli('file', 'write', 'shop', 'design/tokens.json', '--from', file);
  await accentIs('light', BLUE);

  // And the daemon refuses what does not check, saying which token and why, whoever writes it.
  tokens.space['4'].$value = '16';
  await writeFile(file, JSON.stringify(tokens, null, 2));
  const refused = await cli('file', 'write', 'shop', 'design/tokens.json', '--from', file).then(
    () => null,
    (err) => String(err.stderr ?? err.message),
  );
  expect(`the daemon to refuse a dimension that is not one (${refused})`, refused?.includes('`space.4` is a dimension, and `16` is not one'));
  await accentIs('light', BLUE);

  // At a phone's width, nothing is over anything else or past the window.
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  await phone.goto(`${url}/shop/design`);
  await phone.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
  await phone.getByRole('tab', { name: 'Library', exact: true }).click();
  await phone.locator('iframe[title="Nav bar in dark"]').waitFor();
  for (const at of [0, 900, 2000, 3200]) {
    await phone.locator('.design-page .view-body').evaluate((body, at) => body.scrollTo(0, at), at);
    const wrong = await pageCrowded(phone, '.design-page');
    expect(`nothing crowded at 390 wide, scrolled ${at} (${wrong.join('; ')})`, wrong.length === 0);
  }
  const wide = await phone.evaluate(() => [...document.querySelectorAll('.design-page iframe, .design-row')].filter((one) => one.getBoundingClientRect().right > window.innerWidth + 1).length);
  expect(`no frame or token row past the window at 390 wide (${wide})`, wide === 0);
  await phone.locator('.design-page .view-body').evaluate((body) => body.scrollTo(0, 0));
  await phone.screenshot({ path: join(out, `designlib-phone-${process.env.SCHEME ?? 'dark'}.png`) });

  expect(`no errors on the page (${problems.join('; ')})`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
} finally {
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`designlib: all good; pictures in ${out}`);
