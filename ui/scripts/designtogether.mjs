// Designing together (D8), by two people each in a browser of their own,
// one in the dark and one in the light: each sees the other's face at the
// canvas's head, their pointer with their name on the board (where it is
// over the same node of the frame, whatever either's pan and zoom), and
// what they selected outlined in their colour. What one writes arrives in
// the other's frame with the other's selection kept; one's undo takes back
// only their own edit, the other's since kept. A comment is pinned to a
// node by C and a press, opened from the other browser and answered with
// an @ name; the node is moved and the pin follows it. The design is named
// a version, changed, the version opened read-only, compared with now and
// restored, and what it was before restoring is a version too. Pressing a
// face follows them. At a phone's width nothing lies over anything else.
//
//   DAEMON=../target/debug/factory node scripts/designtogether.mjs [out-dir]
//
// Ada owns the factory and invites Nell; Shop is given the design library
// that ships (`design init`), whose canvas has the sign-in screen on it.
// The environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// designing together (`docs/working/design.md`, *Designing together*), Ada in
// the dark and Nell in the light, each in a browser of their own: each sees the
// other's face at the canvas's head; Nell's pointer over her heading drawn over
// Ada's heading at Ada's zoom, and still after Ada zooms and pans; Nell's
// selection outlined on Ada's board in her colour, over Ada's heading. Ada
// writes the link's words, Nell the heading's while Ada has the link selected:
// both in the file, Ada's selection kept; Ada's undo takes back her words
// alone. C and a press pin a comment to the heading, kept by its node; Nell
// opens it and answers with @Ada chosen from those offered, the pin counting
// two on Ada's board; the heading moved after the lead by the arrow, the pin on
// it on both boards. The history naming both; a version named, the heading
// changed, the version opened read-only (nothing to add with), compared with
// now (both sides, the change outlined), Changes the screen's file line by line
// at 1280 and 390, inside its box and as wide as the compare (card 1281), Side
// by side the pictures again, restored, and the versions before and after the
// restore listed by `design versions`. Nell follows Ada by her face to Ada's
// zoom, and her own key stops it; the Comments panel lists the pin, Resolve
// hides it, Show resolved shows it again. At 390 wide in the dark and the
// light, the Comments panel open, nothing crowded.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'designtogether-data');
const home = join(out, 'designtogether-home');
const hers = join(out, 'designtogether-home-nell');

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
// Homes of their own, so that nothing here reads or writes what a factory already on this machine keeps.
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nellCli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
const SCREEN = 'design/screens/sign-in.json';
const fileNow = async () => JSON.parse((await cli('file', 'read', 'shop', SCREEN)).stdout);
const find = (node, id) => (node.id === id ? node : (node.children ?? []).map((child) => find(child, id)).find(Boolean));
/** The screen's file once it is as `want` says, read again until it is (each read a command; no waiting else). */
const saved = async (want, what) => {
  for (let tries = 0; tries < 300; tries += 1) {
    const screen = await fileNow();
    if (want(screen)) return screen;
  }
  throw new Error(`expected the screen to be saved ${what}`);
};

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nellCli('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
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
  const shown = async (locator, what, timeout = 15000) => {
    await locator.first().waitFor({ timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const near = (a, b, by = 3) => Math.abs(a - b) <= by;
  /** Waits until `holds` is true of what the page shows, asked again each frame, for fifteen seconds at most. */
  const until = async (page, holds, arg, what) => {
    await page.waitForFunction(holds, arg, { timeout: 15000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  async function signedIn(email, options) {
    const context = await browser.newContext({ viewport: { width: 1440, height: 960 }, ...options });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/shop/design`);
    await page.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
    await page.locator('iframe[title="Sign in frame"]').waitFor();
    await page.waitForFunction(() => document.querySelector('iframe[title="Sign in frame"]')?.contentDocument?.querySelector('[data-node="forgot"]'));
    return page;
  }
  /** Where a node of the sign-in screen is drawn on a page. */
  const drawnAt = async (page, node) => {
    await page.waitForFunction((node) => {
      const doc = document.querySelector('iframe[title="Sign in frame"]')?.contentDocument;
      return doc?.readyState === 'complete' && (doc.querySelector(`[data-instance="${node}"]`) || doc.querySelector(`[data-node="${node}"]`));
    }, node);
    return page.evaluate((node) => {
      const frame = document.querySelector('iframe[title="Sign in frame"]');
      const doc = frame.contentDocument;
      const element = doc.querySelector(`[data-instance="${node}"]`) ?? [...doc.querySelectorAll(`[data-node="${node}"]`)].find((one) => !one.closest('[data-instance]'));
      const outer = frame.getBoundingClientRect();
      const scale = outer.width / frame.offsetWidth;
      const inner = element.getBoundingClientRect();
      return { x: outer.x + inner.x * scale, y: outer.y + inner.y * scale, width: inner.width * scale, height: inner.height * scale };
    }, node);
  };
  const middleOf = (box) => ({ x: box.x + box.width / 2, y: box.y + box.height / 2 });
  const textIn = (page, node, text) =>
    until(page, ([node, text]) => document.querySelector('iframe[title="Sign in frame"]')?.contentDocument?.querySelector(`[data-node="${node}"]`)?.textContent === text, [node, text], `${node} to say “${text}”`);
  /** Waits until the box of `selector` (its point: its top left, or with `foot` its lower left) is over where `node` of the sign-in frame is drawn. */
  const over = (page, selector, node, what, foot = false) =>
    until(
      page,
      ([selector, node, foot]) => {
        const frame = document.querySelector('iframe[title="Sign in frame"]');
        const element = frame?.contentDocument?.querySelector(`[data-node="${node}"]`);
        const mark = document.querySelector(selector);
        if (!element || !mark) return false;
        const outer = frame.getBoundingClientRect();
        const scale = outer.width / frame.offsetWidth;
        const inner = element.getBoundingClientRect();
        const box = { x: outer.x + inner.x * scale, y: outer.y + inner.y * scale, width: inner.width * scale, height: inner.height * scale };
        const at = mark.getBoundingClientRect();
        const point = { x: at.x, y: foot ? at.bottom : at.y };
        return point.x >= box.x - 4 && point.x <= box.x + box.width + 4 && point.y >= box.y - 4 && point.y <= box.y + box.height + 4;
      },
      [selector, node, foot],
      what,
    );
  const layer = (page, node) => page.getByRole('navigation', { name: 'Layers' }).locator(`[data-node-layer="${node}"]`);
  const boardOf = (page) => page.getByRole('application', { name: 'Canvas' });

  // Ada in the dark, Nell in the light: each sees the other's face at the canvas's head.
  const ada = await signedIn('ada@example.com', { colorScheme: 'dark' });
  const nell = await signedIn('nell@example.com', { colorScheme: 'light' });
  await shown(ada.locator('.design-bar .live-face[aria-label^="Nell"]'), "Nell's face at the head of Ada's canvas");
  await shown(nell.locator('.design-bar .live-face[aria-label^="Ada"]'), "Ada's face at the head of Nell's canvas");
  // Each frame as large as the board shows it, so that each is at a zoom of its own.
  for (const page of [ada, nell]) {
    await page.locator('[data-frame="sign-in"] [data-frame-label]').click();
    await page.keyboard.press('Shift+Digit2');
  }
  await boardOf(nell).focus();
  await nell.keyboard.press('Minus');

  // Nell's pointer over the heading is drawn on Ada's board over Ada's heading, at Ada's zoom, with her name.
  const nellsHeading = middleOf(await drawnAt(nell, 'heading'));
  await nell.mouse.move(nellsHeading.x - 30, nellsHeading.y - 20);
  await nell.mouse.move(nellsHeading.x, nellsHeading.y, { steps: 4 });
  const pointer = ada.locator('.live-pointer[data-who="Nell"]');
  await shown(pointer, "Nell's pointer on Ada's board");
  await over(ada, '.live-pointer[data-who="Nell"]', 'heading', "Nell's pointer over Ada's heading");
  expect("the pointer says Nell's name", (await pointer.textContent()).includes('Nell'));
  // Ada zooms in and pans: the pointer is still over the heading, where it is drawn now.
  await boardOf(ada).focus();
  await ada.keyboard.press('Equal');
  await ada.keyboard.press('ArrowLeft');
  await over(ada, '.live-pointer[data-who="Nell"]', 'heading', "Nell's pointer over Ada's heading at Ada's new zoom");
  let heading = await drawnAt(ada, 'heading');

  // Nell selects the heading: it is outlined on Ada's board in her colour, where Ada's heading is.
  await layer(nell, 'heading').click();
  const theirs = ada.locator('.live-selected[data-who="Nell"][data-node="heading"]');
  await shown(theirs, "Nell's selection outlined on Ada's board");
  const outline = await theirs.boundingBox();
  expect(`Nell's selection drawn over Ada's heading (${JSON.stringify(outline)} for ${JSON.stringify(heading)})`, near(outline.x, heading.x) && near(outline.width, heading.width) && near(outline.height, heading.height));
  await ada.screenshot({ path: join(out, 'designtogether-presence-dark.png') });
  await nell.screenshot({ path: join(out, 'designtogether-presence-light.png') });

  // Ada writes the “forgot” link's words; then Nell writes the heading's while Ada still has hers selected.
  const writeIn = async (page, node, text) => {
    await layer(page, node).click();
    await page.locator(`.edit-selected[data-selected-node="${node}"]`).waitFor();
    await boardOf(page).focus();
    await page.keyboard.press('Enter');
    const writing = page.getByRole('textbox', { name: 'The text, written in place' });
    await writing.waitFor();
    await writing.fill(text);
    await writing.press('Enter');
  };
  const original = await fileNow();
  await writeIn(ada, 'forgot', 'Lost it?');
  await saved((screen) => find(screen.root, 'forgot').props.text === 'Lost it?', "with Ada's words");
  await textIn(nell, 'forgot', 'Lost it?');
  await layer(ada, 'forgot').click();
  await writeIn(nell, 'heading', 'Welcome back');
  await saved((screen) => find(screen.root, 'heading').props.text === 'Welcome back' && find(screen.root, 'forgot').props.text === 'Lost it?', "with both people's words");
  await textIn(ada, 'heading', 'Welcome back');
  await ada.locator('.edit-selected[data-selected-node="forgot"]').waitFor();
  expect("Ada's selection kept as Nell's edit is drawn", (await ada.locator('.edit-selected').count()) === 1);

  // Ada's undo takes back her words alone: Nell's heading, written since, stays.
  await boardOf(ada).focus();
  await ada.keyboard.press('Control+KeyZ');
  await saved((screen) => find(screen.root, 'forgot').props.text === find(original.root, 'forgot').props.text && find(screen.root, 'heading').props.text === 'Welcome back', "with Ada's edit undone and Nell's kept");
  await textIn(nell, 'forgot', find(original.root, 'forgot').props.text);

  // A comment pinned to the heading: C, and a press on it.
  await boardOf(ada).focus();
  await ada.keyboard.press('KeyC');
  heading = await drawnAt(ada, 'heading');
  await ada.mouse.click(heading.x + 10, heading.y + heading.height / 2);
  const composer = ada.getByRole('region', { name: 'New comment' });
  await shown(composer, 'the new comment where it was pressed');
  await composer.getByRole('textbox', { name: 'Comment' }).fill('Is this the welcome we want?');
  await composer.getByRole('button', { name: 'Comment', exact: true }).click();
  const pinOf = (page) => page.locator('.canvas-pin');
  await shown(pinOf(nell), "Ada's pin on Nell's board");
  await shown(pinOf(ada), "the pin on Ada's own board");
  const pinnedOn = await pinOf(ada).first().getAttribute('data-pin');
  const record = JSON.parse((await cli('record', 'show', pinnedOn, '--json')).stdout);
  expect(`the pin kept by its node (${JSON.stringify(record.data)})`, record.data.node === 'heading' && record.data.frame === 'sign-in');

  // Nell opens it and answers Ada by name.
  await pinOf(nell).click();
  const thread = nell.locator(`.canvas-thread[data-thread="${pinnedOn}"]`);
  await shown(thread.locator('.comment', { hasText: 'Is this the welcome we want?' }), "Ada's comment in the pin's thread on Nell's board");
  const reply = thread.getByRole('textbox', { name: 'Add a comment' });
  await reply.click();
  await reply.pressSequentially('Yes, @Ad');
  await shown(nell.getByRole('listbox').getByRole('option', { name: /@ada/i }), 'Ada offered as @Ad is typed');
  await nell.keyboard.press('Tab');
  await reply.pressSequentially('it reads well.');
  await nell.keyboard.press('Enter');
  await shown(thread.locator('.comment', { hasText: 'it reads well.' }), "Nell's answer in the thread");
  await until(ada, (id) => document.querySelector(`.canvas-pin[data-pin="${id}"] .canvas-pin-count`)?.textContent === '2', pinnedOn, 'the pin to count two comments on Ada’s board');
  await nell.screenshot({ path: join(out, 'designtogether-pinned-light.png') });

  // The heading moved after the lead: the pin is on it where it is now, on both boards.
  const before = await drawnAt(ada, 'heading');
  await nell.getByRole('button', { name: 'Close the comments' }).first().click();
  await layer(nell, 'heading').click();
  await boardOf(nell).focus();
  await nell.keyboard.press('ArrowDown');
  await saved((screen) => find(screen.root, 'intro').children.map((one) => one.id).join() === 'lead,heading', 'with the heading after the lead');
  for (const page of [ada, nell]) {
    await until(page, () => {
      const doc = document.querySelector('iframe[title="Sign in frame"]')?.contentDocument;
      return [...(doc?.querySelector('[data-node="intro"]')?.children ?? [])].map((one) => one.dataset.node).join() === 'lead,heading';
    }, null, 'the heading drawn after the lead');
    // The pin's point is its lower left corner.
    await over(page, '.canvas-pin', 'heading', 'the pin on the heading where it moved to', true);
    if (page === ada) expect('the heading moved down', (await drawnAt(page, 'heading')).y > before.y + 2);
  }

  // A version named, the design changed, the version opened, compared with now, and restored.
  await ada.locator('.design-bar').getByRole('button', { name: "Show the design's history and versions", exact: true }).click();
  const versions = ada.getByRole('complementary', { name: 'Versions' });
  await shown(versions, 'the Versions panel');
  await shown(versions.locator('.canvas-change', { hasText: 'screens/sign-in.json' }), 'the changes of the screen in its history');
  const historyText = await versions.locator('.canvas-history').textContent();
  expect(`both people in the history (${historyText.slice(0, 200)})`, historyText.includes('Nell') && historyText.includes('Ada'));
  await versions.getByRole('textbox', { name: 'Version name' }).fill('Before checkout redesign');
  await versions.getByRole('button', { name: 'Name version', exact: true }).click();
  const listed = versions.locator('[data-version="Before checkout redesign"]');
  await shown(listed, 'the version listed');
  const kept = await fileNow();
  await writeIn(nell, 'heading', 'Check out');
  await saved((screen) => find(screen.root, 'heading').props.text === 'Check out', 'with the heading changed after the version');
  await textIn(ada, 'heading', 'Check out');
  await listed.click();
  const bar = ada.locator('.design-version-bar[data-version="Before checkout redesign"]');
  await shown(bar, 'the version opened, said to be read-only');
  await textIn(ada, 'heading', 'Welcome back');
  expect('nothing written while a version is open', (await ada.getByRole('button', { name: 'Add a phone screen' }).count()) === 0);
  await ada.screenshot({ path: join(out, 'designtogether-version-dark.png') });
  await bar.getByRole('button', { name: 'Compare with now', exact: true }).click();
  const compared = ada.locator(`.design-compare [data-file="${SCREEN}"]`);
  await shown(compared, 'the screen compared, the version beside now');
  expect('the version and now side by side', (await compared.locator('.design-side').count()) === 2);
  await until(ada, () => [...document.querySelectorAll('.design-compare iframe')].some((frame) => frame.contentDocument?.querySelector('[data-changed]')), null, 'the changed nodes outlined');
  await ada.screenshot({ path: join(out, 'designtogether-compare-dark.png') });
  // Changes: the screen's file line by line as a code review draws a change (card 1281), the version's heading taken
  // out and now's put in; on a phone's width too, inside its box and nothing of the page sideways.
  const compareView = ada.locator('.design-compare > .diff-view');
  await compareView.getByRole('tab', { name: 'Changes', exact: true }).click();
  const fileDiff = compared.locator('.line-diff');
  await shown(fileDiff, "the screen's file drawn line by line");
  expect('no pictures while Changes is chosen', (await compared.locator('.design-side').count()) === 0);
  let putAway = false;
  for (const width of [1280, 390]) {
    await ada.setViewportSize({ width, height: 860 });
    // Narrowed, the side panel lies over the page as a phone's does: put away, as a phone's is, to see the page.
    const collapse = ada.getByRole('button', { name: 'Collapse the side panel', exact: true });
    if (width < 760 && (await collapse.count()) > 0 && (await collapse.first().isVisible())) {
      await collapse.first().dispatchEvent('click');
      await until(ada, () => !document.querySelector('.shell > .sidebar, .side-leaving, .side-under-leaving'), null, 'the side panel put away');
      putAway = true;
    }
    const drawn = await fileDiff.evaluate((one) => {
      const box = one.getBoundingClientRect();
      const lines = [...one.querySelectorAll('.line-diff-line')];
      return {
        removed: lines.filter((line) => line.dataset.kind === 'removed').map((line) => line.textContent),
        added: lines.filter((line) => line.dataset.kind === 'added').map((line) => line.textContent),
        outside: lines.filter((line) => line.getBoundingClientRect().right > box.right + 0.5).length,
        right: box.right,
        wide: box.width,
        room: one.closest('.design-compare').clientWidth,
        within: one.scrollWidth - one.clientWidth,
        window: window.innerWidth,
      };
    });
    expect(`at ${width}, the heading's words taken out and put in, got ${JSON.stringify([drawn.removed, drawn.added])}`, drawn.removed.some((line) => line.includes('Welcome back')) && drawn.added.some((line) => line.includes('Check out')));
    expect(`at ${width}, every line inside the difference, as wide as the compare, got ${JSON.stringify(drawn)}`, drawn.outside === 0 && drawn.within <= 0 && drawn.right <= drawn.window + 0.5 && drawn.wide >= drawn.room - 40);
    await fileDiff.scrollIntoViewIfNeeded();
    await ada.screenshot({ path: join(out, `designtogether-compare-changes-${width}.png`) });
  }
  await ada.setViewportSize({ width: 1440, height: 960 });
  if (putAway) {
    await ada.getByRole('button', { name: 'Expand the side panel', exact: true }).first().dispatchEvent('click');
    await sideSettled(ada);
  }
  await compareView.getByRole('tab', { name: 'Side by side', exact: true }).click();
  await shown(compared.locator('.design-side').first(), 'the pictures again with Side by side');
  await bar.getByRole('button', { name: 'Restore', exact: true }).click();
  await saved((screen) => find(screen.root, 'heading').props.text === 'Welcome back', 'as the version had it');
  await bar.waitFor({ state: 'detached' });
  const all = (await cli('design', 'versions', 'shop')).stdout;
  expect(`what it was before restoring kept as a version (${all})`, all.includes('Before restoring “Before checkout redesign”') && all.includes('“Before checkout redesign” restored'));
  expect('the restored screen is the version’s', JSON.stringify((await fileNow()).root) === JSON.stringify(kept.root));
  await textIn(nell, 'heading', 'Welcome back');

  // Pressing Ada's face, Nell follows her view; moving her own board stops it.
  await nell.locator('.design-bar .live-face[aria-label^="Ada"]').click();
  await shown(nell.locator('.canvas-following', { hasText: 'Following Ada' }), 'Nell following Ada');
  await boardOf(ada).focus();
  await ada.keyboard.press('Shift+Digit0');
  await until(nell, () => document.querySelector('.canvas-zoom')?.textContent === '100%', null, "Nell's view at Ada's zoom");
  await boardOf(nell).focus();
  await nell.keyboard.press('Minus');
  await nell.locator('.canvas-following').waitFor({ state: 'detached' });

  // The Comments panel lists the pin; resolved, it is hidden unless asked for.
  await boardOf(nell).focus();
  await nell.keyboard.press('Shift+KeyC');
  const comments = nell.getByRole('complementary', { name: 'Comments' });
  await shown(comments.locator(`[data-pin-item="${pinnedOn}"]`), 'the pin in the Comments panel');
  await comments.locator(`[data-pin-item="${pinnedOn}"]`).click();
  await thread.getByRole('button', { name: 'Resolve', exact: true }).click();
  await comments.locator(`[data-pin-item="${pinnedOn}"]`).waitFor({ state: 'detached' });
  await comments.getByLabel('Show resolved').check();
  await shown(comments.locator(`[data-pin-item="${pinnedOn}"].resolved`), 'the resolved pin shown when asked for');
  await nell.screenshot({ path: join(out, 'designtogether-comments-light.png') });

  // At a phone's width, Ada's canvas with Nell on it: nothing over anything else or past the window.
  for (const scheme of ['dark', 'light']) {
    const phone = await signedIn('ada@example.com', { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, colorScheme: scheme });
    await shown(phone.locator('.design-bar .live-face[aria-label^="Nell"]'), "Nell's face at 390 wide");
    await boardOf(phone).focus();
    await phone.keyboard.press('Shift+KeyC');
    await shown(phone.getByRole('complementary', { name: 'Comments' }), 'the Comments panel at 390 wide');
    for (const at of [0, 600]) {
      await phone.locator('.design-page .design-scroll').evaluate((body, at) => body.scrollTo(0, at), at);
      const wrong = await pageCrowded(phone, '.design-page');
      expect(`nothing crowded at 390 wide in the ${scheme}, scrolled ${at} (${wrong.join('; ')})`, wrong.length === 0);
    }
    await phone.screenshot({ path: join(out, `designtogether-phone-${scheme}.png`) });
    await phone.context().close();
  }
  await writeFile(join(out, 'designtogether-done.txt'), 'all good\n');

  expect(`no errors on the pages (${problems.join('; ')})`, problems.length === 0);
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
console.log(`designtogether: all good; pictures in ${out}`);
