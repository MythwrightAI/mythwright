// Auto-layout first on the canvas (card 910, C10), by element boxes and by the screen's file.
//
//   DAEMON=../target/debug/factory node scripts/designauto.mjs [out-dir]
//
// Shop's home screen, framed as it is and again at the phone breakpoint: a card 600px wide, a node placed freely by
// the screen's own style, and two texts one under the other.
// - In the phone frame, the card is made Hug in the inspector: `auto` is written at phone, the card hugs its words
//   there (no longer 600px wide in a frame 390px wide) and is 600px still in the desktop frame; the inspector reads
//   `auto` as Hug.
// - In the desktop frame, the card's right handle dragged onto its parent's inner edge is Fill (`100%`).
// - In the phone frame, the node placed freely is put back in flow from the palette: `static` at phone, in flow there
//   and placed freely still in the desktop frame; then placed freely again at phone, where it was drawn.
// - The two texts wrapped in auto layout (Shift+A): a frame that lays them out down, at the first one's place; and
//   that frame taken away again from the palette.
// - In the phone frame, a text moved among its siblings: the order changes at every width, and the canvas says so.
// - A new image fills its parent; the inspector notes a node placed freely and a width wider than phone.
// - The library that ships, its sign-in screen and components, is drawn with every element's box as it was before.
// Pictures in the scheme `SCHEME` says (dark unless it says light).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'designauto-data');
const home = join(out, 'designauto-home');
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const HOME = 'design/screens/home.json';
const read = async (path) => (await cli('file', 'read', 'shop', path)).stdout;
const put = async (path, value) => {
  const file = join(out, `designauto-${path.replaceAll('/', '-')}`);
  await writeFile(file, `${JSON.stringify(value, null, 2)}\n`);
  await cli('file', 'write', 'shop', path, '--from', file);
};
const find = (node, id) => (node.id === id ? node : (node.children ?? []).map((child) => find(child, id)).find(Boolean));
const saved = async (want, what) => {
  for (let tries = 0; tries < 400; tries += 1) {
    const value = JSON.parse(await read(HOME));
    if (want(value)) return value;
  }
  throw new Error(`expected the home screen to be saved ${what}; it is ${await read(HOME)}`);
};

const SCREEN = {
  name: 'home',
  title: 'Home',
  device: 'desktop',
  root: {
    id: 'root', kind: 'frame', props: { tag: 'main' }, style: { padding: '24px', display: 'flex', 'flex-direction': 'column', gap: '16px', 'min-height': '100%' },
    children: [
      { id: 'card', kind: 'frame', name: 'Card', style: { width: '600px', padding: '12px', background: '#3b82f6' }, children: [{ id: 'word', kind: 'text', props: { tag: 'p', text: 'Hi' } }] },
      { id: 'badge', kind: 'text', name: 'Badge', props: { tag: 'p', text: 'New' }, style: { position: 'absolute', left: '300px', top: '200px' } },
      { id: 'one', kind: 'text', name: 'One', props: { tag: 'p', text: 'One' } },
      { id: 'two', kind: 'text', name: 'Two', props: { tag: 'p', text: 'Two' } },
    ],
  },
};

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('design', 'init', 'shop');
  await put(HOME, SCREEN);
  await put('design/canvas.json', { pages: [{ id: 'web', name: 'Web', frames: [{ screen: 'home', x: 0, y: 0 }, { screen: 'home', breakpoint: 'phone', x: 1400, y: 0 }, { screen: 'sign-in', x: 0, y: 1000 }] }] });

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1440, height: 960 }, colorScheme: scheme });
  const page = await context.newPage();
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });

  // ── The library that ships, drawn before C10's defaults touch anything: every element's box ─────────────────
  const boxesOf = (key) =>
    page.locator(`iframe[data-screen="${key}"]`).evaluate((frame) =>
      [...frame.contentDocument.querySelectorAll('[data-node], [data-instance]')].map((one) => {
        const box = one.getBoundingClientRect();
        return `${one.dataset.node ?? one.dataset.instance} ${Math.round(box.x)} ${Math.round(box.y)} ${Math.round(box.width)} ${Math.round(box.height)}`;
      }),
    );
  await page.goto(`${url}/shop/design`);
  await page.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
  await page.locator('iframe[data-screen="sign-in"]').waitFor();
  await page.waitForFunction(() => document.querySelector('iframe[data-screen="sign-in"]')?.contentDocument?.querySelector('[data-node="forgot"]'));
  const before = await boxesOf('sign-in');
  expect('the sign-in screen drawn', before.length > 5);

  const board = page.getByRole('application', { name: 'Canvas' });
  const layers = page.getByRole('navigation', { name: 'Layers' });
  const inspector = page.getByRole('region', { name: 'Inspector' });
  const pick = async (frame, node) => {
    await layers.locator(`li:has(> [data-frame-layer="${frame}"]) [data-node-layer="${node}"]`).first().click();
    await page.locator(`.edit-selected[data-selected-node="${node}"]`).first().waitFor();
  };
  const widthIn = (key, node) =>
    page.locator(`iframe[data-screen="${key}"]`).evaluate((frame, node) => frame.contentDocument.querySelector(`[data-node="${node}"]`)?.getBoundingClientRect().width ?? -1, node);
  const positionIn = (key, node) =>
    page.locator(`iframe[data-screen="${key}"]`).evaluate((frame, node) => {
      const one = frame.contentDocument.querySelector(`[data-node="${node}"]`);
      return one ? frame.contentWindow.getComputedStyle(one).position : 'gone';
    }, node);
  const palette = async (title, id) => {
    await board.focus();
    await page.keyboard.press('Control+Shift+P');
    const dialog = page.locator('.commands-dialog');
    await dialog.waitFor();
    await page.keyboard.type(title);
    await dialog.locator(`.command-line[data-command="${id}"]`).first().waitFor();
    for (let tries = 0; tries < 50 && (await dialog.locator('.command-line[aria-selected="true"]').getAttribute('data-command').catch(() => null)) !== id; tries += 1) await page.keyboard.press('ArrowDown');
    await page.keyboard.press('Enter');
  };
  await page.locator('iframe[data-screen="home@phone"]').waitFor();
  await page.waitForFunction(() => document.querySelector('iframe[data-screen="home@phone"]')?.contentDocument?.querySelector('[data-node="card"]'));

  // ── Hug at phone, in the inspector: `auto` there, the desktop frame's card 600px still ────────────────────
  await pick('home@phone', 'card');
  await inspector.locator('.inspect-breakpoint[data-breakpoint="phone"]').waitFor();
  await inspector.locator('.inspect-field[data-property="width"] select').selectOption('hug');
  const hugged = await saved((screen) => find(screen.root, 'card').at?.phone?.width === 'auto', 'with the card hugging at phone');
  expect('the card 600px in its own style still', find(hugged.root, 'card').style.width === '600px');
  await page.waitForFunction(() => {
    const doc = document.querySelector('iframe[data-screen="home@phone"]')?.contentDocument;
    const card = doc?.querySelector('[data-node="card"]');
    return card && card.getBoundingClientRect().width < 400;
  });
  expect(`the desktop frame's card 600px wide, got ${await widthIn('home', 'card')}`, Math.abs((await widthIn('home', 'card')) - 600) < 1);
  expect('the inspector reading auto as Hug', (await inspector.locator('.inspect-field[data-property="width"] select').inputValue()) === 'hug');
  await page.screenshot({ path: `${out}/designauto-01-hug-${scheme}.png` });

  // ── Fill by the handle, in the desktop frame ──────────────────────────────────────────────────────────────
  await pick('home', 'card');
  const handle = await page.locator('.edit-selected [data-handle="e"]').boundingBox();
  const frameBox = await page.locator('iframe[data-screen="home"]').boundingBox();
  const scale = frameBox.width / Number(await page.locator('iframe[data-screen="home"]').getAttribute('width'));
  const aim = frameBox.x + (Number(await page.locator('iframe[data-screen="home"]').getAttribute('width')) - 24) * scale;
  await page.mouse.move(handle.x + handle.width / 2, handle.y + handle.height / 2);
  await page.mouse.down();
  await page.mouse.move(aim - 2 * scale, handle.y + handle.height / 2, { steps: 12 });
  await page.mouse.up();
  await saved((screen) => find(screen.root, 'card').style.width === '100%', 'with the card made Fill by its handle');

  // ── Place in flow at phone, from the palette; then placed freely again there ─────────────────────────────
  await pick('home@phone', 'badge');
  await inspector.locator('.inspect-warn', { hasText: 'Placed freely' }).waitFor();
  await palette('Put the selection back in flow', 'design.place-in-flow');
  await saved((screen) => find(screen.root, 'badge').at?.phone?.position === 'static', 'with the badge in flow at phone');
  await page.waitForFunction(() => {
    const frame = document.querySelector('iframe[data-screen="home@phone"]');
    const badge = frame?.contentDocument?.querySelector('[data-node="badge"]');
    return badge && frame.contentWindow.getComputedStyle(badge).position === 'static';
  });
  expect(`the badge placed freely still in the desktop frame, got ${await positionIn('home', 'badge')}`, (await positionIn('home', 'badge')) === 'absolute');
  await page.screenshot({ path: `${out}/designauto-02-in-flow-${scheme}.png` });
  await pick('home@phone', 'badge');
  await palette('Place the selection freely', 'design.place-freely');
  await saved((screen) => find(screen.root, 'badge').at?.phone?.position === 'absolute' && /^\d+px$/.test(find(screen.root, 'badge').at.phone.left ?? ''), 'with the badge placed freely at phone, where it was drawn');

  // ── Wrap in auto layout (Shift+A), and the frame taken away again ────────────────────────────────────────
  await pick('home', 'one');
  await layers.locator('li:has(> [data-frame-layer="home"]) [data-node-layer="two"]').first().click({ modifiers: ['Shift'] });
  await page.locator('.edit-selected[data-selected-node="two"]').first().waitFor();
  await board.focus();
  await page.keyboard.press('Shift+KeyA');
  const wrapped = await saved((screen) => screen.root.children.some((child) => child.kind === 'frame' && (child.children ?? []).map((one) => one.id).join(' ') === 'one two'), 'with one and two wrapped in a frame');
  const frame = wrapped.root.children.find((child) => child.kind === 'frame' && (child.children ?? []).some((one) => one.id === 'one'));
  expect(`the frame laying them out down, at their place, got ${JSON.stringify(frame.style)}`, frame.style.display === 'flex' && frame.style['flex-direction'] === 'column' && wrapped.root.children.indexOf(frame) === 2);
  await page.screenshot({ path: `${out}/designauto-03-wrapped-${scheme}.png` });
  await palette('Remove auto layout', 'design.unwrap');
  await saved((screen) => screen.root.children.map((one) => one.id).join(' ') === 'card badge one two', 'with the frame taken away, its children in its place');

  // ── A move among siblings in the phone frame: at every width, said so ───────────────────────────────────
  await pick('home@phone', 'two');
  await board.focus();
  await page.keyboard.press('ArrowUp');
  await saved((screen) => screen.root.children.map((one) => one.id).join(' ') === 'card badge two one', 'with two before one');
  // Seen up close, so that its middle is far from its handles; pressed there and dragged down past the one after it.
  await board.focus();
  await page.keyboard.press('Shift+Digit2');
  const box = await page.locator('.edit-selected[data-selected-node="two"]').first().boundingBox();
  const next = await page.evaluate(() => {
    const frame = document.querySelector('iframe[data-screen="home@phone"]');
    const outer = frame.getBoundingClientRect();
    const scale = outer.width / frame.offsetWidth;
    const one = frame.contentDocument.querySelector('[data-node="one"]').getBoundingClientRect();
    return { y: outer.y + (one.y + one.height) * scale, scale };
  });
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width / 2, next.y + 4 * next.scale, { steps: 12 });
  await page.mouse.up();
  await page.locator('.toast', { hasText: 'The order is the same at every width' }).waitFor();

  // ── A new image fills; the notes of a width wider than phone ─────────────────────────────────────────────
  await pick('home', 'root');
  await board.focus();
  await page.keyboard.press('Alt+KeyI');
  const imaged = await saved((screen) => screen.root.children.some((one) => one.kind === 'image'), 'with an image put in');
  const image = imaged.root.children.find((one) => one.kind === 'image');
  expect(`a new image filling its parent, got ${JSON.stringify(image.style)}`, image.style.width === '100%' && image.style['aspect-ratio'] === '4 / 3');
  await pick('home', image.id);
  const field = inspector.locator('.inspect-field[data-property="width"] select');
  await field.selectOption('fixed');
  await saved((screen) => find(screen.root, image.id).style.width === '120px', 'with the image 120px');
  const input = inspector.locator('.inspect-field[data-property="width"] input');
  await input.fill('800');
  await input.press('Enter');
  await saved((screen) => /^800(px)?$/.test(String(find(screen.root, image.id).style.width)), 'with the image 800px');
  await inspector.locator('.inspect-warn', { hasText: 'Wider than phone' }).waitFor();
  await page.screenshot({ path: `${out}/designauto-04-noted-${scheme}.png` });

  // ── What shipped, drawn as it was ────────────────────────────────────────────────────────────────────────
  const after = await boxesOf('sign-in');
  expect(`every box of the sign-in screen as it was: ${after.filter((one, at) => one !== before[at]).slice(0, 3).join('; ')}`, JSON.stringify(after) === JSON.stringify(before));

  await browser.close();
  browser = null;
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
