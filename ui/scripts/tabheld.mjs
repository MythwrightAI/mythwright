// A tab carried with the pointer (card 772, `src/tabdrag.ts`): held under
// the pointer, while the other tabs move aside for it, as a browser's own
// row of tabs does.
//
//   DAEMON=../target/debug/factory node scripts/tabheld.mjs [out-dir]
//
// Ada has nine tabs open in one row: the start page and eight pages. Pear
// is pointed at until its tip shows, then pressed and carried right past
// Plum: the tip goes, no tab says anything of itself while it is carried
// (no `title`, no `.tip-said`), the held tab's box is under the pointer,
// Plum has slid left by a tab's width into the room Pear left and Fig has
// not moved; let go, the order is the new one and Pear settles where Plum
// was. With the page's animations all but stopped, a tab pressed straight
// after a drop is taken: every tab is in its place at once, Fig is taken
// where it is, and the one let go where it is still drawn settling, over
// another's place. Kiwi carried to the row's start opens a gap there (Start moves a
// tab's width right); Escape puts it back, the order as it was and every
// tab where it was. Where less motion is asked for the tabs are at their
// new places from the frame after the move, never between. In a window
// narrow enough for the row to scroll, the pointer held near its end
// scrolls it there with the held tab under the pointer. Then Kiwi is
// carried onto the right of the page and the shaded box shows the half it
// would take, in greys, while the row closes up behind it; let go, two
// groups; and Pear carried over the second group's row opens a gap there
// (Kiwi moves a tab's width right) while its own row closes up behind it
// (Fig moves a tab's width left); let go, it is in the second row. Kiwi,
// wide, is carried to the very end of the first row, which scrolls for it,
// and put last there. Nothing of a drag is in the accent's colour. Pictures are `tabheld-*.png`.
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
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
const data = join(out, 'tabheld-data');
const home = join(out, 'tabheld-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);

/** The pages opened as tabs, by their titles: short, so that nine of them fit a wide window's row. */
const PAGES = ['Apple', 'Pear', 'Plum', 'Fig', 'Kiwi', 'Lime', 'Date', 'Peach'];

let failed = null;
let browser = null;
try {
  const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const ids = {};
  for (const name of PAGES) ids[name] = JSON.parse((await cli('page', 'make', name, '--body', `What is known of the ${name.toLowerCase()}.`, '--json')).stdout).id;
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 820 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** Waits, a frame at a time, for `test` in the page to be true; says `what` was not where it never is. */
  const until = async (what, test, arg) => {
    try {
      await page.waitForFunction(test, arg, { timeout: 10_000, polling: 'raf' });
    } catch (err) {
      await page.screenshot({ path: `${out}/tabheld-failed.png` });
      const drawn = await page.evaluate(() => [...document.querySelectorAll('.tabs > .tab')].map((tab) => `${tab.textContent} ${Math.round(tab.getBoundingClientRect().left)}${tab.style.transform ? ` ${tab.style.transform}` : ''}`).join('; '));
      throw new Error(`expected ${what} (${err.message.split('\n')[0]}); the tabs: ${drawn}`);
    }
  };
  /** Every row's tabs by name, in their order, a row to each `|`. */
  const rows = () =>
    page.locator('.tabs').evaluateAll((strips) => strips.map((strip) => [...strip.querySelectorAll(':scope > .tab')].map((tab) => tab.querySelector('.truncate').textContent).join(',')).join(' | '));
  const order = async (what, want) => {
    try {
      await page.waitForFunction(
        (want) =>
          [...document.querySelectorAll('.tabs')].map((strip) => [...strip.querySelectorAll(':scope > .tab')].map((tab) => tab.querySelector('.truncate').textContent).join(',')).join(' | ') === want,
        want,
        { timeout: 10_000, polling: 'raf' },
      );
    } catch {
      throw new Error(`expected ${what}: "${want}", got "${await rows()}"`);
    }
  };
  /** Where a tab is drawn now (moved aside or not), by its name. */
  const box = (name) => page.locator('.tabs > .tab', { has: page.locator('.truncate', { hasText: new RegExp(`^${name}$`) }) }).boundingBox();
  /** Waits until the tab called `name` is drawn `left` across, within a pixel and a half. */
  const drawnAt = (what, name, left) =>
    until(
      `${what}: ${name} drawn at ${left.toFixed(1)}`,
      ([name, left]) => {
        const tab = [...document.querySelectorAll('.tabs > .tab')].find((one) => one.querySelector('.truncate')?.textContent === name);
        return tab !== undefined && Math.abs(tab.getBoundingClientRect().left - left) < 1.5;
      },
      [name, left],
    );
  /** Waits until the held tab is drawn under the pointer at `x`, `y`. */
  const heldUnder = (what, x, y) =>
    until(
      `${what}: the held tab under the pointer at ${Math.round(x)}, ${Math.round(y)}`,
      ([x, y]) => {
        const held = document.querySelector('.tab-held')?.getBoundingClientRect();
        return held !== undefined && x >= held.left && x <= held.right && y >= held.top && y <= held.bottom;
      },
      [x, y],
    );
  /** No tab says anything of itself while one is carried: no tip is shown, and none has a `title` for the system to show (Preact leaves one it is told to take away empty). */
  const sayNothing = async (what) => {
    const said = await page.evaluate(() => ({
      tips: document.querySelectorAll('.tip-said').length,
      titled: [...document.querySelectorAll(':is(.tabs > .tab, .tab-held):is([title]:not([title=""]), :has([title]:not([title=""])))')].map((tab) => tab.textContent),
    }));
    expect(`${what}: no tip shown, got ${said.tips}`, said.tips === 0);
    expect(`${what}: no tab with a title, got ${said.titled.join(', ')}`, said.titled.length === 0);
  };
  /** Nothing drawn by `selector` is in the accent's colour: not its ground, its edge or its shadow. */
  const noAccent = async (what, selector) => {
    const found = await page.evaluate((selector) => {
      const probe = document.createElement('span');
      probe.style.color = 'var(--accent)';
      document.body.append(probe);
      const accent = getComputedStyle(probe).color.replace(/\s/g, '');
      probe.remove();
      const bare = accent.replace(/^rgba?\(/, '').replace(/\)$/, '').split(',').slice(0, 3).join(',');
      return [...document.querySelectorAll(selector)].flatMap((one) => {
        const style = getComputedStyle(one);
        return [style.backgroundColor, style.borderTopColor, style.borderLeftColor, style.boxShadow, style.outlineColor].filter((said) => said.replace(/\s/g, '').includes(bare));
      });
    }, selector);
    expect(`${what}: nothing of ${selector} in the accent's colour, got ${found.join('; ')}`, found.length === 0);
  };
  /**
   * Waits until no tab is sliding: settling once let go, or moving aside. A tab is measured at rest. Settling begins at
   * the frame after the new order is drawn, so two frames go by first.
   */
  const atRest = async () => {
    await frames(2);
    await rested();
  };
  const rested = () => until('the tabs at rest', () => document.querySelector('.tab-held') === null && [...document.querySelectorAll('.tabs > .tab')].every((tab) => tab.getAnimations().length === 0));
  const frames = (count = 2) => page.evaluate((count) => new Promise((done) => { const next = (left) => (left === 0 ? done() : requestAnimationFrame(() => next(left - 1))); next(count); }), count);

  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  for (const name of PAGES) {
    await page.evaluate((address) => (location.hash = address), `#/topic/${encodeURIComponent(ids[name])}`);
    await page.locator('.tab[aria-selected="true"] .truncate', { hasText: new RegExp(`^${name}$`) }).waitFor();
  }
  const NINE = 'Start,Apple,Pear,Plum,Fig,Kiwi,Lime,Date,Peach';
  await order('the nine tabs in one row', NINE);

  await atRest();
  // Pointed at until its tip shows, then pressed and carried right past Plum.
  const [activity, measurements, members] = [await box('Pear'), await box('Plum'), await box('Fig')];
  const pitch = measurements.x - activity.x;
  expect(`tabs a tab's width apart, got ${pitch}`, pitch > 40);
  const y = activity.y + activity.height / 2;
  await page.mouse.move(activity.x + activity.width / 2, y);
  await page.locator('.tip-said').waitFor();
  await page.mouse.down();
  const to = activity.x + activity.width / 2 + pitch * 0.8;
  await page.mouse.move(to, y, { steps: 8 });
  await heldUnder('carried along the row', to, y);
  await drawnAt('Plum slid into the room Pear left', 'Plum', activity.x);
  expect('Fig where it was', Math.abs((await box('Fig')).x - members.x) < 1.5);
  await sayNothing('carried');
  await noAccent('carried', '.tab-held, .tabs > .tab');
  await order('the order not changed while it is carried', NINE);
  await page.screenshot({ path: `${out}/tabheld-1-carried.png` });
  await page.mouse.up();
  await order('Pear after Plum once let go', "Start,Apple,Plum,Pear,Fig,Kiwi,Lime,Date,Peach");
  await drawnAt('Pear settled where Plum was', 'Pear', measurements.x);
  await until('the held tab gone once it has settled', () => document.querySelector('.tab-held') === null);
  // Every one but that under the pointer, whose title the client's tips hold to say it themselves once the pointer rests.
  const untitled = await page.evaluate(([x, y]) => {
    const under = document.elementFromPoint(x, y)?.closest('.tab');
    return [...document.querySelectorAll('.tabs > .tab')].filter((tab) => tab !== under && !tab.getAttribute('title')).map((tab) => tab.textContent);
  }, [to, y]);
  expect(`the tabs to say what they are again, got none from ${untitled.join(', ')}`, untitled.length === 0);
  const AFTER = "Start,Apple,Plum,Pear,Fig,Kiwi,Lime,Date,Peach";

  await atRest();
  // Pressed straight after a drop, a tab is taken, whether or not the one let go is still being drawn settling. The
  // page's animations are all but stopped, so that it is, however long the presses take.
  {
    const slowed = await page.context().newCDPSession(page);
    await slowed.send('Animation.enable');
    await slowed.send('Animation.setPlaybackRate', { playbackRate: 0.001 });
    const held = async (what, name) => {
      const got = await page.locator('.tab-held .truncate').textContent();
      expect(`${what}: ${name} taken, got ${got}`, got === name);
    };
    const settlingStill = async (what) => {
      const count = await page.locator('.tab-held').count();
      expect(`${what}: the tab let go still being drawn settling`, count === 1);
    };
    const [pear, fig] = [await box('Pear'), await box('Fig')];
    const [middle, half] = [pear.x + pear.width / 2, pear.width / 2];
    // Dropped one place on before the others have moved aside: they are in their places at once, and one is pressed there.
    await page.mouse.move(middle, y);
    await page.mouse.down();
    await page.mouse.move(middle + pitch * 0.8, y, { steps: 2 });
    await page.mouse.up();
    await order('Pear after Fig', 'Start,Apple,Plum,Fig,Pear,Kiwi,Lime,Date,Peach');
    const [figNow, pearNow] = [await box('Fig'), await box('Pear')];
    expect(`Fig in its place at once (${pear.x}), got ${figNow.x}`, Math.abs(figNow.x - pear.x) < 1.5);
    expect(`Pear in its place at once (${fig.x}), got ${pearNow.x}`, Math.abs(pearNow.x - fig.x) < 1.5);
    await settlingStill('pressed straight after a drop');
    await page.mouse.move(pear.x + 20, y);
    await page.mouse.down();
    await page.mouse.move(pear.x + 10, y, { steps: 3 });
    await held('pressed straight after a drop', 'Fig');
    await heldUnder('pressed straight after a drop', pear.x + 10, y);
    await page.keyboard.press('Escape');
    await page.mouse.up();
    // Dropped over half a place off: pressed where it is still drawn, over Fig's place, it is Pear that is taken, and held where it was pressed.
    await page.mouse.move(fig.x + half, y);
    await page.mouse.down();
    await page.mouse.move(fig.x + half - pitch * 0.6, y, { steps: 2 });
    await page.mouse.up();
    await order('Pear before Fig again', AFTER);
    await settlingStill('pressed where it is drawn');
    const over = fig.x + pitch * 0.2;
    await page.mouse.move(over, y);
    await page.mouse.down();
    await page.mouse.move(over - 8, y, { steps: 3 });
    await held('pressed where it is drawn', 'Pear');
    await heldUnder('pressed where it is drawn', over - 8, y);
    await page.keyboard.press('Escape');
    await page.mouse.up();
    await order('the order as it was', AFTER);
    await slowed.send('Animation.setPlaybackRate', { playbackRate: 1 });
    await slowed.detach();
  }

  // Kiwi carried to the row's start opens a gap there; Escape puts it back.
  const [trash, start] = [await box('Kiwi'), await box('Start')];
  await page.mouse.move(trash.x + trash.width / 2, y);
  await page.mouse.down();
  const first = start.x + trash.width / 2 - 4;
  await page.mouse.move(first, y, { steps: 10 });
  await heldUnder('carried to the start', first, y);
  await drawnAt('Start moved a tab\'s width right for it', 'Start', start.x + pitch);
  await page.screenshot({ path: `${out}/tabheld-2-at-start.png` });
  await page.evaluate(() => {
    window.heardEscape = 0;
    document.addEventListener('keydown', (event) => event.key === 'Escape' && (window.heardEscape += 1));
  });
  await page.keyboard.press('Escape');
  await page.mouse.up();
  expect('that Escape used there, and heard by nothing else', (await page.evaluate(() => window.heardEscape)) === 0);
  expect('the keyboard still on the tab put back', (await page.evaluate(() => document.activeElement?.querySelector('.truncate')?.textContent)) === 'Kiwi');
  await order('the order as it was after Escape', AFTER);
  await drawnAt('Kiwi back where it was', 'Kiwi', trash.x);
  await drawnAt('Start back where it was', 'Start', start.x);
  expect('no tab left moved aside after Escape', (await page.locator('.tabs > .tab[style*="transform"]').count()) === 0);

  await atRest();
  // Where less motion is asked for, the tabs are where they go from the frame after the move, never between.
  await page.emulateMedia({ reducedMotion: 'reduce' });
  {
    const [secrets, news] = [await box('Lime'), await box("Date")];
    await page.mouse.move(secrets.x + secrets.width / 2, y);
    await page.mouse.down();
    await page.mouse.move(secrets.x + secrets.width / 2 + pitch * 0.8, y, { steps: 6 });
    await frames();
    const now = await box("Date");
    expect(`with less motion, Date at once where it goes (${secrets.x}), got ${now.x}`, Math.abs(now.x - secrets.x) < 1.5);
    await page.mouse.move(secrets.x + secrets.width / 2, y, { steps: 6 });
    await frames();
    expect('and back at once', Math.abs((await box("Date")).x - news.x) < 1.5);
    await page.mouse.up();
    await order('nothing moved, let go where it was', AFTER);
  }
  await page.emulateMedia({ reducedMotion: 'no-preference' });

  // A row narrower than its tabs is scrolled while the pointer is held near its end.
  await page.setViewportSize({ width: 820, height: 820 });
  {
    const strip = page.locator('.tabs').first();
    await strip.evaluate((row) => (row.scrollLeft = 0));
    const sizes = () => strip.evaluate((row) => ({ scroll: row.scrollLeft, most: row.scrollWidth - row.clientWidth }));
    expect(`the row to scroll at this width (${JSON.stringify(await sizes())})`, (await sizes()).most > 0);
    await atRest();
    const from = await box('Start');
    const end = await strip.evaluate((row) => {
      const kept = ['.tabs-new', '.tabs-tail'].reduce((sum, part) => sum + (row.querySelector(`:scope > ${part}`)?.offsetWidth ?? 0), 0);
      return row.getBoundingClientRect().left + row.clientWidth - kept;
    });
    await page.mouse.move(from.x + from.width / 2, y);
    await page.mouse.down();
    await page.mouse.move(end - 6, y, { steps: 12 });
    await until('the row scrolled to its end with the pointer held there', () => {
      const row = document.querySelector('.tabs');
      return row.scrollLeft >= row.scrollWidth - row.clientWidth - 1;
    });
    await heldUnder('the held tab still under the pointer as the row scrolled', end - 6, y);
    await page.screenshot({ path: `${out}/tabheld-3-scrolled.png` });
    await page.keyboard.press('Escape');
    await page.mouse.up();
    await order('the order as it was after Escape, scrolled', AFTER);
    expect('the page not scrolled sideways', (await page.evaluate(() => document.scrollingElement.scrollLeft)) === 0);
  }
  await page.setViewportSize({ width: 1280, height: 820 });

  // Onto the right of the page: the half it would take is shaded, in greys; let go, two groups.
  {
    await atRest();
    const view = await page.locator('.view').first().boundingBox();
    const trash = await box('Kiwi');
    await page.mouse.move(trash.x + trash.width / 2, y);
    await page.mouse.down();
    const [x, down] = [view.x + view.width * 0.95, view.y + view.height * 0.5];
    await page.mouse.move(x, down, { steps: 8 });
    await page.locator('.landing').waitFor();
    await heldUnder('carried over the page', x, down);
    await drawnAt('the row closed up behind it', 'Lime', trash.x);
    await noAccent('over the page', '.landing, .tab-held');
    await sayNothing('over the page');
    await page.screenshot({ path: `${out}/tabheld-4-landing.png` });
    await page.mouse.up();
    await order('two groups', "Start,Apple,Plum,Pear,Fig,Lime,Date,Peach | Kiwi");
  }

  // Over the second group's row: a gap opens there, and the first row closes up behind it.
  {
    await atRest();
    const [activity, trash] = [await box('Pear'), await box('Kiwi')];
    await page.mouse.move(activity.x + activity.width / 2, y);
    await page.mouse.down();
    const x = trash.x + 6;
    await page.mouse.move(x, y, { steps: 12 });
    await heldUnder('carried over the other row', x, y);
    const room = await page.locator('.tabs').nth(1).evaluate((row) => {
      const tab = row.querySelector(':scope > .tab');
      const style = getComputedStyle(tab);
      return tab.offsetWidth + parseFloat(style.marginLeft) + parseFloat(style.marginRight);
    });
    await drawnAt('Kiwi moved a tab\'s width right in its row', 'Kiwi', trash.x + room);
    // Where Pear's own tab is laid out, not drawn, in its row: the row may have been scrolled on as the pointer crossed its end.
    await until(
      'Fig moved into the room Pear left in its own row',
      () => {
        const tabs = [...document.querySelectorAll('.tabs > .tab')];
        const [fig, pear] = ['Fig', 'Pear'].map((name) => tabs.find((tab) => tab.querySelector('.truncate')?.textContent === name)?.getBoundingClientRect());
        return fig !== undefined && pear !== undefined && Math.abs(fig.left - pear.left) < 1.5;
      },
    );
    await until('the + of that row moved along, clear of Kiwi', () => {
      const row = document.querySelectorAll('.tabs')[1];
      const [plus, kiwi] = [row.querySelector('.tabs-new').getBoundingClientRect(), row.querySelector(':scope > .tab').getBoundingClientRect()];
      return plus.left >= kiwi.right - 1;
    });
    expect('no shaded box over a row', (await page.locator('.landing').count()) === 0);
    await sayNothing('over the other row');
    await noAccent('over the other row', '.tab-held, .tabs > .tab');
    const [wide, kiwi] = [await page.locator('.tab-held').boundingBox(), await box('Kiwi')];
    expect(`the held tab as wide as that row's (${kiwi.width}), got ${wide.width}`, Math.abs(wide.width - kiwi.width) < 1);
    await page.screenshot({ path: `${out}/tabheld-5-other-row.png` });
    await page.mouse.up();
    await order('Pear in the second row, before Kiwi', "Start,Apple,Plum,Fig,Lime,Date,Peach | Pear,Kiwi");
  }

  // A wide tab of one row carried to the very end of another whose narrow tabs are more than it has room for.
  {
    await atRest();
    const kiwi = await box('Kiwi');
    const end = await page.locator('.tabs').first().evaluate((row) => row.getBoundingClientRect().left + row.clientWidth - row.querySelector('.tabs-new').offsetWidth);
    await page.mouse.move(kiwi.x + kiwi.width / 2, y);
    await page.mouse.down();
    await page.mouse.move(end - 6, y, { steps: 12 });
    await until('the first row scrolled to the end of what it would hold', () => {
      const row = document.querySelector('.tabs');
      return row.querySelector('.tabs-gap') !== null && row.scrollLeft >= row.scrollWidth - row.clientWidth - 1;
    });
    await page.mouse.up();
    await order('Kiwi last in the first row', 'Start,Apple,Plum,Fig,Lime,Date,Peach,Kiwi | Pear');
  }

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
