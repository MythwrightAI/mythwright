// Components and their instances on a design canvas, by the boxes and by
// the files: an instance of the library's card put in a screen, the text
// and colour of a node inside it overridden; its main component changed
// by another program and the instance following while its overrides stay,
// one whose node is gone marked unused; a variant picked; a child put in
// a named slot; an instance detached and the detach undone; a component
// made from a selection with an instance left in its place; the main
// component gone to and changed on the canvas, its instance following; a
// component given an instance of itself refused in its sentence; a canvas
// command run from the palette. Then the same page in the other scheme,
// and at a phone's width nothing over anything else.
//
//   DAEMON=../target/debug/factory node scripts/designcomponents.mjs [out-dir]
//
// Shop is given the design library that ships (`design init`) and a
// panel with two slots. The environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'designcomponents-data');
const home = join(out, 'designcomponents-home');
const scheme = process.env.SCHEME ?? 'dark';
const other = scheme === 'dark' ? 'light' : 'dark';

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
const SCREEN = 'design/screens/sign-in.json';
const read = async (path) => (await cli('file', 'read', 'shop', path)).stdout;
const put = async (path, value) => {
  const file = join(out, `designcomponents-${path.replaceAll('/', '-')}`);
  await writeFile(file, `${JSON.stringify(value, null, 2)}\n`);
  await cli('file', 'write', 'shop', path, '--from', file);
};
const find = (node, id) => (node.id === id ? node : (node.children ?? []).map((child) => find(child, id)).find(Boolean));
/** A file once it is as `want` says, read again until it is (each read a command; no waiting else). */
const saved = async (path, want, what) => {
  for (let tries = 0; tries < 300; tries += 1) {
    const text = await read(path).catch(() => null);
    if (text !== null && want(JSON.parse(text))) return JSON.parse(text);
  }
  throw new Error(`expected ${path} to be saved ${what}; it is ${await read(path).catch(() => 'not there')}`);
};
const screenSaved = (want, what) => saved(SCREEN, (screen) => want(screen.root), what);

const PANEL = {
  name: 'panel',
  title: 'Panel',
  notes: 'Two places to put things: a top and a bottom.',
  root: {
    id: 'root',
    kind: 'frame',
    name: 'Panel',
    style: { display: 'flex', 'flex-direction': 'column', gap: '{space.2}', padding: '{space.2}', 'border-width': '1px', 'border-style': 'solid', 'border-color': '{color.border}' },
    children: [
      { id: 'top', kind: 'slot', name: 'Top', props: { name: 'top' }, style: { display: 'flex', 'min-height': '8px' } },
      { id: 'bottom', kind: 'slot', name: 'Bottom', props: { name: 'bottom' }, style: { display: 'flex', 'min-height': '8px' } },
    ],
  },
};

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('design', 'init', 'shop');
  await put('design/components/panel.json', PANEL);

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
  async function signedIn(options) {
    const context = await browser.newContext({ viewport: { width: 1440, height: 960 }, colorScheme: scheme, ...options });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/shop/design`);
    await page.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
    await page.locator('iframe[title="Sign in frame"]').waitFor();
    return page;
  }
  const page = await signedIn({});
  const board = page.getByRole('application', { name: 'Canvas' });
  const layers = page.getByRole('navigation', { name: 'Layers' });
  const inspector = page.getByRole('region', { name: 'Inspector' });
  /** What the sign-in frame draws, asked of its document once it holds what `selector` finds. */
  const inFrame = async (selector, ask = (element) => element.textContent, title = 'Sign in frame') => {
    const handle = await page.waitForFunction(
      ({ selector, title }) => {
        const doc = document.querySelector(`iframe[title="${title}"]`)?.contentDocument;
        return doc?.readyState === 'complete' && doc.querySelector(selector);
      },
      { selector, title },
    );
    return handle.evaluate(ask);
  };
  /**
   * Waits until the sign-in frame's element `selector` is drawn as `want` says: its words (`text`, or words it
   * `has`), its `color` or `background` as computed, and nothing in it found by `lacks`.
   */
  const drawn = (selector, want = {}) =>
    page.waitForFunction(
      ({ selector, want }) => {
        const doc = document.querySelector('iframe[title="Sign in frame"]')?.contentDocument;
        const element = doc?.readyState === 'complete' ? doc.querySelector(selector) : null;
        if (!element) return false;
        const style = getComputedStyle(element);
        return (
          (want.text === undefined || element.textContent === want.text) &&
          (want.has === undefined || element.textContent.includes(want.has)) &&
          (want.color === undefined || style.color === want.color) &&
          (want.background === undefined || style.backgroundColor === want.background) &&
          (want.lacks === undefined || !element.querySelector(want.lacks))
        );
      },
      { selector, want },
    );
  const selectedIs = (node) => page.locator(`.edit-selected[data-selected-node="${node}"]`).waitFor();
  const pick = async (node, frame = 'sign-in') => {
    await layers.locator(`li:has(> [data-frame-layer="${frame}"]) [data-node-layer="${node}"]`).first().click();
    await selectedIs(node);
  };
  await page.locator('[data-frame="sign-in"] [data-frame-label]').click();
  await page.keyboard.press('Shift+Digit2');

  // An instance of the card put in the intro.
  await pick('intro');
  await page.locator('[data-insert-component="card"]').click();
  await screenSaved((root) => find(root, 'card')?.kind === 'instance', 'with a card in the intro');
  await selectedIs('card');
  await inFrame('[data-instance="card"] [data-of="card"][data-path="title"]');

  // Its title overridden, by going inside it: its text and its colour, each marked overridden.
  const title = await page.evaluate(() => {
    const frame = document.querySelector('iframe[title="Sign in frame"]');
    const inner = frame.contentDocument.querySelector('[data-of="card"][data-path="title"]').getBoundingClientRect();
    const outer = frame.getBoundingClientRect();
    const scale = outer.width / frame.offsetWidth;
    return { x: outer.x + (inner.x + inner.width / 2) * scale, y: outer.y + (inner.y + inner.height / 2) * scale };
  });
  await page.mouse.dblclick(title.x, title.y);
  await selectedIs('card/title');
  await inspector.locator('.inspect-inside').waitFor();
  await inspector.getByLabel('Text', { exact: true }).fill('Pro plan');
  await inspector.getByLabel('Text', { exact: true }).press('Tab');
  await screenSaved((root) => find(root, 'card').props.overrides?.title?.text === 'Pro plan', 'with the title overridden');
  await inspector.getByLabel('Text colour', { exact: true }).fill('{color.danger}');
  await inspector.getByLabel('Text colour', { exact: true }).press('Enter');
  await screenSaved((root) => find(root, 'card').props.overrides?.title?.style?.color === '{color.danger}', 'with the colour overridden');
  await drawn('[data-of="card"][data-path="title"]', { text: 'Pro plan', color: 'rgb(220, 38, 38)' });
  await inspector.locator('[data-prop="text"][data-overridden="true"] .inspect-over').waitFor();
  await inspector.locator('[data-property="color"][data-overridden="true"]').waitFor();
  await page.screenshot({ path: join(out, `designcomponents-override-${scheme}.png`) });

  // The main component changed by another program (as an agent would): the instance follows, its overrides stay;
  // an override of a node taken out of it is kept, and said to be unused.
  const screen = JSON.parse(await read(SCREEN));
  find(screen.root, 'card').props.overrides.body = { text: 'Gone soon' };
  await put(SCREEN, screen);
  await drawn('[data-of="card"][data-path="body"]', { text: 'Gone soon' });
  const card = JSON.parse(await read('design/components/card.json'));
  card.root.style.background = '{color.accent}';
  card.root.children = card.root.children.filter((child) => child.id !== 'body');
  await put('design/components/card.json', card);
  await drawn('[data-instance="card"]', { background: 'rgb(79, 70, 229)', lacks: '[data-path="body"]' });
  await drawn('[data-of="card"][data-path="title"]', { text: 'Pro plan', color: 'rgb(220, 38, 38)' });
  await pick('card');
  await inspector.locator('[data-override="body"][data-unused="true"]').waitFor();
  expect('the title override in use', (await inspector.locator('[data-override="title"]:not([data-unused])').count()) === 1);
  expect('the unused override kept in the file', find(JSON.parse(await read(SCREEN)).root, 'card').props.overrides.body.text === 'Gone soon');

  // A variant picked for the sign-in button: its tone is the variant's, its words its own.
  await pick('submit');
  await inspector.getByLabel('Variant', { exact: true }).selectOption('Destructive');
  await screenSaved((root) => find(root, 'submit').props.variant === 'Destructive', 'with the variant picked');
  await drawn('[data-instance="submit"]', { background: 'rgb(220, 38, 38)', has: 'Sign in' });
  await inspector.locator('[data-prop="variant"][data-overridden="true"]').waitFor();

  // A child put in a named slot: given to the panel, it goes in the first slot, and then in the one picked.
  await pick('form');
  await page.locator('[data-insert-component="panel"]').click();
  await screenSaved((root) => find(root, 'panel')?.kind === 'instance', 'with a panel in the form');
  await selectedIs('panel');
  await board.focus();
  await page.keyboard.press('Alt+KeyT');
  await screenSaved((root) => (find(root, 'panel').children ?? []).some((child) => child.id === 'text'), 'with a text given to the panel');
  await drawn('[data-of="panel"][data-path="top"] [data-node="text"]');
  await selectedIs('text');
  await inspector.getByLabel('Slot', { exact: true }).selectOption('bottom');
  await screenSaved((root) => find(root, 'text').slot === 'bottom', 'with the text in the bottom slot');
  await drawn('[data-of="panel"][data-path="bottom"] [data-node="text"]');
  await page.screenshot({ path: join(out, `designcomponents-slot-${scheme}.png`) });

  // Detached into plain nodes with its overrides laid in, and the detach undone exactly.
  const before = await read(SCREEN);
  await pick('card');
  await board.focus();
  await page.keyboard.press('Control+Alt+KeyB');
  await screenSaved((root) => find(root, 'card').kind === 'frame' && JSON.stringify(find(root, 'card')).includes('Pro plan'), 'with the card detached');
  await drawn('[data-node="card"]:not([data-instance])');
  await board.focus();
  await page.keyboard.press('Control+KeyZ');
  await saved(SCREEN, (value) => JSON.stringify(value) === JSON.stringify(JSON.parse(before)), 'as it was before the detach, exactly');
  await drawn('[data-instance="card"]');

  // A component made from a selection: its file, an instance in its place, and its frame on the canvas.
  await pick('forgot');
  await board.focus();
  await page.keyboard.press('Control+Alt+KeyK');
  const made = await saved('design/components/forgot.json', (value) => value.root?.kind === 'text', 'as a component of the link');
  expect('the component holding what was selected', made.root.props.text === 'Forgot your password?');
  await screenSaved((root) => find(root, 'forgot')?.kind === 'instance' && find(root, 'forgot').props.component === 'forgot', 'with an instance in its place');
  await page.locator('[data-frame="component:forgot"]').waitFor();
  await drawn('[data-instance="forgot"]', { text: 'Forgot your password?' });

  // The main component gone to from its instance, and changed there: the instance in the screen follows.
  await pick('panel');
  await board.focus();
  await page.keyboard.press('Alt+KeyG');
  await page.locator('[data-frame="component:panel"][aria-selected="true"]').waitFor();
  await page.locator('iframe[title="Panel frame"]').waitFor();
  await pick('root', 'component:panel');
  await inspector.getByLabel('Fill', { exact: true }).fill('{color.accent}');
  await inspector.getByLabel('Fill', { exact: true }).press('Enter');
  await saved('design/components/panel.json', (value) => value.root.style.background === '{color.accent}', 'with its background changed on the canvas');
  await drawn('[data-instance="panel"]', { background: 'rgb(79, 70, 229)' });

  // A component given an instance of itself is refused, in its sentence, and nothing is written.
  const panelBefore = await read('design/components/panel.json');
  await page.locator('[data-insert-component="panel"]').click();
  const refusal = inspector.locator('.inspect-wrong').first();
  await refusal.waitFor();
  const sentence = (await refusal.textContent()).trim();
  expect(`the refusal's sentence (${sentence})`, sentence === 'The component `panel` would hold itself: `panel` → `panel`. An instance cannot be inside the component it is an instance of.');
  expect('nothing written for what was refused', (await read('design/components/panel.json')) === panelBefore);
  await page.screenshot({ path: join(out, `designcomponents-main-${scheme}.png`) });

  // A canvas command run from the palette.
  await board.focus();
  await page.keyboard.press('Control+Shift+KeyP');
  const asked = page.getByRole('combobox', { name: 'Command' });
  await asked.fill('Zoom to 100%');
  await page.locator('.command-line[data-command="canvas.zoom-actual"]').waitFor();
  await asked.press('Enter');
  await page.locator('.canvas-zoom', { hasText: '100%' }).waitFor();

  // The other scheme: an instance's node selected inside it, its overrides said.
  const second = await signedIn({ colorScheme: other });
  await second.getByRole('navigation', { name: 'Layers' }).locator('li:has(> [data-frame-layer="sign-in"]) [data-node-layer="card"]').click();
  await second.getByRole('region', { name: 'Inspector' }).locator('[data-override="title"]').waitFor();
  await second.screenshot({ path: join(out, `designcomponents-${other}.png`) });

  // At a phone's width, nothing over anything else or past the window, with an instance selected.
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  await phone.getByRole('navigation', { name: 'Layers' }).locator('li:has(> [data-frame-layer="sign-in"]) [data-node-layer="card"]').click();
  await phone.locator('.edit-selected[data-selected-node="card"]').waitFor();
  for (const at of [0, 600, 1200, 1800]) {
    await phone.locator('.design-page .design-scroll').evaluate((body, at) => body.scrollTo(0, at), at);
    const wrong = await pageCrowded(phone, '.design-page');
    expect(`nothing crowded at 390 wide, scrolled ${at} (${wrong.join('; ')})`, wrong.length === 0);
  }
  await phone.screenshot({ path: join(out, `designcomponents-phone-${scheme}.png`) });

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
console.log(`designcomponents: all good; pictures in ${out}`);
