// A project's Design page (card 811) by touch at a phone's width and a tablet's (card 823), by the boxes.
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/phonedesign.mjs [out-dir]
//
// Ada owns the factory and Shop, with the design library that ships and a designer that is the stand-in
// (`cli-standin`), asked once from the command line for a welcome screen, whose card waits for review. At 390 by 844
// and at 820 by 1180, touched, in the scheme it runs in (SCHEME), each of these is gone to and held: nothing over
// anything else or past the window's sides (`crowded.mjs`), what lies over the page wholly on the screen, and what is
// pressed at least 44 px each way (`touched.mjs`):
//
//   - the Canvas: the bar (what the page is called, the switch, its tools, "…" at a phone's width) and the board
//     under it; the "…" menu; the layers' page picker and its list; the Insert tiles; a node chosen in the layers and
//     the inspector's property rows, the Border's sides and the independent corners pressed;
//   - the designer's pill and its panel, and the card in review opened from it in the drawer, its head on the screen;
//   - the Library: its token rows, a value's editor, the components' grid;
//   - the Site tab.
//
// Pictures `phonedesign-<width>-<n>-<what>-<scheme>.png`. WIDTH goes round at one width only. No agent's real
// program is run.
import { execFile, spawn } from 'node:child_process';
import { access, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:net';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { offScreen, tooSmall } from './touched.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'phonedesign-data');
const home = join(out, 'phonedesign-home');
const scheme = process.env.SCHEME ?? 'dark';

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo build --bin cli-standin\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const old of await readdir(out)) if (old.startsWith('phonedesign-') && old.endsWith(`-${scheme}.png`)) await rm(join(out, old));
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

// Where each turn of the stand-in waits to be let go, and what it answers.
const waiting = [];
const server = createServer((socket) => waiting.push(socket));
await new Promise((ready) => server.listen(0, '127.0.0.1', ready));
const holds = join(home, 'held.txt');
await writeFile(holds, `127.0.0.1:${server.address().port}`);
const answer = join(home, 'answer.txt');

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `drawer=${standin} read held ${holds} designer says ${answer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const WELCOME = {
  name: 'welcome', title: 'Welcome', device: 'phone',
  root: { id: 'root', kind: 'frame', style: { display: 'flex', 'flex-direction': 'column', gap: '{space.4}', padding: '{space.7} {space.5}', background: '{color.surface}', color: '{color.text}', 'min-height': '100%' }, children: [
    { id: 'hello', kind: 'text', name: 'Hello', props: { tag: 'h1', text: 'Welcome back, Ada' }, style: { typography: '{type.heading}' } },
  ] },
};

const problems = [];
let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('design', 'init', 'shop');
  await cli('agent', 'add', 'designer', '--adapter', 'drawer', '--project', 'shop', '--role', 'designer', '--template', 'helper', '--yes');
  const canvas = JSON.parse((await cli('file', 'read', 'shop', 'design/canvas.json')).stdout);
  const placed = { pages: [{ ...canvas.pages[0], frames: [...canvas.pages[0].frames, { screen: 'welcome', x: 480, y: 0 }] }] };
  await writeFile(answer, `Here is a welcome screen.\n\n${[['design/screens/welcome.json', WELCOME], ['design/canvas.json', placed]].map(([path, value]) => `\`\`\`json ${path}\n${JSON.stringify(value)}\n\`\`\``).join('\n\n')}\n`);
  const asked = cli('design', 'ask', 'shop', 'A welcome screen for whoever signs in again after a week away');
  for (let tries = 0; waiting.length === 0; tries++) {
    if (tries > 300) throw new Error('the designer was not asked');
    await new Promise((then) => setTimeout(then, 100));
  }
  waiting.shift().end('go\n');
  if (!(await asked).stdout.includes('is waiting for review')) throw new Error(`the card to wait for review, got ${(await asked).stdout}`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });

  const sizes = process.env.WIDTH ? [[Number(process.env.WIDTH), Number(process.env.HEIGHT ?? 844)]] : [[390, 844], [820, 1180]];
  for (const [width, height] of sizes) {
    const context = await browser.newContext({ viewport: { width, height }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
    const page = await context.newPage();
    shownLast = page;
    page.setDefaultTimeout(15_000);
    page.on('pageerror', (err) => problems.push(`${width}: an error in the page: ${err.message}`));
    const wrong = (what, said) => {
      for (const one of said) problems.push(`${width}, ${what}: ${one}`);
    };
    let step = 0;
    /** A picture, after holding the page apart and inside the window, and what is pressed in `pressed` large enough. */
    const seen = async (what, { within = '.design-page', pressed = null, least = 44 } = {}) => {
      await page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running' || one.effect?.getComputedTiming().iterations === Infinity));
      wrong(what, await pageCrowded(page, within));
      if (pressed) wrong(what, await tooSmall(page, pressed, least));
      step += 1;
      await page.screenshot({ path: join(out, `phonedesign-${width}-${String(step).padStart(2, '0')}-${what}-${scheme}.png`) });
      console.log(`${width}  ${step}. ${what}`);
    };
    const scroller = page.locator('.design-page .design-scroll');
    const scrollTo = (locator) => locator.evaluate((one) => one.scrollIntoView({ block: 'start' }));

    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().tap();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/shop/design`);
    await page.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
    await page.locator('iframe[title="Sign in frame"]').waitFor();

    // ── the Canvas: the bar and the board under it ──
    const bar = page.locator('.design-bar');
    await seen('canvas', { pressed: '.design-bar-tools, .design-switch' });
    wrong('canvas', await tooSmall(page, '.design-bar-acts', 34));
    const barBox = await bar.boundingBox();
    if (!barBox || barBox.y < -0.5 || barBox.y > 60) problems.push(`${width}: the bar at the top of the page, got ${JSON.stringify(barBox)}`);
    // "…" holds the tools used less where the bar has not the room for them.
    const more = bar.getByRole('button', { name: 'More of the canvas', exact: true });
    if (await more.isVisible()) {
      await more.tap();
      const menu = page.getByRole('menu').first();
      await menu.waitFor();
      wrong('the "…" menu', await offScreen(page, menu, 'the "…" menu'));
      await seen('canvas-more', { within: 'body', pressed: '[role="menu"]', least: 40 });
      await page.keyboard.press('Escape');
      await menu.waitFor({ state: 'detached' });
    }

    // ── the layers' page picker ──
    const picker = page.locator('.canvas-page-pick');
    await scrollTo(page.locator('.canvas-layers'));
    await picker.tap();
    const pages = page.getByRole('dialog', { name: 'Pages' });
    await pages.waitFor();
    wrong('the list of pages', await offScreen(page, pages, 'the list of pages'));
    await seen('canvas-pages', { within: 'body', pressed: '.canvas-layers, [role="dialog"]' });
    await page.keyboard.press('Escape');
    await pages.waitFor({ state: 'detached' });

    // ── the Insert tiles, with nothing chosen ──
    await scrollTo(page.locator('.canvas-side'));
    await seen('canvas-insert', { pressed: '.canvas-side' });

    // ── a node chosen in the layers: the inspector, its rows, the Border's sides and the corners ──
    await scrollTo(page.locator('.canvas-layers'));
    await page.locator('.canvas-layers button', { hasText: 'Form' }).first().tap();
    await page.locator('.edit-selected[data-selected-node="form"]').waitFor();
    const inspector = page.getByRole('region', { name: 'Inspector' });
    await scrollTo(inspector);
    await seen('canvas-inspector', { pressed: '.canvas-side' });
    const sides = inspector.getByRole('radiogroup', { name: 'Border sides' });
    await scrollTo(sides);
    await inspector.getByRole('button', { name: 'Independent corners', exact: true }).tap();
    await inspector.getByRole('group', { name: 'Corner radii' }).waitFor();
    await sides.getByRole('radio', { name: 'Bottom' }).tap();
    await scrollTo(sides);
    await seen('canvas-border', { pressed: '.canvas-side' });

    // ── the designer's pill, its panel, and its card in review in the drawer ──
    await scroller.evaluate((one) => one.scrollTo(0, 0));
    const pill = page.locator('.design-asks-pill', { hasText: 'to review' });
    await pill.tap();
    const asks = page.locator('.design-asks');
    await asks.waitFor();
    wrong("the designer's panel", await offScreen(page, asks, "the designer's panel"));
    await seen('designer', { within: 'body', pressed: '.design-asks' });
    await asks.getByRole('button', { name: /^Open card: A welcome screen/ }).tap();
    const review = page.locator('.drawer[data-rest] .design-review[data-status="review"]');
    await review.waitFor();
    await review.locator('[data-side="after"] iframe').first().waitFor();
    const head = page.locator('.drawer[data-rest] .drawer-head');
    wrong("the card's head", await offScreen(page, head, "the card's head in the drawer"));
    await seen('designer-card', { within: '.drawer', pressed: '.drawer[data-rest] .drawer-head, .drawer[data-rest] .design-acts', least: 34 });
    await page.locator('.drawer[data-rest]').getByRole('button', { name: 'Close', exact: true }).tap();
    await page.locator('.drawer').waitFor({ state: 'detached' });

    // ── the Library: the components, the tokens, a value's editor ──
    await page.getByRole('tab', { name: 'Library', exact: true }).tap();
    await page.locator('iframe[title="Nav bar, small"]').waitFor();
    await seen('library', { pressed: '.design-switch, .dc-grid' });
    await scrollTo(page.locator('.design-tokens'));
    await seen('library-tokens', { pressed: '.design-tokens' });
    const value = page.getByRole('button', { name: 'type.heading in light', exact: true });
    await scrollTo(value);
    await value.tap();
    const editor = page.getByRole('dialog', { name: 'type.heading in light' });
    await editor.waitFor();
    wrong("a token's editor", await offScreen(page, editor, "a token's editor"));
    await seen('library-editor', { within: 'body', pressed: '[role="dialog"]' });
    await page.keyboard.press('Escape');
    await editor.waitFor({ state: 'detached' });

    // ── the Site tab ──
    await page.getByRole('tab', { name: 'Site', exact: true }).tap();
    await page.getByRole('region', { name: 'Site' }).waitFor();
    await seen('site', { pressed: '.design-switch' });
    wrong('site', await tooSmall(page, '.design-site', 34));
    await context.close();
  }
  await browser.close();
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: join(out, `phonedesign-failed-${scheme}.png`) }).catch(() => undefined);
} finally {
  for (const socket of waiting) socket.destroy();
  server.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) console.error(failed);
if (problems.length > 0) console.error(`\n${problems.length} thing(s) wrong:\n${problems.join('\n')}`);
if (failed || problems.length > 0) process.exit(1);
console.log(`phonedesign: all good; pictures in ${out}`);
