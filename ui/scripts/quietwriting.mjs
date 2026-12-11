// Writing quiets the frame (`quietwriting.ts`, card 925), and a key shows and hides the rail (`railshown.ts`).
//
//   DAEMON=../target/debug/factory node scripts/quietwriting.mjs [out-dir]
//
// Ada owns the factory and makes from a terminal an article (Palette). Read and scrolled, the row of tabs and the rail
// stay. Typed in with the side panel open, the tabs fade and the rail and the side panel stay whole (card 1115; the
// owner: "make sure the left rail displays as well as the left sidenav, but if the sidenav is collapsed then make the
// left rail disappear"); with the side panel put away, the rail fades too. Each judged by its computed opacity (at the
// least 0.02 left), the page's root marked `data-quiet`, and nothing under them moved by its box (the rail's, the
// tabs', a paragraph's). The same at a phone's 390, where the rail goes with the side panel: put away, the tabs fade. The pointer moved brings
// them back at once (the mark gone as it moves, the opacity whole again); so do Escape, and a press away from the
// writer. With the page's drawer open, typing fades the frame and never the drawer (its opacity whole, with each of its
// ancestors'). Typed in a box that is no long-form writer (the palette's), nothing fades. With the system asking for
// less motion, one letter typed has them gone in the next frame, with nothing between. With While writing kept as Keep
// them (Settings › Appearance), typing fades nothing. Then the rail: Ctrl, Alt and \ hides it, the side panel and the
// page taking its room, Alt and 2 still showing the side panel's Pages; kept so across a reload; the palette's
// Show or hide the rail brings it back, kept so across a reload too (`quietwriting-*-<scheme>.png`). The environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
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
const own = `quietwriting-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const LINES = Array.from({ length: 40 }, (_, nth) => `Line ${nth + 1} of the palette, long enough to be read as a line of its own and scrolled past.`);
const PALETTE = ['The first paragraph is written in place.', '', ...LINES.flatMap((one) => [one, '']), 'The last paragraph.', ''].join('\n');

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', '--discussion', 'Palette', '--body', PALETTE, '--json');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const signedIn = async (how) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme, ...how });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/topic/Palette`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.topic-post .ProseMirror p', { hasText: 'first paragraph' }).waitFor();
    return page;
  };
  /**
   * The frame as it stands: the opacity each of the rail and the row of tabs is drawn at (its own and its ancestors'
   * together, as computed), their boxes, a paragraph's box, and whether the page is marked quiet.
   */
  const frameOf = (page) =>
    page.evaluate(() => {
      const drawn = (one) => {
        let opacity = 1;
        for (let at = one; at instanceof Element; at = at.parentElement) opacity *= Number(getComputedStyle(at).opacity);
        return opacity;
      };
      const boxOf = (one) => {
        const box = one?.getBoundingClientRect();
        return box && { left: Math.round(box.left), top: Math.round(box.top), width: Math.round(box.width), height: Math.round(box.height) };
      };
      const rail = document.querySelector('.shell > .rail');
      const tabs = document.querySelector('.panes > .tabs, .placebar');
      const line = [...document.querySelectorAll('.topic-post .ProseMirror p')].find((one) => one.textContent.includes('first paragraph'));
      const drawer = document.querySelector('.main > .drawer');
      const side = document.querySelector('.shell > .sidebar');
      return {
        quiet: 'quiet' in document.documentElement.dataset,
        folded: document.querySelector('.shell')?.classList.contains('side-closed') ?? false,
        // What keeps the frame awake while it is open (`OVER` of `quietwriting.ts`), and where the keyboard is.
        over: [...document.querySelectorAll('.scrim, [role="menu"], [role="dialog"], [role="alertdialog"]')].map((one) => one.className || one.getAttribute('role')),
        typing: document.activeElement?.closest('[contenteditable="true"]') ? 'writer' : document.activeElement?.className ?? null,
        side: side && drawn(side),
        rail: rail && drawn(rail),
        tabs: tabs && drawn(tabs),
        drawer: drawer && drawn(drawer),
        boxes: { rail: boxOf(rail), tabs: boxOf(tabs), line: boxOf(line) },
      };
    });
  /**
   * Waits for the tabs, and the rail, to be drawn between `least` and `most` opaque, by their computed opacity. With the
   * side panel open the rail never fades (card 1115): `rail` says whether it is held to the same as the tabs or whole.
   */
  const drawnAt = (page, what, least, most) =>
    page
      .waitForFunction(
        ([least, most]) => {
          const drawn = (one) => {
            let opacity = 1;
            for (let at = one; at instanceof Element; at = at.parentElement) opacity *= Number(getComputedStyle(at).opacity);
            return opacity;
          };
          const folded = document.querySelector('.shell')?.classList.contains('side-closed') ?? false;
          const within = (one, low, high) => {
            const at = document.querySelector(one);
            return at && drawn(at) >= low && drawn(at) <= high;
          };
          const side = document.querySelector('.shell > .sidebar');
          // The rail where it is drawn (on a phone it goes with the side panel): faded with the tabs only where the side panel is put away.
          const rail = !document.querySelector('.shell > .rail') || (folded ? within('.shell > .rail', least, most) : within('.shell > .rail', 0.99, 1));
          return within('.panes > .tabs, .placebar', least, most) && rail && (!side || folded || drawn(side) >= 0.99);
        },
        [least, most],
        { timeout: 10000, polling: 'raf' },
      )
      .catch(async () => {
        throw new Error(`expected ${what}, got ${JSON.stringify(await frameOf(page))}`);
      });
  const gone = (page, what) => drawnAt(page, `the tabs faded ${what}, the rail with them only where the side panel is put away`, 0, 0.02);
  const back = (page, what) => drawnAt(page, `the rail and the tabs whole ${what}`, 0.99, 1);
  const writeIn = async (page, words) => {
    await page.locator('.topic-post .ProseMirror p', { hasText: 'first paragraph' }).click();
    await page.keyboard.press('End');
    await page.keyboard.type(words);
  };
  /** Nothing moved: the boxes of the rail, the tabs and a paragraph as they were. */
  const unmoved = (was, now, what) => expect(`nothing under the frame moved ${what}, got ${JSON.stringify({ was, now })}`, JSON.stringify(was) === JSON.stringify(now));

  // ── Read and scrolled: nothing fades ───────────────────────────────────
  const desk = await signedIn({});
  const resting = await frameOf(desk);
  expect(`the rail and the tabs whole at first, got ${JSON.stringify(resting)}`, resting.rail === 1 && resting.tabs === 1 && !resting.quiet);
  await desk.mouse.move(700, 500);
  await desk.mouse.wheel(0, 600);
  await desk.mouse.wheel(0, -600);
  const scrolled = await frameOf(desk);
  expect(`nothing faded as the page is scrolled, got ${JSON.stringify(scrolled)}`, scrolled.rail === 1 && scrolled.tabs === 1 && !scrolled.quiet);
  await desk.screenshot({ path: `${out}/quietwriting-1-reading-${scheme}.png` });

  // ── Typed in with the side panel open: the tabs fade, the rail and the side panel stay, nothing moves; the pointer
  //    brings them back ──
  expect(`the side panel open at first, got ${JSON.stringify(resting)}`, !resting.folded && resting.side === 1);
  await writeIn(desk, ' And more');
  await gone(desk, 'as she types');
  const quiet = await frameOf(desk);
  expect(`the page marked quiet, the tabs gone and the rail and the side panel whole, got ${JSON.stringify(quiet)}`, quiet.quiet && quiet.tabs <= 0.02 && quiet.rail === 1 && quiet.side === 1);
  unmoved(resting.boxes, quiet.boxes, 'as she types');
  await desk.screenshot({ path: `${out}/quietwriting-2-writing-${scheme}.png` });
  await desk.mouse.move(720, 540);
  expect('the mark gone as the pointer moves', !(await frameOf(desk)).quiet);
  await back(desk, 'as the pointer moves');
  unmoved(resting.boxes, (await frameOf(desk)).boxes, 'as they come back');

  // ── The side panel put away: typing fades the rail with the tabs, nothing moves, and the pointer brings both back ──
  await desk.keyboard.press('Escape');
  await desk.keyboard.press('Control+Backslash');
  await desk.waitForFunction(() => document.querySelector('.shell')?.classList.contains('side-closed'));
  await desk.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  const folded = await frameOf(desk);
  await writeIn(desk, ' folded');
  await gone(desk, 'with the side panel put away');
  const foldedQuiet = await frameOf(desk);
  expect(`the rail gone with the tabs where the side panel is put away, got ${JSON.stringify(foldedQuiet)}`, foldedQuiet.quiet && foldedQuiet.folded && foldedQuiet.rail <= 0.02 && foldedQuiet.tabs <= 0.02);
  unmoved(folded.boxes, foldedQuiet.boxes, 'as she types with the side panel put away');
  await desk.screenshot({ path: `${out}/quietwriting-2b-writing-folded-${scheme}.png` });
  await desk.mouse.move(700, 500);
  await back(desk, 'as the pointer moves with the side panel put away');
  unmoved(folded.boxes, (await frameOf(desk)).boxes, 'as they come back with the side panel put away');
  // And the side panel brought back, for what follows.
  await desk.keyboard.press('Escape');
  await desk.keyboard.press('Control+Backslash');
  await desk.waitForFunction(() => !document.querySelector('.shell')?.classList.contains('side-closed'));

  // Escape brings them back, and so does a press away from the writer.
  await desk.keyboard.type(' again');
  await gone(desk, 'typing again');
  await desk.keyboard.press('Escape');
  await back(desk, 'as Escape is pressed');
  await writeIn(desk, '!');
  await gone(desk, 'typing once more');
  await desk.locator('.topic-top .topic-drawer-open').click();
  await back(desk, 'as the drawer is opened');

  // ── The drawer open: typing fades the frame and never the drawer ───────
  await drawerAtRest(desk).waitFor();
  await writeIn(desk, '?');
  await gone(desk, 'with the drawer open');
  const beside = await frameOf(desk);
  expect(`the drawer whole while the frame is quiet, got ${JSON.stringify(beside)}`, beside.drawer === 1);
  await desk.screenshot({ path: `${out}/quietwriting-3-drawer-${scheme}.png` });
  await desk.keyboard.press('Escape');
  await back(desk, 'as Escape is pressed with the drawer open');

  // ── Typed in a box that is no long-form writer: nothing fades ─────────
  await desk.keyboard.press('Control+Shift+P');
  const command = desk.getByRole('combobox', { name: 'Command' }).or(desk.getByLabel('Command'));
  await command.first().waitFor();
  await desk.keyboard.type('rail');
  const palette = await frameOf(desk);
  expect(`nothing faded as the palette is typed in, got ${JSON.stringify(palette)}`, !palette.quiet && palette.rail === 1);
  const offered = desk.locator('.command-line[data-command="rail.fold"]');
  await offered.waitFor();
  expect('the palette offering Show or hide the rail', (await offered.locator('.command-name').textContent()) === 'Show or hide the rail');
  await desk.keyboard.press('Escape');

  // ── Less motion: gone in the next frame, nothing between ──────────────
  const still = await signedIn({ reducedMotion: 'reduce' });
  await still.mouse.move(700, 500);
  await writeIn(still, 'x');
  const next = await still.evaluate(
    () =>
      new Promise((done) =>
        requestAnimationFrame(() =>
          done(['.shell > .rail', '.panes > .tabs, .placebar'].map((one) => Number(getComputedStyle(document.querySelector(one)).opacity))),
        ),
      ),
  );
  // The side panel open: the tabs gone, the rail whole (card 1115).
  expect(`with less motion, the tabs gone in the next frame and the rail whole, got ${next}`, next[0] === 1 && next[1] === 0);
  await still.mouse.move(200, 300);
  const now = await still.evaluate(() => ['.shell > .rail', '.panes > .tabs, .placebar'].map((one) => Number(getComputedStyle(document.querySelector(one)).opacity)));
  expect(`with less motion, back at once as the pointer moves, got ${now}`, now.every((one) => one === 1));

  // ── A phone's 390: the rail goes with the side panel; put away, typing fades the tabs and nothing moves ──
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  if (!(await phone.evaluate(() => document.querySelector('.shell')?.classList.contains('side-closed')))) {
    await phone.getByRole('button', { name: 'Collapse the side panel', exact: true }).first().click();
    await phone.waitForFunction(() => document.querySelector('.shell')?.classList.contains('side-closed'));
  }
  await phone.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  const small = await frameOf(phone);
  await writeIn(phone, ' small');
  await gone(phone, "at a phone's width with the side panel put away");
  const smallQuiet = await frameOf(phone);
  expect(`at 390 the page marked quiet and the tabs gone, got ${JSON.stringify(smallQuiet)}`, smallQuiet.quiet && smallQuiet.tabs <= 0.02 && (smallQuiet.rail === null || smallQuiet.rail <= 0.02));
  unmoved(small.boxes, smallQuiet.boxes, 'at 390 as she types');
  await phone.screenshot({ path: `${out}/quietwriting-6-phone-writing-${scheme}.png` });
  await phone.keyboard.press('Escape');
  await back(phone, "at a phone's width as Escape is pressed");
  // The side panel shown again at 390: the rail with it, whole.
  await phone.getByRole('button', { name: 'Expand the side panel', exact: true }).first().click();
  await phone.waitForFunction(() => !document.querySelector('.shell')?.classList.contains('side-closed'));
  await back(phone, "at a phone's width with the side panel shown");
  await phone.screenshot({ path: `${out}/quietwriting-7-phone-side-${scheme}.png` });

  // ── While writing kept as Keep them: nothing fades ────────────────────
  await desk.goto(`${url}/settings/appearance`);
  const keep = desk.locator('.appearance-setting [role="radio"]', { hasText: 'Keep them' });
  await keep.click();
  await desk.waitForFunction(() => document.querySelector('.appearance-setting [role="radio"][aria-checked="true"]')?.closest('.pills') && [...document.querySelectorAll('.appearance-setting [role="radio"]')].some((one) => one.textContent === 'Keep them' && one.getAttribute('aria-checked') === 'true'));
  await desk.screenshot({ path: `${out}/quietwriting-4-setting-${scheme}.png` });
  await desk.goto(`${url}/topic/Palette`);
  await desk.locator('.topic-post .ProseMirror p', { hasText: 'first paragraph' }).waitFor();
  await writeIn(desk, ' kept');
  // Typed and drawn, a frame and another: the frame is still whole.
  await desk.locator('.topic-post .ProseMirror p', { hasText: 'kept' }).waitFor();
  await desk.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  const kept = await frameOf(desk);
  expect(`nothing faded with While writing kept as Keep them, got ${JSON.stringify(kept)}`, !kept.quiet && kept.rail === 1 && kept.tabs === 1);

  // ── The rail: hidden and shown by its key, and kept ────────────────────
  const railed = await frameOf(desk);
  await desk.keyboard.press('Control+Alt+Backslash');
  await desk.locator('.shell > .rail').waitFor({ state: 'detached' });
  const away = await desk.evaluate(() => ({ shell: document.querySelector('.shell').className, main: Math.round(document.querySelector('.shell > .main').getBoundingClientRect().left), side: document.querySelector('.shell > .sidebar') && Math.round(document.querySelector('.shell > .sidebar').getBoundingClientRect().left) }));
  expect(`the rail hidden by Ctrl, Alt and \\, its room taken, got ${JSON.stringify(away)}`, away.shell.includes('rail-hidden') && (away.side === 0 || (away.side === null && away.main === 0)));
  await desk.screenshot({ path: `${out}/quietwriting-5-rail-hidden-${scheme}.png` });
  await desk.reload();
  await desk.locator('.topic-post .ProseMirror p', { hasText: 'first paragraph' }).waitFor();
  expect('the rail still hidden after a reload', (await desk.locator('.shell > .rail').count()) === 0);
  // Its places still reached by their keys.
  await desk.locator('.topic-post .ProseMirror p', { hasText: 'first paragraph' }).click();
  await desk.keyboard.press('Escape');
  const sideBefore = await desk.evaluate(() => document.querySelector('.shell > .sidebar')?.getAttribute('aria-label') ?? null);
  await desk.keyboard.press('Alt+2');
  await desk.waitForFunction((was) => (document.querySelector('.shell > .sidebar')?.getAttribute('aria-label') ?? null) !== was, sideBefore, { timeout: 10000 }).catch(() => {
    throw new Error(`expected Alt and 2 to change the side panel with the rail hidden, it stayed ${sideBefore}`);
  });
  // The palette's command brings it back.
  await desk.keyboard.press('Control+Shift+P');
  await desk.keyboard.type('Show or hide the rail');
  await desk.locator('.command-line[data-command="rail.fold"]').click();
  await desk.locator('.shell > .rail').waitFor();
  await desk.reload();
  await desk.locator('.topic-post .ProseMirror p', { hasText: 'first paragraph' }).waitFor();
  expect('the rail shown after a reload', (await desk.locator('.shell > .rail').count()) === 1);
  const again = await frameOf(desk);
  expect(`the rail where it was, got ${JSON.stringify({ railed: railed.boxes.rail, again: again.boxes.rail })}`, JSON.stringify(railed.boxes.rail) === JSON.stringify(again.boxes.rail));

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/quietwriting-failed-${nth}.png` }).catch(() => undefined);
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
