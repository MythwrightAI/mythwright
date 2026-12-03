// A project's design library on its Design page (card 811): the line
// under the project that has one and not under the one that has none;
// the page's one bar, its Canvas / Library / Site switch in its middle
// and moved along by the arrows, and the canvas as large as the page
// under the bar; the Library's components as small pictures, the button
// opened in every variant in light and in dark, the two different; the
// tokens read first, a value pressed opening its editor: the accent
// changed there changing the button's background in every variant drawn
// with it at once and nothing else, put back by Escape and saved by
// Enter, in light and then in dark; a token that does not check refused
// in its sentence in the editor with nothing saved; a colour made another
// token's, a dark value made the same as light, a type style's size made
// another token's and a spacing typed as a number and its unit, each
// saved and said as it is; a token added, renamed (and refused, in its
// sentence, where a component uses it), removed and put back; the tokens
// written by another program followed; the daemon refusing a file that
// does not check; by the keys alone; and at a phone's width nothing on
// the page over anything else or past the window. Pictures in dark and in
// light.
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
  const scheme = process.env.SCHEME ?? 'dark';
  const file = async () => JSON.parse((await cli('file', 'read', 'shop', 'design/tokens.json')).stdout);

  // One bar: the switch in its middle, the canvas as large as the page under it.
  const switcher = page.getByRole('tablist', { name: 'Design' });
  await page.locator('iframe[title="Sign in frame"]').waitFor();
  const boxes = await page.evaluate(() => {
    const box = (one) => one?.getBoundingClientRect().toJSON();
    const canvas = document.querySelector('.design-page .canvas');
    return { bar: box(document.querySelector('.design-bar')), switcher: box(document.querySelector('.design-switch')), canvas: box(canvas), view: box(canvas?.closest('.view')) };
  });
  const near = (a, b) => Math.abs(a - b) <= 1;
  expect(`the switch in the middle of the bar (${JSON.stringify(boxes.switcher)} in ${JSON.stringify(boxes.bar)})`, near(boxes.switcher.x + boxes.switcher.width / 2, boxes.bar.x + boxes.bar.width / 2));
  expect(`the canvas as large as the page (${JSON.stringify(boxes.canvas)} for ${JSON.stringify(boxes.view)})`, ['x', 'y', 'width', 'height'].every((side) => near(boxes.canvas[side], boxes.view[side])));
  expect('the bar at the canvas\'s top', near(boxes.bar.y, boxes.view.y) && near(boxes.bar.width, boxes.view.width));
  // The arrows move along the switch and choose.
  await switcher.getByRole('tab', { name: 'Canvas', exact: true }).focus();
  await page.keyboard.press('ArrowRight');
  await switcher.getByRole('tab', { name: 'Library', exact: true, selected: true }).waitFor();
  await page.waitForFunction(() => document.activeElement?.getAttribute('data-part') === 'library');

  // The components as small pictures, each drawn; the button opened, in every variant in light and in dark.
  const tiles = page.locator('.dc-tile');
  await tiles.nth(4).waitFor();
  const listed = await tiles.evaluateAll((all) => all.map((one) => one.getAttribute('data-component')));
  expect(`the five components that ship, listed (${listed})`, JSON.stringify(listed) === JSON.stringify(['article-page', 'button', 'card', 'input', 'nav-bar']));
  for (const title of ['Article page', 'Button', 'Card', 'Input', 'Nav bar']) await page.locator(`iframe[title="${title}, small"]`).waitFor();
  await page.screenshot({ path: join(out, `designlib-${scheme}.png`) });
  await tiles.filter({ hasText: 'Button' }).click();
  await page.locator('iframe[title="Button in light"]').waitFor();
  await page.locator('iframe[title="Button in dark"]').waitFor();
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
  await page.screenshot({ path: join(out, `designlib-components-${scheme}.png`) });

  // Read first: a value is words and a swatch, not a field; dark is said only where it differs.
  const value = (path, mode) => page.getByRole('button', { name: `${path} in ${mode}`, exact: true });
  const editor = (path, mode) => page.getByRole('dialog', { name: `${path} in ${mode}` });
  expect('no field among the tokens until one is opened', (await page.locator('.design-tokens input, .design-tokens select').count()) === 0);
  expect('the accent said as its hex', (await value('color.accent', 'light').innerText()).trim() === '#4f46e5');
  expect('focus said as the token it refers to', (await value('color.focus', 'light').locator('.dt-ref').innerText()).trim() === 'accent');
  expect('focus in dark said as light', (await page.getByRole('button', { name: 'color.focus in dark, as light', exact: true }).innerText()).trim() === '—');
  expect(`a type style said in a few words (${await value('type.body', 'light').innerText()})`, (await value('type.body', 'light').innerText()).includes('Sans · 16 / 1.5 · Regular'));
  await page.locator('.dt-group[data-group="color"]').scrollIntoViewIfNeeded();
  await page.screenshot({ path: join(out, `designlib-tokens-${scheme}.png`) });

  // The accent changed in its editor: every variant drawn with it follows at once, nothing else does, and Escape puts it back.
  await value('color.accent', 'light').click();
  await editor('color.accent', 'light').getByLabel('Hex', { exact: true }).fill('#ff0000');
  await accentIs('light', RED);
  const changed = await backgrounds('light');
  expect(`the variants without the accent to be as they were (${JSON.stringify(changed)})`, WITHOUT.every((name) => changed[name] === light[name]));
  await accentIs('dark', ACCENT.dark);
  await page.screenshot({ path: join(out, `designlib-editing-${scheme}.png`) });
  await page.keyboard.press('Escape');
  await editor('color.accent', 'light').waitFor({ state: 'detached' });
  await accentIs('light', ACCENT.light);
  expect('Escape to give the keyboard back to the value', await value('color.accent', 'light').evaluate((one) => document.activeElement === one));
  expect('nothing saved by Escape', (await file()).color.accent.$value === '#4f46e5');

  // Enter saves it, in light and then in dark.
  await value('color.accent', 'light').click();
  await editor('color.accent', 'light').getByLabel('Hex', { exact: true }).fill('#ff0000');
  await page.keyboard.press('Enter');
  await editor('color.accent', 'light').waitFor({ state: 'detached' });
  await page.waitForFunction(() => document.querySelector('[data-token="color.accent"] [data-mode="light"]')?.textContent.includes('#ff0000'));
  await value('color.accent', 'dark').click();
  await editor('color.accent', 'dark').getByLabel('Hex', { exact: true }).fill('#00ff00');
  await accentIs('dark', GREEN);
  await editor('color.accent', 'dark').getByRole('button', { name: 'Save', exact: true }).click();
  await editor('color.accent', 'dark').waitFor({ state: 'detached' });
  const kept = (await file()).color.accent;
  expect(`the saved accent (${JSON.stringify(kept)})`, kept.$value === '#ff0000' && kept.$extensions.modes.dark === '#00ff00');
  const swatch = await page.locator('[data-token="color.accent"] [data-mode="light"] .dt-swatch').evaluate((one) => getComputedStyle(one).backgroundColor);
  expect(`the accent's swatch to be what was saved (${swatch})`, swatch === RED);

  // A token that does not check is refused in its sentence in the editor, and nothing is saved or drawn with it.
  await value('color.accent', 'light').click();
  await editor('color.accent', 'light').getByLabel('Hex', { exact: true }).fill('nope');
  const refusal = editor('color.accent', 'light').locator('.design-wrong[role="alert"]');
  await refusal.waitFor();
  const sentence = (await refusal.textContent()).trim();
  expect(`the sentence for a colour that is not one (${sentence})`, sentence === '`color.accent` is a colour, and `nope` is not one: write `#rrggbb`, `#rrggbbaa`, or `rgb(…)`, `hsl(…)` or `oklch(…)`.');
  expect('Save to wait for tokens that check', await editor('color.accent', 'light').getByRole('button', { name: 'Save', exact: true }).isDisabled());
  await page.keyboard.press('Enter');
  expect('Enter to save nothing that does not check', (await editor('color.accent', 'light').count()) === 1);
  expect('the frames to keep what last checked', (await backgrounds('light')).Primary === RED);
  await page.screenshot({ path: join(out, `designlib-refused-${scheme}.png`) });
  await page.keyboard.press('Escape');
  expect('nothing of it saved', (await file()).color.accent.$value === '#ff0000');

  // A colour made another token's: chosen by its name, and said as it.
  await value('color.focus', 'light').click();
  await editor('color.focus', 'light').getByLabel('Value: a token or a value', { exact: true }).selectOption('color.danger');
  await page.keyboard.press('Enter');
  await editor('color.focus', 'light').waitFor({ state: 'detached' });
  await page.waitForFunction(() => document.querySelector('[data-token="color.focus"] [data-mode="light"] .dt-ref')?.textContent === 'danger');
  expect('focus saved as a reference', (await file()).color.focus.$value === '{color.danger}');
  // A dark value made the same as light: nothing written for dark, and said as a dash.
  await value('color.text', 'dark').click();
  await editor('color.text', 'dark').getByLabel('Same as light').check();
  await page.keyboard.press('Enter');
  await page.getByRole('button', { name: 'color.text in dark, as light', exact: true }).waitFor();
  expect('the text colour with nothing for dark', (await file()).color.text.$extensions === undefined);
  // A type style's size made another token's, field by field.
  await value('type.body', 'light').click();
  await editor('type.body', 'light').getByLabel('Size: a token or a value', { exact: true }).selectOption('font.size.lg');
  await page.screenshot({ path: join(out, `designlib-type-${scheme}.png`) });
  await page.keyboard.press('Enter');
  await editor('type.body', 'light').waitFor({ state: 'detached' });
  expect('the body saved at the large size', (await file()).type.body.$value.fontSize === '{font.size.lg}');
  await page.waitForFunction(() => document.querySelector('[data-token="type.body"] [data-mode="light"]')?.textContent.includes('Sans · 20 / 1.5 · Regular'));
  // A spacing typed as a number, its unit beside it.
  await value('space.4', 'light').click();
  await editor('space.4', 'light').getByLabel('Value', { exact: true }).fill('20');
  await editor('space.4', 'light').getByLabel('Value unit', { exact: true }).selectOption('rem');
  await page.keyboard.press('Enter');
  await editor('space.4', 'light').waitFor({ state: 'detached' });
  expect(`the spacing saved as typed (${(await file()).space['4'].$value})`, (await file()).space['4'].$value === '20rem');

  // A token added at its group's end, renamed in place, refused a name a component uses, removed and put back.
  const colours = page.locator('.dt-group[data-group="color"]');
  await colours.getByRole('button', { name: '+ Add', exact: true }).click();
  await page.getByLabel("A new token's name in color", { exact: true }).fill('brand');
  await page.keyboard.press('Enter');
  await page.locator('[data-token="color.brand"]').waitFor();
  expect('the new colour saved, the group\'s last one\'s value to begin with', (await file()).color.brand.$value === (await file())['color']['text-muted'].$value);
  const more = (path) => page.getByRole('button', { name: `${path}: more`, exact: true });
  await more('color.brand').click();
  await page.getByRole('menuitem', { name: 'Rename', exact: true }).click();
  await page.getByLabel("color.brand's name", { exact: true }).fill('ink');
  await page.keyboard.press('Enter');
  await page.locator('[data-token="color.ink"]').waitFor();
  expect('the colour renamed', 'ink' in (await file()).color && !('brand' in (await file()).color));
  await more('color.danger').click();
  await page.getByRole('menuitem', { name: 'Rename', exact: true }).click();
  await page.getByLabel("color.danger's name", { exact: true }).fill('alarm');
  await page.keyboard.press('Enter');
  const renameRefused = page.locator('[data-token="color.danger"] .dt-refused');
  await renameRefused.waitFor();
  expect(`the rename refused, a component using it (${await renameRefused.innerText()})`, /color\.danger/.test(await renameRefused.innerText()));
  await page.keyboard.press('Escape');
  expect('danger kept', 'danger' in (await file()).color);
  await more('color.ink').click();
  await page.getByRole('menuitem', { name: 'Remove', exact: true }).click();
  await page.locator('[data-token="color.ink"]').waitFor({ state: 'detached' });
  expect('the colour removed', !('ink' in (await file()).color));
  await page.locator('.toast', { hasText: 'Removed color.ink.' }).getByRole('button', { name: 'Undo', exact: true }).click();
  await page.locator('[data-token="color.ink"]').waitFor();
  expect('the colour put back', 'ink' in (await file()).color);
  await more('color.accent').click();
  await page.getByRole('menuitem', { name: 'Remove', exact: true }).click();
  await page.locator('.toast.bad', { hasText: 'color.accent' }).waitFor();
  expect('the accent, which components use, not removed', 'accent' in (await file()).color);

  // By the keys alone: a value has the keyboard, Enter opens its editor with its field, Escape closes it.
  await value('color.surface', 'light').focus();
  await page.keyboard.press('Enter');
  await editor('color.surface', 'light').waitFor();
  expect('the editor with the keyboard', await editor('color.surface', 'light').evaluate((one) => one.contains(document.activeElement)));
  await page.keyboard.press('Escape');
  await editor('color.surface', 'light').waitFor({ state: 'detached' });

  // Written by another program, the page follows as it hears of it.
  const tokens = await file();
  tokens.color.accent.$value = '#0000ff';
  const written = join(out, 'designlib-tokens.json');
  await writeFile(written, JSON.stringify(tokens, null, 2));
  await cli('file', 'write', 'shop', 'design/tokens.json', '--from', written);
  await accentIs('light', BLUE);

  // And the daemon refuses what does not check, saying which token and why, whoever writes it.
  tokens.space['4'].$value = '16';
  await writeFile(written, JSON.stringify(tokens, null, 2));
  const refused = await cli('file', 'write', 'shop', 'design/tokens.json', '--from', written).then(
    () => null,
    (err) => String(err.stderr ?? err.message),
  );
  expect(`the daemon to refuse a dimension that is not one (${refused})`, refused?.includes('`space.4` is a dimension, and `16` is not one'));
  await accentIs('light', BLUE);

  // At a phone's width, nothing is over anything else or past the window, and an editor is wholly in it.
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  await phone.goto(`${url}/shop/design`);
  await phone.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
  await phone.getByRole('tab', { name: 'Library', exact: true }).click();
  await phone.locator('iframe[title="Nav bar, small"]').waitFor();
  for (const at of [0, 900, 2000, 3200]) {
    await phone.locator('.design-page .design-scroll').evaluate((body, at) => body.closest('.view').scrollTo(0, at), at);
    const wrong = await pageCrowded(phone, '.design-page');
    expect(`nothing crowded at 390 wide, scrolled ${at} (${wrong.join('; ')})`, wrong.length === 0);
  }
  const wide = await phone.evaluate(() => [...document.querySelectorAll('.design-page iframe, .dt-row, .design-bar')].filter((one) => one.getBoundingClientRect().right > window.innerWidth + 1).length);
  expect(`no picture, token line or bar past the window at 390 wide (${wide})`, wide === 0);
  await phone.locator('.design-page .design-scroll').evaluate((body) => body.closest('.view').scrollTo(0, 0));
  await phone.screenshot({ path: join(out, `designlib-phone-${scheme}.png`) });
  await phone.getByRole('button', { name: 'type.heading in light', exact: true }).tap();
  const small = await phone.getByRole('dialog', { name: 'type.heading in light' }).boundingBox();
  expect(`the editor wholly in the phone (${JSON.stringify(small)})`, small.x >= 0 && small.x + small.width <= 390 && small.y >= 0 && small.y + small.height <= 844);
  await phone.screenshot({ path: join(out, `designlib-phone-editing-${scheme}.png`) });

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
