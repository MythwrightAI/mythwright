// A design as a prototype, by the files and by the boxes: on the canvas's
// Prototype tab, a tap from the sign-in button to a second screen with a
// dissolve, a hover that swaps the button's variant, an overlay opened from
// a link and closed from a button in it, and a flow named; a destination
// that is no screen refused in its sentence; a connection's end dragged
// onto another frame and that undone. Then the flow played at a phone's
// size: the button hovered and tapped through to the second screen, back,
// the overlay opened, closed from inside and from its backdrop; a node
// moved between two screens tweened by smart animate, its box measured
// half way; a command of the player run from the palette. Then the player
// in a tab of its own in the other scheme, and at a phone's width nothing
// over anything else.
//
//   DAEMON=../target/debug/factory node scripts/designprototype.mjs [out-dir]
//
// Shop is given the design library that ships (`design init`), a second
// screen and an overlay written as an agent would, and a smart animate
// said in the sign-in screen's file. The environment variables are those
// of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a design as a prototype (`docs/working/design.md`, *Prototypes*), by the
// files and by the boxes: on the Prototype tab (Alt+P), a tap from the sign-in
// button to a second screen with a dissolve, a hover swapping the button to
// another variant, an overlay opened from a link and closed from a button in
// it, a flow named; a destination that is no screen refused in its sentence by
// the client and by the daemon, nothing written; the connection drawn, its end
// dragged onto another frame, with the canvas drawn again half way by an agent
// saving another screen, and the drop landing all the same (card 985), and that
// undone. Then the flow played at a phone's size: the button hovered (drawn as
// the other variant, and back as it is left) and tapped through to the second
// screen, back by Backspace, the overlay closed from inside it and from its
// backdrop; a node matched by its id tweened by smart animate, its box measured
// half way between where it was and where it goes; the tablet's size from the
// palette. The player in a tab of its own in the other scheme; nothing crowded
// at 390 wide, the phone drawn smaller to fit.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { whileChanging } from './opening.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'designprototype-data');
const home = join(out, 'designprototype-home');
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
const SIGN_IN = 'design/screens/sign-in.json';
const MENU = 'design/screens/menu.json';
const CANVAS = 'design/canvas.json';
const read = async (path) => (await cli('file', 'read', 'shop', path)).stdout;
const put = async (path, value) => {
  const file = join(out, `designprototype-${path.replaceAll('/', '-')}`);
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
const actsOf = (path, node) => async (want, what) => saved(path, (value) => want(find(value.root, node)?.interactions ?? []), what);

// What an agent writes: a second screen with the sign-in's heading lower down (matched by its id), and an overlay.
const WELCOME = {
  name: 'welcome',
  title: 'Welcome',
  device: 'phone',
  root: {
    id: 'root',
    kind: 'frame',
    name: 'Screen',
    props: { tag: 'main' },
    style: { display: 'flex', 'flex-direction': 'column', 'min-height': '100%', padding: '{space.5}', background: '{color.surface}', color: '{color.text}' },
    children: [
      { id: 'room', kind: 'frame', name: 'Room', style: { height: '400px' } },
      { id: 'heading', kind: 'text', name: 'Heading', props: { tag: 'h1', text: 'Welcome in' }, style: { typography: '{type.heading}', color: '{color.accent}' } },
      { id: 'done', kind: 'text', name: 'Done', props: { text: 'Done' }, interactions: [{ on: 'tap', do: 'back' }] },
    ],
  },
};
const OVERLAY = {
  name: 'menu',
  title: 'Menu',
  device: { width: 300, height: 240 },
  root: {
    id: 'root',
    kind: 'frame',
    name: 'Menu',
    style: { display: 'flex', 'flex-direction': 'column', gap: '{space.3}', padding: '{space.4}', 'min-height': '100%', background: '{color.surface-raised}', color: '{color.text}' },
    children: [
      { id: 'menu-title', kind: 'text', name: 'Title', props: { tag: 'h2', text: 'Forgot it?' } },
      { id: 'close-menu', kind: 'frame', name: 'Close', props: { tag: 'button' }, style: { padding: '{space.2}', background: '{color.accent}', color: '{color.on-accent}' }, children: [{ id: 'close-label', kind: 'text', props: { text: 'Close' } }] },
    ],
  },
};

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('design', 'init', 'shop');
  await put('design/screens/welcome.json', WELCOME);
  await put(MENU, OVERLAY);
  // The sign-in's heading goes to the welcome screen by smart animate, slowly and evenly, so that half way is seen.
  const signIn = JSON.parse(await read(SIGN_IN));
  find(signIn.root, 'heading').interactions = [{ on: 'tap', do: 'navigate', to: 'welcome', transition: { type: 'smart', duration: 1600, easing: 'linear' } }];
  await put(SIGN_IN, signIn);
  await put(CANVAS, { pages: [{ id: 'screens', name: 'Screens', frames: [{ screen: 'sign-in', x: 0, y: 0 }, { screen: 'welcome', x: 500, y: 0 }, { screen: 'menu', x: 1000, y: 0 }] }] });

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
  async function signedIn(options, path = '/shop/design') {
    const context = await browser.newContext({ viewport: { width: 1440, height: 960 }, colorScheme: scheme, ...options });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}${path}`);
    await page.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
    return page;
  }
  const page = await signedIn({});
  // Opened on a busy machine, a frame may come well after the usual wait: waited for while the page still changes (`opening.mjs`).
  await whileChanging(page, page.locator('iframe[title="Sign in frame"]'), 'the sign-in screen drawn on the canvas');
  await whileChanging(page, page.locator('iframe[title="Menu frame"]'), 'the menu screen drawn on the canvas');
  const board = page.getByRole('application', { name: 'Canvas' });
  const layers = page.getByRole('navigation', { name: 'Layers' });
  const proto = page.getByRole('region', { name: 'Prototype' });
  const selectedIs = (node) => page.locator(`.edit-selected[data-selected-node="${node}"]`).waitFor();
  const pick = async (node, frame = 'sign-in') => {
    await layers.locator(`li:has(> [data-frame-layer="${frame}"]) [data-node-layer="${node}"]`).first().click();
    await selectedIs(node);
  };
  const last = () => proto.locator('.proto-one').last();
  const typed = async (scope, label, value) => {
    await scope.getByLabel(label, { exact: true }).fill(value);
    await scope.getByLabel(label, { exact: true }).press('Enter');
  };

  // The Prototype tab, by its key on the board.
  await page.locator('[data-frame="sign-in"] [data-frame-label]').click();
  await board.focus();
  await page.keyboard.press('Alt+KeyP');
  await proto.waitFor();

  // A tap from the sign-in button to the welcome screen, with a dissolve.
  await pick('submit');
  await proto.getByRole('button', { name: '+ Interaction' }).click();
  await typed(last(), 'Destination', 'welcome');
  await last().getByLabel('Animation', { exact: true }).selectOption('dissolve');
  const submitActs = actsOf(SIGN_IN, 'submit');
  await submitActs((acts) => acts[0]?.on === 'tap' && acts[0].do === 'navigate' && acts[0].to === 'welcome' && acts[0].transition?.type === 'dissolve', 'with a tap to the welcome screen, dissolving');

  // A hover that swaps the button to its Secondary variant while the pointer is on it.
  await proto.getByRole('button', { name: '+ Interaction' }).click();
  await last().getByLabel('Trigger', { exact: true }).selectOption('hover');
  await last().getByLabel('Action', { exact: true }).selectOption('swap');
  await last().getByLabel('Variant', { exact: true }).selectOption('Secondary');
  await submitActs((acts) => acts[1]?.on === 'hover' && acts[1].do === 'swap' && acts[1].variant === 'Secondary', 'with a hover swapping to Secondary');

  // The connection drawn on the canvas, from the button to the welcome frame.
  await page.locator('.canvas-link[data-link="sign-in:submit:0"][data-to="welcome"]').waitFor({ state: 'attached' });

  // An overlay opened from the link under the form, and closed from the button in it.
  await pick('forgot');
  await proto.getByRole('button', { name: '+ Interaction' }).click();
  await last().getByLabel('Action', { exact: true }).selectOption('overlay');
  await typed(last(), 'Destination', 'menu');
  await actsOf(SIGN_IN, 'forgot')((acts) => acts[0]?.do === 'overlay' && acts[0].to === 'menu', 'with the overlay opened from the link');
  await pick('close-menu', 'menu');
  await proto.getByRole('button', { name: '+ Interaction' }).click();
  await last().getByLabel('Action', { exact: true }).selectOption('close');
  await actsOf(MENU, 'close-menu')((acts) => acts[0]?.do === 'close' && acts[0].on === 'tap', 'with the menu closed from its button');

  // A destination that is no screen, refused in its sentence; nothing written.
  await pick('submit');
  const before = await read(SIGN_IN);
  await typed(proto.locator('.proto-one').first(), 'Destination', 'nowhere');
  const refusal = proto.locator('.inspect-wrong').first();
  await refusal.waitFor();
  const sentence = (await refusal.textContent()).trim();
  expect(`the refusal's sentence (${sentence})`, sentence === "`submit`'s interaction 1 goes to `nowhere`, which is no screen of the project.");
  expect('nothing written for what was refused', (await read(SIGN_IN)) === before);
  // As an agent would be told by the daemon, the same.
  const wrong = JSON.parse(before);
  find(wrong.root, 'submit').interactions[0].to = 'nowhere';
  const told = await put(SIGN_IN, wrong).then(
    () => '',
    (error) => String(error.stderr ?? error.message),
  );
  expect(`the daemon's refusal in the same sentence (${told})`, told.includes("`submit`'s interaction 1 goes to `nowhere`, which is no screen of the project."));

  // A flow named, starting at the sign-in screen.
  await page.locator('[data-frame="sign-in"] [data-frame-label]').click();
  await proto.getByRole('button', { name: /^\+ Flow from/ }).click();
  await saved(CANVAS, (value) => value.pages[0].flows?.[0]?.start === 'sign-in', 'with a flow from the sign-in screen');
  await typed(proto.locator('.proto-flow').first(), 'Flow name', 'Sign in');
  await saved(CANVAS, (value) => value.pages[0].flows?.[0]?.name === 'Sign in', 'with the flow named');
  await page.locator('.canvas-flow-start[data-flow-start="Sign in"]').waitFor();

  // The connection's end dragged onto the menu's frame goes there instead; undone, back to the welcome screen. Half way,
  // an agent saves the welcome screen and the canvas is drawn again with it, its links drawn anew: the drag goes on and
  // its drop lands all the same (card 985: a walk once had the canvas drawn again so, by an echo of a save, and the drop
  // did nothing).
  const end = await page.locator('.canvas-link[data-link="sign-in:submit:0"] [data-link-end]').boundingBox();
  const menuFrame = await page.locator('[data-frame="menu"] iframe').boundingBox();
  await page.mouse.move(end.x + end.width / 2, end.y + end.height / 2);
  await page.mouse.down();
  const halfway = { x: (end.x + end.width / 2 + menuFrame.x + menuFrame.width / 2) / 2, y: (end.y + end.height / 2 + menuFrame.y + menuFrame.height / 2) / 2 };
  await page.mouse.move(halfway.x, halfway.y, { steps: 3 });
  const saidMeanwhile = structuredClone(WELCOME);
  find(saidMeanwhile.root, 'done').props.text = 'Done here';
  await put('design/screens/welcome.json', saidMeanwhile);
  await page.frameLocator('iframe[title="Welcome frame"]').getByText('Done here', { exact: true }).waitFor();
  await page.mouse.move(menuFrame.x + menuFrame.width / 2, menuFrame.y + menuFrame.height / 2, { steps: 3 });
  await page.mouse.up();
  await submitActs((acts) => acts[0]?.to === 'menu', 'with the tap going to the menu');
  await pick('submit');
  await board.focus();
  await page.keyboard.press('Control+KeyZ');
  await submitActs((acts) => acts[0]?.to === 'welcome', 'with the drag undone');
  await page.screenshot({ path: join(out, `designprototype-canvas-${scheme}.png`) });

  // ---- Played ----------------------------------------------------------------------------
  await proto.locator('.proto-flow').first().getByRole('button', { name: '▶ Play' }).click();
  const player = page.getByRole('application', { name: 'Playing Sign in' });
  await player.waitFor();
  const shown = (screen) => page.locator(`.player[data-shown="${screen}"]`).waitFor();
  await shown('sign-in');
  expect('played at a phone’s size', (await player.getAttribute('data-device')) === 'phone');
  const holder = player.locator('.player-holder');
  expect('the phone 390 wide where it is drawn', (await holder.evaluate((one) => one.offsetWidth)) === 390);
  /** Where on the page a node of the layer's frame is drawn, the middle of it. */
  const at = (node, layer = 'screen') =>
    page.waitForFunction(
      ({ node, layer }) => {
        const holder = document.querySelector('.player-holder');
        const frames = [...holder.querySelectorAll(`iframe[data-layer="${layer}"]`)];
        const frame = frames.at(-1);
        const element = frame?.contentDocument?.querySelector(`[data-instance="${node}"], [data-node="${node}"]`);
        if (!element) return false;
        const box = element.getBoundingClientRect();
        const outer = holder.getBoundingClientRect();
        const scale = outer.width / holder.offsetWidth;
        return { x: outer.x + (frame.offsetLeft + box.x + box.width / 2) * scale, y: outer.y + (frame.offsetTop + box.y + box.height / 2) * scale };
      },
      { node, layer },
    ).then((handle) => handle.jsonValue());
  /** How a node of the screen's frame is filled, once the player has drawn the frame and the node in it: `shown` says only which screen it is drawing. */
  const background = (node) =>
    page
      .waitForFunction((node) => {
        const doc = [...document.querySelectorAll('.player-holder iframe[data-layer="screen"]')].at(-1)?.contentDocument;
        const element = doc?.querySelector(`[data-instance="${node}"]`);
        return element ? getComputedStyle(element).backgroundColor : false;
      }, node)
      .then((handle) => handle.jsonValue());

  // Hovered, the button is drawn as its Secondary variant; left, as it was.
  const idle = await background('submit');
  const button = await at('submit');
  await page.mouse.move(button.x, button.y);
  await page.waitForFunction(
    (idle) => {
      const submit = [...document.querySelectorAll('.player-holder iframe[data-layer="screen"]')].at(-1)?.contentDocument?.querySelector('[data-instance="submit"]');
      return !!submit && getComputedStyle(submit).backgroundColor !== idle;
    },
    idle,
  );
  await page.screenshot({ path: join(out, `designprototype-hover-${scheme}.png`) });
  await page.mouse.move(button.x, button.y - 200);
  await page.waitForFunction(
    (idle) => {
      const submit = [...document.querySelectorAll('.player-holder iframe[data-layer="screen"]')].at(-1)?.contentDocument?.querySelector('[data-instance="submit"]');
      return !!submit && getComputedStyle(submit).backgroundColor === idle;
    },
    idle,
  );

  // Tapped through to the welcome screen; back, by the player's key.
  await page.mouse.click(button.x, button.y);
  await shown('welcome');
  await page.locator('.player-holder iframe[data-screen="welcome"]').waitFor();
  await page.screenshot({ path: join(out, `designprototype-welcome-${scheme}.png`) });
  await player.focus();
  await page.keyboard.press('Backspace');
  await shown('sign-in');

  // The overlay opened from the link, closed from its own button; opened again, closed from its backdrop.
  const link = await at('forgot');
  await page.mouse.click(link.x, link.y);
  await page.locator('.player[data-overlays="menu"]').waitFor();
  await page.locator('.player-holder iframe[data-layer="overlay"][data-screen="menu"]').waitFor();
  await page.screenshot({ path: join(out, `designprototype-overlay-${scheme}.png`) });
  const close = await at('close-menu', 'overlay');
  await page.mouse.click(close.x, close.y);
  await page.locator('.player[data-overlays=""]').waitFor();
  await page.mouse.click(link.x, link.y);
  await page.locator('.player[data-overlays="menu"]').waitFor();
  const corner = await holder.boundingBox();
  await page.mouse.click(corner.x + 8, corner.y + 8);
  await page.locator('.player[data-overlays=""]').waitFor();
  await shown('sign-in');

  // Smart animate: the heading, matched by its id, is half way between where it was and where it goes, half way through.
  const from = await at('heading');
  const started = await page.evaluate(() => [...document.querySelectorAll('.player-holder iframe[data-layer="screen"]')].at(-1).contentDocument.querySelector('[data-node="heading"]').getBoundingClientRect().y);
  await page.mouse.click(from.x, from.y);
  const middle = await page
    .waitForFunction(() => {
      const frame = document.querySelector('.player-holder iframe[data-screen="welcome"]');
      const heading = frame?.contentDocument?.querySelector('[data-node="heading"]');
      const moving = heading?.getAnimations()[0];
      if (!moving || Number(moving.currentTime) < 600 || Number(moving.currentTime) > 1000) return false;
      return { y: heading.getBoundingClientRect().y };
    })
    .then((handle) => handle.jsonValue());
  await page.screenshot({ path: join(out, `designprototype-smart-${scheme}.png`) });
  await shown('welcome');
  const ended = await page.waitForFunction(() => {
    const heading = document.querySelector('.player-holder iframe[data-screen="welcome"]')?.contentDocument?.querySelector('[data-node="heading"]');
    return heading && heading.getAnimations().length === 0 ? heading.getBoundingClientRect().y : false;
  }).then((handle) => handle.jsonValue());
  expect(`the heading tweened: half way at ${middle.y}, between ${started} and ${ended}`, middle.y > started + 40 && middle.y < ended - 40);

  // A command of the player from the palette: the tablet's size.
  await player.focus();
  await page.keyboard.press('Control+Shift+KeyP');
  const asked = page.getByRole('combobox', { name: 'Command' });
  await asked.fill("Play at a tablet's size");
  await page.locator('.command-line[data-command="player.tablet"]').waitFor();
  await asked.press('Enter');
  await page.locator('.player[data-device="tablet"]').waitFor();
  await shown('sign-in');
  await page.screenshot({ path: join(out, `designprototype-tablet-${scheme}.png`) });
  await player.getByRole('button', { name: 'Stop playing, back to the canvas' }).click();
  await player.waitFor({ state: 'detached' });

  // In a tab of its own, in the other scheme.
  const second = await signedIn({ colorScheme: other }, `/shop/design?play=${encodeURIComponent('Sign in')}`);
  await whileChanging(second, second.locator('.player.player-alone[data-shown="sign-in"]'), 'the player opened alone on the sign-in screen');
  await second.locator('.player-holder iframe[data-screen="sign-in"]').waitFor();
  await second.screenshot({ path: join(out, `designprototype-${other}.png`) });

  // At a phone's width, nothing over anything else or past the window, the phone drawn smaller to fit.
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true }, `/shop/design?play=${encodeURIComponent('Sign in')}`);
  await whileChanging(phone, phone.locator('.player-holder iframe[data-screen="sign-in"]'), 'the player opened alone on the sign-in screen at a phone\'s width');
  const wrongs = await pageCrowded(phone, '.player');
  expect(`nothing crowded at 390 wide (${wrongs.join('; ')})`, wrongs.length === 0);
  const fitted = await phone.locator('.player-device').boundingBox();
  expect(`the phone fits the window (${fitted.width})`, fitted.x >= 0 && fitted.x + fitted.width <= 390);
  await phone.screenshot({ path: join(out, `designprototype-phone-${scheme}.png`) });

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
console.log(`designprototype: all good; pictures in ${out}`);
