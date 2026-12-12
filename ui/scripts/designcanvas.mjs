// A project's design canvas on its Design page, by the boxes: zooming
// with Ctrl and the wheel keeps the point under the pointer where it is;
// a drag with the middle button, and one with Space held, moves the board
// by as much; the minimap's frame and what it says is seen stand to each
// other as the board's do; a frame dragged moves by as much and is saved
// where it was left, and an arrow with Shift moves it ten more; a node
// chosen in the layers is the one outlined in its frame; Alt+1 adds a
// phone screen and Shift+1 fits every frame in sight; with twenty frames
// on the board, a drag keeps to the screen's pace; and at a phone's width
// nothing is over anything else. Pictures in the scheme it runs in.
//
//   DAEMON=../target/debug/factory node scripts/designcanvas.mjs [out-dir]
//
// Shop is given the design library that ships (`design init`), whose
// canvas has the sign-in screen on it. The environment variables are
// those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a project's design canvas (`docs/working/design.md`, *The canvas*), by the
// boxes: Ctrl and the wheel zoom about the point under the pointer, the middle
// button and Space with a drag pan by as much, the minimap's frame and seen
// rectangle stand as the board's do, a frame dragged moves by as much and is
// saved where left (and Shift with an arrow ten more), a node chosen in the
// layers is the one outlined in its frame, Alt+1 adds a phone screen and
// Shift+1 fits all in sight, twenty frames dragged and wheeled across keep to
// the screen's pace (the middle frame at most 25 ms, the slowest 150), and
// nothing crowded at 390 wide; pictures in the scheme it runs in. The pages
// chosen at the top of the layers (card 811): the page shown marked in the
// list, another chosen and the keyboard back on the picker, a new page from the
// list's end, renamed in place (Escape keeping the name), removed and put back
// by Undo, each saved; by the keys, the arrows down the list and Enter
// choosing.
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
const data = join(out, 'designcanvas-data');
const home = join(out, 'designcanvas-home');
const scheme = process.env.SCHEME ?? 'dark';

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
const canvasNow = async () => JSON.parse((await cli('file', 'read', 'shop', 'design/canvas.json')).stdout);

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('design', 'init', 'shop');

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
  const near = (a, b, by = 1.5) => Math.abs(a - b) <= by;
  async function signedIn(options) {
    const context = await browser.newContext({ viewport: { width: 1400, height: 900 }, colorScheme: scheme, ...options });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/shop/design`);
    await page.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
    return page;
  }
  const page = await signedIn({});
  const board = page.getByRole('application', { name: 'Canvas' });
  await board.waitFor();
  const frameOf = (screen) => page.locator(`[data-frame="${screen}"]`);
  await page.locator('iframe[title="Sign in frame"]').waitFor();
  const box = async (locator) => locator.boundingBox();
  const boardBox = await box(board);

  // Zooming in about a point keeps the point where it is.
  const before = await box(frameOf('sign-in'));
  const at = { x: before.x + before.width * 0.3, y: before.y + before.height * 0.4 };
  await page.mouse.move(at.x, at.y);
  await page.keyboard.down('Control');
  await page.mouse.wheel(0, -120);
  await page.keyboard.up('Control');
  const zoomed = await box(frameOf('sign-in'));
  expect(`the frame drawn larger (${before.width} then ${zoomed.width})`, zoomed.width > before.width * 1.5);
  expect(
    `the point under the pointer where it was (${JSON.stringify(at)}, then ${zoomed.x + zoomed.width * 0.3}, ${zoomed.y + zoomed.height * 0.4})`,
    near(zoomed.x + zoomed.width * 0.3, at.x) && near(zoomed.y + zoomed.height * 0.4, at.y),
  );

  // A drag with the middle button moves the board by as much, and so does one with Space held.
  const middle = { x: boardBox.x + boardBox.width * 0.6, y: boardBox.y + boardBox.height * 0.5 };
  await page.mouse.move(middle.x, middle.y);
  await page.mouse.down({ button: 'middle' });
  await page.mouse.move(middle.x + 150, middle.y + 80, { steps: 8 });
  await page.mouse.up({ button: 'middle' });
  const panned = await box(frameOf('sign-in'));
  expect(`the middle button to move the board by 150, 80 (${panned.x - zoomed.x}, ${panned.y - zoomed.y})`, near(panned.x - zoomed.x, 150) && near(panned.y - zoomed.y, 80));
  await board.focus();
  await page.keyboard.down('Space');
  await page.mouse.move(middle.x, middle.y);
  await page.mouse.down();
  await page.mouse.move(middle.x - 100, middle.y, { steps: 6 });
  await page.mouse.up();
  await page.keyboard.up('Space');
  const spaced = await box(frameOf('sign-in'));
  expect(`a drag with Space held to move the board by -100 (${spaced.x - panned.x})`, near(spaced.x - panned.x, -100) && near(spaced.y, panned.y));

  // The minimap: its frame and what it says is seen stand as the board's frame and the board do.
  const mapped = async () => {
    const zoom = Number((await page.locator('.canvas-zoom').textContent()).replace('%', '')) / 100;
    const scale = Number(await page.locator('.canvas-map').getAttribute('data-scale'));
    const frame = await box(page.locator('[data-map-frame]').first());
    const shown = await box(page.locator('[data-map-seen]'));
    const drawn = await box(frameOf('sign-in'));
    const whole = await box(board);
    return { zoom, scale, frame, shown, drawn, whole };
  };
  const held = (seen, said) => {
    // Where the frame is in what is seen, on the map, comes to where it is on the board, at the board's zoom.
    const across = ((seen.frame.x - seen.shown.x) / seen.scale) * seen.zoom;
    const down = ((seen.frame.y - seen.shown.y) / seen.scale) * seen.zoom;
    const wide = (seen.shown.width / seen.scale) * seen.zoom;
    expect(
      `the minimap to say what is seen ${said} (${Math.round(across)}, ${Math.round(down)}, ${Math.round(wide)} against ${Math.round(seen.drawn.x - seen.whole.x)}, ${Math.round(seen.drawn.y - seen.whole.y)}, ${Math.round(seen.whole.width)})`,
      near(across, seen.drawn.x - seen.whole.x, 6) && near(down, seen.drawn.y - seen.whole.y, 6) && near(wide, seen.whole.width, 6),
    );
  };
  held(await mapped(), 'after the drags');
  await page.keyboard.press('Minus');
  held(await mapped(), 'zoomed out by a key');

  // A frame dragged moves by as much and is kept where it was left; an arrow with Shift moves it ten more.
  await page.keyboard.press('Shift+Digit1');
  const canvasBefore = (await canvasNow()).pages[0].frames[0];
  // By its name: a press on what it shows is the editor's.
  const grip = await box(frameOf('sign-in'));
  const label = await box(frameOf('sign-in').locator('[data-frame-label]'));
  const zoom = Number((await page.locator('.canvas-zoom').textContent()).replace('%', '')) / 100;
  await page.mouse.move(label.x + 10, label.y + label.height / 2);
  await page.mouse.down();
  await page.mouse.move(label.x + 10 + 120, label.y + label.height / 2 + 60, { steps: 8 });
  await page.mouse.up();
  const dropped = await box(frameOf('sign-in'));
  expect(`the frame moved by 120, 60 (${dropped.x - grip.x}, ${dropped.y - grip.y})`, near(dropped.x - grip.x, 120, 2) && near(dropped.y - grip.y, 60, 2));
  expect('the frame dragged to be selected', (await frameOf('sign-in').getAttribute('aria-selected')) === 'true');
  const kept = async (want) => {
    for (let tries = 0; tries < 200; tries += 1) {
      const frame = (await canvasNow()).pages[0].frames.find((one) => one.screen === 'sign-in');
      if (want(frame)) return frame;
    }
    throw new Error('expected the canvas to be saved as it was left');
  };
  const movedTo = await kept((frame) => frame.x !== canvasBefore.x);
  expect(`the frame saved where it was left (${movedTo.x - canvasBefore.x}, ${movedTo.y - canvasBefore.y} for ${Math.round(120 / zoom)}, ${Math.round(60 / zoom)})`, near(movedTo.x - canvasBefore.x, 120 / zoom, 2 / zoom) && near(movedTo.y - canvasBefore.y, 60 / zoom, 2 / zoom));
  await board.focus();
  await page.keyboard.press('Shift+ArrowRight');
  await kept((frame) => frame.x === movedTo.x + 10);

  // A node chosen in the layers is the one selected, its outline over where its frame draws it.
  const layers = page.getByRole('navigation', { name: 'Layers' });
  /** Where a node of the sign-in screen is drawn on the page: its element in the frame, as the frame is scaled. */
  const drawnAt = (node) =>
    page.evaluate((node) => {
      const frame = document.querySelector('iframe[title="Sign in frame"]');
      const doc = frame.contentDocument;
      const element = doc.querySelector(`[data-instance="${node}"]`) ?? [...doc.querySelectorAll(`[data-node="${node}"]`)].find((one) => !one.closest('[data-instance]'));
      const outer = frame.getBoundingClientRect();
      const scale = outer.width / frame.offsetWidth;
      const inner = element.getBoundingClientRect();
      return { x: outer.x + inner.x * scale, y: outer.y + inner.y * scale, width: inner.width * scale, height: inner.height * scale };
    }, node);
  const marked = () => page.evaluate(() => [...document.querySelectorAll('iframe.canvas-drawn')].map((one) => one.contentDocument?.documentElement?.dataset.mark ?? 'none'));
  await page.evaluate(() => document.querySelectorAll('iframe.canvas-drawn').forEach((one) => one.contentDocument?.documentElement?.setAttribute('data-mark', 'kept')));
  for (const node of ['submit', 'heading']) {
    await layers.locator(`[data-node-layer="${node}"]`).click();
    const outline = page.locator(`.edit-selected[data-selected-node="${node}"]`);
    await outline.waitFor();
    expect(`${node} alone selected`, (await page.locator('.edit-selected').count()) === 1);
    const [drawn, marked_] = [await drawnAt(node), await box(outline)];
    expect(`${node}'s outline over it (${JSON.stringify(drawn)} / ${JSON.stringify(marked_)})`, ['x', 'y', 'width', 'height'].every((side) => near(drawn[side], marked_[side])));
  }
  expect(`no frame drawn again by what is chosen in the layers (${await marked()})`, (await marked()).every((one) => one === 'kept'));
  await page.screenshot({ path: join(out, `designcanvas-${scheme}.png`) });

  // Keys: a phone screen added, and everything fitted in sight.
  await board.focus();
  await page.keyboard.press('Escape');
  await page.keyboard.press('Alt+Digit1');
  await frameOf('phone-1').waitFor();
  await page.locator('iframe[title="Phone 1 frame"]').waitFor();
  await page.keyboard.press('Shift+Digit1');
  const whole = await box(board);
  for (const screen of ['sign-in', 'phone-1']) {
    const frame = await box(frameOf(screen));
    expect(`${screen} in sight once fitted`, frame.x >= whole.x && frame.y >= whole.y && frame.x + frame.width <= whole.x + whole.width && frame.y + frame.height <= whole.y + whole.height);
  }
  expect('the screen added to be a file of the project', (await cli('file', 'read', 'shop', 'design/screens/phone-1.json')).stdout.includes('"device": "phone"'));

  // Twenty frames, and a drag across them keeps to the screen's pace.
  const signIn = JSON.parse((await cli('file', 'read', 'shop', 'design/screens/sign-in.json')).stdout);
  const frames = [{ screen: 'sign-in', x: 0, y: 0 }, { screen: 'phone-1', x: 470, y: 0 }];
  for (let n = 1; n <= 18; n += 1) {
    const name = `screen-${String(n).padStart(2, '0')}`;
    const file = join(out, `designcanvas-${name}.json`);
    await writeFile(file, JSON.stringify({ ...signIn, name, title: `Screen ${n}` }));
    await cli('file', 'write', 'shop', `design/screens/${name}.json`, '--from', file);
    const at = n + 1;
    frames.push({ screen: name, x: (at % 5) * 470, y: Math.floor(at / 5) * 964 });
  }
  const file = join(out, 'designcanvas-canvas.json');
  await writeFile(file, JSON.stringify({ pages: [{ id: 'screens', name: 'Screens', frames }, { id: 'flows', name: 'Flows', frames: [] }] }));
  await cli('file', 'write', 'shop', 'design/canvas.json', '--from', file);
  await page.waitForFunction(() => document.querySelectorAll('iframe.canvas-drawn').length === 20);
  await page.waitForFunction(() => [...document.querySelectorAll('iframe.canvas-drawn')].every((one) => one.contentDocument?.querySelector('[data-node="heading"]')));
  await board.focus();
  await page.keyboard.press('Shift+Digit1');
  await page.locator('.canvas-page-pick', { hasText: 'Screens' }).waitFor();
  const watch = () =>
    page.evaluate(() => {
      const seen = { gaps: [], last: performance.now(), going: true, longest: 0 };
      window.__seen = seen;
      const tick = (now) => {
        seen.gaps.push(now - seen.last);
        seen.last = now;
        if (seen.going) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
      seen.tasks = new PerformanceObserver((list) => {
        for (const entry of list.getEntries()) seen.longest = Math.max(seen.longest, entry.duration);
      });
      seen.tasks.observe({ type: 'longtask', buffered: false });
    });
  const watched = () =>
    page.evaluate(() => {
      const seen = window.__seen;
      seen.going = false;
      seen.tasks.disconnect();
      const gaps = seen.gaps.slice(1).sort((a, b) => a - b);
      return { frames: gaps.length, middle: Math.round(gaps[Math.floor(gaps.length / 2)] ?? 0), slowest: Math.round(gaps.at(-1) ?? 0), slow: gaps.filter((gap) => gap > 34).length, longest: Math.round(seen.longest) };
    });
  const start = await box(board);
  const from = { x: start.x + start.width * 0.5, y: start.y + start.height * 0.5 };
  await page.mouse.move(from.x, from.y);
  await watch();
  await page.mouse.down({ button: 'middle' });
  await page.mouse.move(from.x + 400, from.y + 120, { steps: 60 });
  await page.mouse.up({ button: 'middle' });
  const cost = await watched();
  console.log(`twenty frames dragged 400 across in 60 steps: ${cost.frames} frames, the middle one ${cost.middle} ms, the slowest ${cost.slowest} ms, ${cost.slow} over 34 ms, the longest task ${cost.longest} ms`);
  expect(`the drag to keep to the screen's pace, its middle frame ${cost.middle} ms (at most 25) and its slowest ${cost.slowest} ms (at most 150)`, cost.middle <= 25 && cost.slowest <= 150);
  await watch();
  for (let step = 0; step < 30; step += 1) await page.mouse.wheel(12, 8);
  const wheeled = await watched();
  console.log(`twenty frames panned by the wheel 30 times: ${wheeled.frames} frames, the middle one ${wheeled.middle} ms, the slowest ${wheeled.slowest} ms`);
  expect(`the wheel to keep to the screen's pace, its middle frame ${wheeled.middle} ms and its slowest ${wheeled.slowest} ms`, wheeled.middle <= 25 && wheeled.slowest <= 150);
  await page.keyboard.press('Shift+Digit1');
  await page.screenshot({ path: join(out, `designcanvas-many-${scheme}.png`) });
  // The pages are chosen at the top of the layers (card 811): the other one is empty, and says how to add a screen.
  const picker = page.locator('.canvas-page-pick');
  const pages = page.getByRole('dialog', { name: 'Pages' });
  /** Waits, by asking again as the page hears it changed, until `ok` says yes. */
  const until = async (ok, what) => {
    for (let tries = 0; tries < 100; tries += 1) {
      if (await ok()) return;
      await page.waitForTimeout(100);
    }
    throw new Error(`expected ${what}`);
  };
  const canvasPages = async () => JSON.parse((await cli('file', 'read', 'shop', 'design/canvas.json')).stdout).pages.map((one) => one.name);
  await picker.click();
  expect('the page shown marked in the list', (await pages.locator('[aria-current="page"]').innerText()).trim() === 'Screens');
  await page.screenshot({ path: join(out, `designcanvas-pages-${scheme}.png`) });
  await pages.getByRole('button', { name: 'Flows', exact: true }).click();
  await page.getByText('No frames on this page.').waitFor();
  await page.locator('.canvas-page-pick', { hasText: 'Flows' }).waitFor();
  expect('the keyboard back on the picker', await picker.evaluate((one) => document.activeElement === one));
  // A new page from the list's end, renamed in place, removed and put back.
  await picker.click();
  await pages.getByRole('button', { name: 'New page', exact: true }).click();
  await page.locator('.canvas-page-pick', { hasText: 'Page 1' }).waitFor();
  await until(async () => (await canvasPages()).join() === 'Screens,Flows,Page 1', 'the new page saved');
  await picker.click();
  await pages.getByRole('button', { name: 'Rename Page 1', exact: true }).click();
  await pages.getByLabel("The page's name", { exact: true }).fill('Onboarding');
  await page.keyboard.press('Enter');
  await pages.getByRole('button', { name: 'Onboarding', exact: true }).waitFor();
  await until(async () => (await canvasPages()).join() === 'Screens,Flows,Onboarding', 'the page renamed');
  await pages.getByRole('button', { name: 'Rename Onboarding', exact: true }).click();
  await pages.getByLabel("The page's name", { exact: true }).fill('Thrown away');
  await page.keyboard.press('Escape');
  await pages.getByRole('button', { name: 'Onboarding', exact: true }).waitFor();
  expect('Escape to keep the name and the list', (await canvasPages()).join() === 'Screens,Flows,Onboarding');
  await pages.getByRole('button', { name: 'Remove Onboarding', exact: true }).click();
  await until(async () => (await canvasPages()).join() === 'Screens,Flows', 'the page removed');
  await page.keyboard.press('Escape');
  await page.locator('.toast', { hasText: 'Removed the page Onboarding' }).getByRole('button', { name: 'Undo', exact: true }).click();
  await until(async () => (await canvasPages()).join() === 'Screens,Flows,Onboarding', 'the page put back');
  // By the keys: the arrows go along the list, Enter chooses.
  await picker.focus();
  await page.keyboard.press('Enter');
  await pages.waitFor();
  expect('the keyboard on the page shown, Screens', (await page.evaluate(() => document.activeElement?.textContent)) === 'Screens');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await page.locator('.canvas-page-pick', { hasText: 'Flows' }).waitFor();

  // At a phone's width, nothing is over anything else or past the window.
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  await phone.getByRole('application', { name: 'Canvas' }).waitFor();
  await phone.locator('iframe.canvas-drawn').first().waitFor();
  for (const at of [0, 400]) {
    await phone.locator('.design-page .design-scroll').evaluate((body, at) => body.scrollTo(0, at), at);
    const wrong = await pageCrowded(phone, '.design-page');
    expect(`nothing crowded at 390 wide, scrolled ${at} (${wrong.join('; ')})`, wrong.length === 0);
  }
  await phone.locator('.design-page .design-scroll').evaluate((body) => body.scrollTo(0, 0));
  await phone.screenshot({ path: join(out, `designcanvas-phone-${scheme}.png`) });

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
console.log(`designcanvas: all good; pictures in ${out}`);
