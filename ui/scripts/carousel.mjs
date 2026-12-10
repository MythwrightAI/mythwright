// What is attached to a card looked at over the window and stepped through (card 994; `views/carousel.tsx`, over
// `ui/src/carousel.ts`).
//
//   DAEMON=../target/debug/factory node scripts/carousel.mjs [out-dir]
//
// Ada, who owns the factory, with a card that has three screenshots, a log, a log too long to read whole and a file
// nothing shows attached from a terminal. Its Attachments tab lists each as a small likeness with its name, how big,
// who and when, Save and Remove, and nothing drawn large. Pressed, a picture opens over the window, as large as it
// fits, with its name, "1 of 6" and Save; the next and the one before by the buttons at its sides, the arrow keys,
// Home and End, a trackpad scrolled sideways (not down), a swipe on a phone (not a finger moved down), and the strip
// at its foot; nothing coming in softly where less movement is asked for; the log read in place, the long one only in part, said so. Escape closes it
// with the drawer still open and the keyboard back on the likeness pressed; so does a press beside it. At a phone's
// width it has the whole screen and every button in it is at least 40px tall. A page's pictures open in the same viewer,
// among the page's: one in a reply in its Comments pressed (Escape leaving them open), and one in the page's text by Open in the bar of the one chosen in its editor. The environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { inPane, openPane } from './topicdrawer.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'carousel-data');
const home = join(out, 'carousel-home');

/** The screenshots attached, drawn in the browser: a size each, and a colour each, so that each is told apart. */
const SHOTS = [
  { name: 'shot-board.png', width: 1600, height: 1000, hue: 210 },
  { name: 'shot-phone.png', width: 780, height: 1400, hue: 140 },
  { name: 'shot-chart.png', width: 1280, height: 800, hue: 30 },
];
const NAMES = [...SHOTS.map((one) => one.name), 'till.log', 'build.log', 'till.bin'];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config') };
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 16 * 1024 * 1024 });

let failed = null;
let lastPage = null;
let browser = null;
try {
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };

  // ── What is attached, made first: screenshots drawn by the browser, logs and a file nothing shows ──
  const painter = await browser.newPage();
  for (const shot of SHOTS) {
    const b64 = await painter.evaluate(({ width, height, hue, name }) => {
      const canvas = document.createElement('canvas');
      [canvas.width, canvas.height] = [width, height];
      const draw = canvas.getContext('2d');
      const fill = draw.createLinearGradient(0, 0, width, height);
      fill.addColorStop(0, `hsl(${hue} 60% 35%)`);
      fill.addColorStop(1, `hsl(${hue + 40} 60% 18%)`);
      draw.fillStyle = fill;
      draw.fillRect(0, 0, width, height);
      draw.fillStyle = 'rgba(255,255,255,0.12)';
      for (let x = 40; x < width - 40; x += 220) draw.fillRect(x, 120, 180, height - 200);
      draw.fillStyle = '#fff';
      draw.font = `bold ${Math.round(width / 14)}px sans-serif`;
      draw.fillText(name, 48, Math.round(width / 10));
      return canvas.toDataURL('image/png').split(',')[1];
    }, shot);
    await writeFile(join(home, shot.name), Buffer.from(b64, 'base64'));
  }
  await painter.close();
  const lines = Array.from({ length: 40 }, (_, at) => `12:00:${String(at).padStart(2, '0')} the till said ${at % 7 === 3 ? 'no' : 'yes'}`);
  await writeFile(join(home, 'till.log'), `${lines.join('\n')}\nand then it said yes\n`);
  // Longer than is read of a text (`TEXT_MOST`, 256 KB): only its first part is shown, and that is said.
  await writeFile(join(home, 'build.log'), Array.from({ length: 9000 }, (_, at) => `step ${at}: compiling crate number ${at} of the workspace, all well`).join('\n'));
  await writeFile(join(home, 'till.bin'), Buffer.from([0, 1, 2, 3, 255]));

  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Fix the till');
  const ids = [];
  for (const name of NAMES) {
    const id = /ratt_\w+/.exec((await cli('record', 'attach', 'shop-1', join(home, name))).stdout)?.[0];
    expect(`${name} attached, with its id said`, !!id);
    ids.push(id);
  }

  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    lastPage = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  /** The card's drawer opened at its Attachments tab, with all six listed. */
  const attachments = async (page, tap = false) => {
    await page.evaluate(() => (location.hash = '#/board/shop'));
    const card = page.locator('.board .card', { hasText: 'Fix the till' });
    await (tap ? card.tap() : card.click());
    const drawer = drawerAtRest(page);
    const tab = drawer.locator('.card-tabs [role="tab"][data-tab="@attachments"]');
    await tab.filter({ hasText: `Attachments (${NAMES.length})` }).waitFor();
    await (tap ? tab.tap() : tab.click());
    await drawer.locator('.record-file').nth(NAMES.length - 1).waitFor();
    // Each likeness drawn, so that a picture of the page shows them.
    await page.waitForFunction((count) => [...document.querySelectorAll('.record-file-thumb img')].filter((one) => one.complete && one.naturalWidth > 0).length === count, SHOTS.length);
    return drawer;
  };
  const row = (drawer, name) => drawer.locator('.record-file', { hasText: name });
  const viewer = (page) => page.locator('.modal.carousel');
  const box = (locator) => locator.evaluate((one) => one.getBoundingClientRect().toJSON());
  /** The viewer at `place` ("2 of 6"), showing `name`, its picture drawn where it is one. */
  const showing = async (page, place, name) => {
    const shown = viewer(page);
    await shown.locator('.carousel-place', { hasText: new RegExp(`^${place}$`) }).waitFor();
    const named = (await shown.locator('.carousel-name').innerText()).trim();
    expect(`${name} shown at ${place}, got ${named}`, named === name);
    if (name.endsWith('.png')) await page.waitForFunction(() => document.querySelector('.carousel-picture')?.naturalWidth > 0);
    const current = await shown.locator('.carousel-thumb[aria-current="true"]').getAttribute('aria-label');
    expect(`the strip to mark ${name} as the one shown, got ${current}`, current === `${name}, ${place}`);
  };
  /** The picture shown as large as the room lets it be: as wide as the room or as tall, and wholly in it. */
  const fitted = async (page, what) => {
    const room = await box(viewer(page).locator('.carousel-stage'));
    const picture = await box(viewer(page).locator('.carousel-picture'));
    const inside = picture.left >= room.left - 1 && picture.right <= room.right + 1 && picture.top >= room.top - 1 && picture.bottom <= room.bottom + 1;
    const filling = picture.height >= room.height - 2 || picture.width >= room.width - 2 * 64 - 2 || (phoneWide(page) && picture.width >= room.width - 2);
    expect(`${what} as large as it fits (${JSON.stringify(picture)} in ${JSON.stringify(room)})`, inside && filling);
  };
  const phoneWide = (page) => page.viewportSize().width < 760;
  /** What is shown come in whole, for a picture of the page: what fades it in is over. */
  const settled = (page) => page.waitForFunction(() => [...document.querySelectorAll('.carousel-stage > *')].every((one) => one.getAnimations().length === 0));

  // ── The list: a likeness each, its words, Save and Remove, nothing drawn large ──────────────────────────────
  const page = await signedIn({ viewport: { width: 1280, height: 860 } });
  const drawer = await attachments(page);
  const listed = (await drawer.locator('.record-file .record-file-name').allInnerTexts()).map((one) => one.trim());
  expect(`all six listed in the order they were added, got ${JSON.stringify(listed)}`, JSON.stringify(listed) === JSON.stringify(NAMES));
  const widest = await drawer.locator('.record-files img').evaluateAll((all) => Math.max(...all.map((one) => one.getBoundingClientRect().width)));
  expect(`no picture in the list wider than a likeness, the widest ${widest}px`, widest <= 64);
  for (const name of NAMES) {
    const one = row(drawer, name);
    const said = (await one.locator('.record-file-said').innerText()).trim();
    expect(`${name} said with how big, who and when, got "${said}"`, / · Ada · /.test(said));
    expect(`${name} to be saved by its name`, (await one.locator('a.record-file-save').getAttribute('download')) === name);
    expect(`${name} to be removed`, (await one.getByRole('button', { name: 'Remove' }).count()) === 1);
  }
  const tallest = await drawer.locator('.record-file').evaluateAll((all) => Math.max(...all.map((one) => one.getBoundingClientRect().height)));
  expect(`each a line of the list, not a screen each (the tallest ${Math.round(tallest)}px)`, tallest <= 96);
  const crowded = await pageCrowded(page, '.drawer');
  expect(`nothing of the drawer over anything else at 1280, got ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/carousel-0-list-1280.png` });

  // ── A picture opened over the window, and stepped through ──────────────────────────────────────────────────
  const firstThumb = row(drawer, 'shot-board.png').locator('.record-file-thumb');
  await firstThumb.click();
  await showing(page, '1 of 6', 'shot-board.png');
  await fitted(page, 'the first picture');
  const save = viewer(page).locator('a.carousel-save');
  expect('Save in the viewer saving the one shown by its name', (await save.getAttribute('download')) === 'shot-board.png' && (await save.getAttribute('href')).includes(ids[0]));
  await settled(page);
  await page.screenshot({ path: `${out}/carousel-1-open-1280.png` });
  // The one before and the next are a chevron alone, with no box behind it (card 1125: the owner, 2026-12-07).
  const boxed = await viewer(page).locator('.carousel-step').evaluateAll((steps) =>
    steps
      .map((step) => ({ label: step.getAttribute('aria-label'), style: getComputedStyle(step) }))
      .filter(({ style }) => style.backgroundColor !== 'rgba(0, 0, 0, 0)' || parseFloat(style.borderTopWidth) > 0)
      .map(({ label, style }) => `${label}: ${style.backgroundColor}, border ${style.borderTopWidth}`),
  );
  expect(`Previous and Next with no ground and no border, got ${boxed.join('; ')}`, boxed.length === 0);
  await viewer(page).getByRole('button', { name: 'Next', exact: true }).click();
  await showing(page, '2 of 6', 'shot-phone.png');
  await fitted(page, 'a picture taller than wide');
  await page.keyboard.press('ArrowRight');
  await showing(page, '3 of 6', 'shot-chart.png');
  await page.keyboard.press('ArrowLeft');
  await showing(page, '2 of 6', 'shot-phone.png');
  await viewer(page).getByRole('button', { name: 'Previous', exact: true }).click();
  await showing(page, '1 of 6', 'shot-board.png');
  // Round from the first to the last, and back.
  await page.keyboard.press('ArrowLeft');
  await showing(page, '6 of 6', 'till.bin');
  await viewer(page).locator('p.peek-none', { hasText: 'cannot be shown here' }).waitFor();
  await page.keyboard.press('ArrowRight');
  await showing(page, '1 of 6', 'shot-board.png');
  await page.keyboard.press('End');
  await showing(page, '6 of 6', 'till.bin');
  await page.keyboard.press('Home');
  await showing(page, '1 of 6', 'shot-board.png');
  expect('the drawer to have heard none of the keys', (await drawerAtRest(page).count()) === 1);
  // A trackpad scrolled down steps nothing (the key after it goes one on, not two), and scrolled sideways steps.
  const stage = await box(viewer(page).locator('.carousel-stage'));
  await page.mouse.move(stage.left + stage.width / 2, stage.top + stage.height / 2);
  await page.mouse.wheel(0, 400);
  await page.keyboard.press('ArrowRight');
  await showing(page, '2 of 6', 'shot-phone.png');
  await page.mouse.wheel(240, 0);
  await showing(page, '3 of 6', 'shot-chart.png');
  await page.keyboard.press('Home');
  await showing(page, '1 of 6', 'shot-board.png');
  const motion = await viewer(page).locator('.carousel-picture').evaluate((one) => getComputedStyle(one).animationName);
  expect(`what is shown to come in softly where movement is not asked to be less, got ${motion}`, motion === 'carousel-in');

  // ── A log read in place from the strip, and one too long read in part ──────────────────────────────────────
  await viewer(page).getByRole('button', { name: 'till.log, 4 of 6', exact: true }).click();
  await showing(page, '4 of 6', 'till.log');
  await viewer(page).locator('.peek-lines li', { hasText: 'and then it said yes' }).waitFor();
  await settled(page);
  await page.screenshot({ path: `${out}/carousel-2-log-1280.png` });
  await page.keyboard.press('ArrowRight');
  await showing(page, '5 of 6', 'build.log');
  // Waited for by name: where it does not come, what the viewer holds instead is said (card 1249).
  await viewer(page)
    .locator('.peek-more', { hasText: /^The first [\d.]+ kB of [\d.]+ kB is shown\.$/ })
    .waitFor()
    .catch(async (error) => {
      const holds = await viewer(page)
        .evaluate((one) => ({
          shown: one.querySelector('.carousel-name')?.textContent,
          lines: one.querySelectorAll('.peek-lines li').length,
          notes: [...one.querySelectorAll('.peek-note, .peek-none')].map((note) => note.textContent),
        }))
        .catch((why) => `nothing read: ${why}`);
      throw new Error(`no line saying the long log was read in part; the viewer holds ${JSON.stringify(holds)}\n${error.message}`);
    });
  expect('the long log read only in part', (await viewer(page).locator('.peek-lines li').count()) < 9000);

  // ── Closed by Escape, the drawer still open and the keyboard back where it was ─────────────────────────────
  await page.keyboard.press('Escape');
  await viewer(page).waitFor({ state: 'detached' });
  await drawer.locator('.card-tabs [role="tab"][data-tab="@attachments"][aria-selected="true"]').waitFor();
  await page.waitForFunction(() => document.activeElement?.matches('.record-file-thumb') && document.activeElement.closest('.record-file')?.textContent.includes('shot-board.png'));
  // Opened by its name from the keyboard, and closed by a press beside it.
  await row(drawer, 'shot-chart.png').locator('.record-file-name').focus();
  await page.keyboard.press('Enter');
  await showing(page, '3 of 6', 'shot-chart.png');
  await page.mouse.click(4, 430);
  await viewer(page).waitFor({ state: 'detached' });
  await drawer.locator('.record-file').first().waitFor();
  await page.waitForFunction(() => document.activeElement?.matches('.record-file-name') && document.activeElement.textContent.includes('shot-chart.png'));

  // ── A page's pictures, written in its editor, opened by Open in the bar of the one chosen ───────────────────────
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'Till notes', '--body', 'Before.\n', '--json')).stdout).id;
  const onPage = [];
  for (const name of ['shot-chart.png', 'shot-phone.png']) onPage.push(/ratt_\w+/.exec((await cli('record', 'attach', topic, join(home, name))).stdout)?.[0]);
  await cli('record', 'set', topic, `body=The till before:\n\n![Before](attachment:${onPage[0]})\n\nand after:\n\n![After](attachment:${onPage[1]})\n`);
  await cli('page', 'reply', topic, `Fixed, as it was after: ![the after](attachment:${onPage[1]})`);
  await page.goto(`${url}/topic/${encodeURIComponent('Till notes')}`);
  // A reply's picture, in the page's Comments, pressed, opens among the page's pictures; Escape leaves the Comments open.
  const comments = await openPane(page, 'comments', "the page's Comments");
  const inReply = comments.locator('.topic-reply-words a.picture-open');
  await inReply.waitFor();
  await inReply.click();
  await showing(page, '2 of 2', 'shot-phone.png');
  await page.keyboard.press('ArrowRight');
  await showing(page, '1 of 2', 'shot-chart.png');
  await page.keyboard.press('Escape');
  await viewer(page).waitFor({ state: 'detached' });
  await inPane(page, 'comments', "the page's Comments still open");
  await page.waitForFunction(() => document.activeElement?.matches('.topic-reply-words a.picture-open'));
  const written = page.locator('.topic-post .writer-picture');
  await written.nth(1).locator('img.picture-drawn').waitFor();
  await page.waitForFunction(() => [...document.querySelectorAll('.topic-post .writer-picture img')].filter((one) => one.naturalWidth > 0).length === 2);
  await written.nth(1).locator('img').click();
  const open = written.nth(1).locator('.writer-picture-bar').getByRole('button', { name: 'Open', exact: true });
  await open.click();
  await showing(page, '2 of 2', 'shot-phone.png');
  await page.keyboard.press('ArrowLeft');
  await showing(page, '1 of 2', 'shot-chart.png');
  await page.keyboard.press('Escape');
  await viewer(page).waitFor({ state: 'detached' });
  // The keyboard back in the editor it was in, the picture still the one chosen.
  await page.waitForFunction(() => document.activeElement?.matches('.topic-post .ProseMirror') && document.querySelectorAll('.topic-post .writer-picture.chosen').length === 1);
  expect('the page left as it was written', (await written.count()) === 2);

  // ── At a phone's width: the list, and the viewer over the whole screen ─────────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  const small = await attachments(phone, true);
  const narrow = await pageCrowded(phone, '.drawer');
  expect(`nothing of the drawer over anything else on a phone, got ${narrow.join('; ')}`, narrow.length === 0);
  await phone.screenshot({ path: `${out}/carousel-3-list-390.png` });
  await row(small, 'shot-board.png').locator('.record-file-thumb').tap();
  await showing(phone, '1 of 6', 'shot-board.png');
  const whole = await box(viewer(phone));
  expect(`the viewer over the whole screen, got ${JSON.stringify(whole)}`, Math.abs(whole.left) <= 1 && Math.abs(whole.top) <= 1 && whole.width >= 389 && whole.height >= 843);
  await fitted(phone, 'a picture on a phone');
  const short = await viewer(phone)
    .locator('button:visible, a:visible')
    .evaluateAll((all) => all.map((one) => [one.getAttribute('aria-label') ?? one.textContent.trim(), Math.round(one.getBoundingClientRect().height)]).filter(([, height]) => height < 40));
  expect(`every button in the viewer at least 40px tall on a phone, got ${JSON.stringify(short)}`, short.length === 0);
  await settled(phone);
  await phone.screenshot({ path: `${out}/carousel-4-open-390.png` });
  await viewer(phone).getByRole('button', { name: 'Next', exact: true }).tap();
  await showing(phone, '2 of 6', 'shot-phone.png');
  await fitted(phone, 'a tall picture on a phone');
  // Swiped left the next, right the one before; a finger moved down steps nothing (the swipe after it goes one on).
  const touch = await phone.context().newCDPSession(phone);
  // Each touch given its time, a few hundredths of a second apart, and held still at its end for a moment before it is
  // lifted: lifted while moving, it flings, and the browser takes the next tap as what stops the fling and presses
  // nothing with it.
  const swipe = async (from, to) => {
    let at = Date.now() / 1000;
    const send = (type, points, after = 0.03) => touch.send('Input.dispatchTouchEvent', { type, touchPoints: points, timestamp: (at += after) });
    await send('touchStart', [from]);
    for (const part of [0.25, 0.5, 0.75, 1]) await send('touchMove', [{ x: from.x + (to.x - from.x) * part, y: from.y + (to.y - from.y) * part }]);
    for (const still of [0.15, 0.15]) await send('touchMove', [to], still);
    await send('touchEnd', []);
  };
  await swipe({ x: 320, y: 400 }, { x: 80, y: 410 });
  await showing(phone, '3 of 6', 'shot-chart.png');
  await swipe({ x: 80, y: 400 }, { x: 320, y: 395 });
  await showing(phone, '2 of 6', 'shot-phone.png');
  await swipe({ x: 200, y: 300 }, { x: 210, y: 600 });
  await swipe({ x: 320, y: 400 }, { x: 80, y: 400 });
  await showing(phone, '3 of 6', 'shot-chart.png');
  await viewer(phone).getByRole('button', { name: 'Close', exact: true }).tap();
  await viewer(phone).waitFor({ state: 'detached' });
  await small.locator('.record-file').first().waitFor();

  // ── Less movement asked for: what is shown comes in at once ────────────────────────────────────────────────
  const still = await signedIn({ viewport: { width: 1280, height: 860 }, reducedMotion: 'reduce' });
  const quiet = await attachments(still);
  await row(quiet, 'shot-board.png').locator('.record-file-thumb').click();
  await showing(still, '1 of 6', 'shot-board.png');
  const none = await viewer(still).locator('.carousel-picture').evaluate((one) => getComputedStyle(one).animationName);
  expect(`nothing moving where less movement is asked for, got ${none}`, none === 'none');

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await lastPage?.screenshot({ path: `${out}/carousel-failed.png` }).catch(() => {});
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
