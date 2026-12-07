// The visual editor of a design canvas, by the boxes and by the screen's
// file: a press selects the node under it and a double press goes inside;
// hovering outlines with the node's name; a node dragged among its
// siblings in a flex parent is put where it was dropped; an arrow moves it
// one place; an image resized by its handle comes onto a sibling's edge,
// with a guide; a text written in place; a colour set from a token and a
// value that does not fit refused in its sentence; undo and redo put back
// exactly what the file was; a component of the library put in; an
// edit by another program drawn without losing what is selected; the
// frame times of a drag; a frame taken away with its screen; and at a
// phone's width nothing over anything else. Pictures in the scheme it
// runs in.
//
//   DAEMON=../target/debug/factory node scripts/designedit.mjs [out-dir]
//
// Shop is given the design library that ships (`design init`), whose
// canvas has the sign-in screen on it. The environment variables are
// those of walkthrough.mjs.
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
const data = join(out, 'designedit-data');
const home = join(out, 'designedit-home');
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
const SCREEN = 'design/screens/sign-in.json';
const fileNow = async () => (await cli('file', 'read', 'shop', SCREEN)).stdout;
// Each change of the screen's file as the daemon says it (`project.file.changed`), followed from before anything is
// changed: a save is waited for by its own word, not by reading the file so many times. Under load a save came
// later than three hundred reads of the file took, and the check gave up on one still on its way.
const changes = spawn(binary, ['events', '--follow', '--limit', '1', '--topics', 'project.file.changed', '--json', '--url', url], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(changes);
let heard = 0;
let woken = () => {};
let partial = '';
changes.stdout.on('data', (chunk) => {
  partial += chunk.toString();
  const lines = partial.split('\n');
  partial = lines.pop() ?? '';
  for (const line of lines) {
    if (!line.trim().startsWith('{')) continue;
    const event = JSON.parse(line);
    if (event.data?.path === SCREEN) {
      heard += 1;
      woken();
    }
  }
});
/** Whether the file was said to change after the `seen`th change, waiting at most `within` ms for it. */
const changedAfter = (seen, within) =>
  new Promise((done) => {
    if (heard > seen) return done(true);
    const bound = setTimeout(() => done(false), within);
    woken = () => {
      if (heard <= seen) return;
      clearTimeout(bound);
      done(true);
    };
  });
/** What the page says it has selected and where the keyboard is, for whoever reads why a save never came. */
let looked = null;
const pageSays = async () =>
  looked
    ? looked
        .evaluate(() => {
          const doc = document.querySelector('iframe[title="Sign in frame"]')?.contentDocument;
          const form = doc?.querySelector('[data-node="form"]');
          const drawn = form ? [...form.querySelectorAll(':scope > [data-node]')].map((one) => one.dataset.node).join(' ') : 'no form';
          return `selected ${[...document.querySelectorAll('.edit-selected')].map((one) => one.dataset.selectedNode).join(',') || 'nothing'}, the keyboard on ${document.activeElement?.getAttribute('aria-label') ?? document.activeElement?.tagName}, the frame ${doc?.readyState ?? 'gone'} drawing the form as ${drawn}`;
        })
        .catch(() => 'the page unread')
    : 'no page yet';
/**
 * The screen's file once it is as `want` says: read, and read again each time the daemon says it changed. What bounds
 * the wait is a save that never comes, a minute after the last one did.
 */
const saved = async (want, what) => {
  for (;;) {
    const seen = heard;
    const text = await fileNow();
    if (want(text, JSON.parse(text))) return text;
    if (await changedAfter(seen, 60_000)) continue;
    const last = await fileNow();
    throw new Error(`expected the screen to be saved ${what}; no save of it came for a minute, and it is ${last.length} long, root's order ${order(JSON.parse(last), 'root')}, form's ${order(JSON.parse(last), 'form')}; the page has ${await pageSays()}`);
  }
};
const find = (node, id) => (node.id === id ? node : (node.children ?? []).map((child) => find(child, id)).find(Boolean));
const order = (screen, id) => (find(screen.root, id).children ?? []).map((child) => child.id).join(' ');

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
    return page;
  }
  const page = await signedIn({});
  looked = page;
  const board = page.getByRole('application', { name: 'Canvas' });
  // Opened on a busy machine, the frame may come well after the usual wait: waited for while the page still changes (`opening.mjs`).
  await whileChanging(page, page.locator('iframe[title="Sign in frame"]'), 'the sign-in screen drawn on the canvas');
  await page.waitForFunction(() => document.querySelector('iframe[title="Sign in frame"]')?.contentDocument?.querySelector('[data-node="forgot"]'));
  // The frame as large as the board shows it.
  await page.locator('[data-frame="sign-in"] [data-frame-label]').click();
  await page.keyboard.press('Shift+Digit2');

  /** Where a node of the sign-in screen is drawn on the page. */
  const drawnAt = async (node) => {
    // The frame is drawn again as its screen changes: what is measured is the frame once it has the node.
    await page.waitForFunction((node) => {
      const doc = document.querySelector('iframe[title="Sign in frame"]')?.contentDocument;
      return doc?.readyState === 'complete' && (doc.querySelector(`[data-instance="${node}"]`) || doc.querySelector(`[data-node="${node}"]`));
    }, node);
    return page.evaluate((node) => {
      const frame = document.querySelector('iframe[title="Sign in frame"]');
      const doc = frame.contentDocument;
      const element = doc.querySelector(`[data-instance="${node}"]`) ?? [...doc.querySelectorAll(`[data-node="${node}"]`)].find((one) => !one.closest('[data-instance]'));
      if (!element) return null;
      const outer = frame.getBoundingClientRect();
      const scale = outer.width / frame.offsetWidth;
      const inner = element.getBoundingClientRect();
      return { x: outer.x + inner.x * scale, y: outer.y + inner.y * scale, width: inner.width * scale, height: inner.height * scale, scale };
    }, node);
  };
  const middleOf = (box) => ({ x: box.x + box.width / 2, y: box.y + box.height / 2 });
  const selectedIs = async (node) => {
    await page.locator(`.edit-selected[data-selected-node="${node}"]`).waitFor();
    expect(`${node} alone selected`, (await page.locator('.edit-selected').count()) === 1);
  };
  const original = await fileNow();

  // A press selects the root's child under it; a double press goes inside; a hover says the name.
  const forgot = middleOf(await drawnAt('forgot'));
  await page.mouse.click(forgot.x, forgot.y);
  await selectedIs('forgot');
  await page.locator('.canvas-inspector h3', { hasText: 'Forgot' }).waitFor();
  const intro = middleOf(await drawnAt('heading'));
  await page.mouse.move(intro.x, intro.y);
  await page.locator('.edit-hover .edit-name', { hasText: 'Intro' }).waitFor();
  const email = middleOf(await drawnAt('email'));
  await page.mouse.click(email.x, email.y);
  await selectedIs('form');
  await page.mouse.dblclick(email.x, email.y);
  await selectedIs('email');

  // Dragged among its siblings in a flex parent: put where it was dropped, and undone and done again exactly.
  const lead = await drawnAt('forgot');
  const top = await drawnAt('intro');
  await page.mouse.move(lead.x + 20, lead.y + lead.height / 2);
  await page.mouse.down();
  await page.mouse.move(top.x + 20, top.y + 4, { steps: 10 });
  await page.locator('.edit-drop').waitFor();
  await page.mouse.up();
  const reordered = await saved((_, screen) => order(screen, 'root') === 'forgot intro form', 'with forgot first');
  await selectedIs('forgot');
  await page.keyboard.press('Control+KeyZ');
  await saved((text) => text === original, 'as it was, exactly, by undo');
  await page.keyboard.press('Control+Shift+KeyZ');
  await saved((text) => text === reordered, 'as it was moved, exactly, by redo');
  await page.keyboard.press('Control+KeyZ');
  await saved((text) => text === original, 'as it was again');

  // An arrow moves a node of a flex parent one place.
  const field = middleOf(await drawnAt('email'));
  await page.mouse.click(field.x, field.y);
  await selectedIs('form');
  await page.mouse.dblclick(field.x, field.y);
  await selectedIs('email');
  await board.focus();
  await page.keyboard.press('ArrowDown');
  await saved((_, screen) => order(screen, 'form') === 'password email submit', 'with the email after the password');
  await page.keyboard.press('ArrowUp');
  await saved((_, screen) => order(screen, 'form') === 'email password submit', 'with the email first again');
  // And down and back up again at once, as fast as keys are pressed: the second is pressed while the frame is drawn
  // again from the first, and moves the node as the file has it (card 677).
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowDown');
  await saved((_, screen) => order(screen, 'form') === 'password email submit', 'with the email after the password, pressed down, up and down at once');
  await page.keyboard.press('ArrowUp');
  await saved((_, screen) => order(screen, 'form') === 'email password submit', 'with the email first again after that');

  // A component of the library put in the form, and a picture put in the screen.
  await page.keyboard.press('Shift+Enter');
  await selectedIs('form');
  await page.locator('[data-insert-component="button"]').click();
  await saved((_, screen) => order(screen, 'form') === 'email password submit button', 'with a button put in the form');
  await page.waitForFunction(() => document.querySelector('iframe[title="Sign in frame"]')?.contentDocument?.querySelector('[data-instance="button"]'));
  await selectedIs('button');
  await board.focus();
  await page.keyboard.press('Shift+Enter');
  await page.keyboard.press('Shift+Enter');
  await selectedIs('root');
  await board.focus();
  await page.keyboard.press('Alt+KeyI');
  const put = await saved((_, screen) => order(screen, 'root') === 'intro form forgot image', 'with a picture put in at the end');
  await selectedIs('image');
  // A new picture fills its parent (card 910, C10): made 120 pixels wide in the inspector first, to be resized.
  expect('a new picture filling its parent', find(JSON.parse(put).root, 'image').style.width === '100%');
  await page.locator('.inspect-field[data-property="width"] select').selectOption('fixed');
  await saved((_, screen) => find(screen.root, 'image').style.width === '120px', 'with the picture 120px wide');

  // Resized by its handle onto a sibling's right edge, with a guide while it is dragged; the drag keeps to the screen's pace.
  await page.waitForFunction(() => document.querySelector('iframe[title="Sign in frame"]')?.contentDocument?.querySelector('[data-node="image"]'));
  const picture = await drawnAt('image');
  const form = await drawnAt('form');
  const handle = await page.locator('.edit-selected [data-handle="e"]').boundingBox();
  const from = middleOf(handle);
  const aim = form.x + form.width - 3 * picture.scale;
  await page.mouse.move(from.x, from.y);
  /** The frames drawn while the handle is dragged to `x` in sixty steps: how many, the middle one and the slowest. */
  const dragged = async (x) => {
    await page.evaluate(() => {
      const seen = { gaps: [], last: performance.now(), going: true };
      window.__seen = seen;
      const tick = (now) => {
        seen.gaps.push(now - seen.last);
        seen.last = now;
        if (seen.going) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    });
    await page.mouse.move(x, from.y, { steps: 60 });
    return page.evaluate(() => {
      const seen = window.__seen;
      seen.going = false;
      const gaps = seen.gaps.slice(1).sort((a, b) => a - b);
      return { frames: gaps.length, middle: Math.round(gaps[Math.floor(gaps.length / 2)] ?? 0), slowest: Math.round(gaps.at(-1) ?? 0) };
    });
  };
  const paced = (cost) => cost.middle <= 25 && cost.slowest <= 150;
  // A frame is slow as often because the machine is busy with something else as because of the drag: a drag that
  // misses the pace is dragged back and measured again, up to three times, and the best of them is held to it. One
  // that is slow by itself misses it every time.
  await page.mouse.down();
  const costs = [await dragged(aim)];
  while (!paced(costs.at(-1)) && costs.length < 3) {
    await page.mouse.move(from.x, from.y, { steps: 10 });
    costs.push(await dragged(aim));
  }
  const cost = costs.find(paced) ?? costs.reduce((best, one) => (one.slowest < best.slowest ? one : best));
  expect('a guide drawn where the edges meet', (await page.locator('.edit-guide').count()) > 0);
  await page.screenshot({ path: join(out, `designedit-resize-${scheme}.png`) });
  await page.mouse.up();
  console.log(`a picture resized across 60 steps: ${costs.map((one) => `${one.frames} frames, the middle one ${one.middle} ms, the slowest ${one.slowest} ms`).join('; then ')}`);
  expect(`the resize to keep to the screen's pace, its middle frame ${cost.middle} ms (at most 25) and its slowest ${cost.slowest} ms (at most 150)`, cost.middle <= 25 && cost.slowest <= 150);
  const widthIn = Math.round(form.width / picture.scale);
  const resized = await saved((_, screen) => find(screen.root, 'image').style.width !== '120px', 'with the picture wider');
  const width = find(JSON.parse(resized).root, 'image').style.width;
  // Onto the form's right edge, which is where its parent's room ends: that is Fill (card 910, C10); else its pixels.
  const inner = await page.evaluate(() => {
    const doc = document.querySelector('iframe[title="Sign in frame"]').contentDocument;
    const root = doc.querySelector('[data-node="root"]');
    const style = getComputedStyle(root);
    return root.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
  });
  expect(`the picture's right edge brought onto the form's (${width} for ${widthIn}px of ${inner})`, width === '100%' ? near(widthIn, inner, 2) : near(parseInt(width, 10), widthIn, 1));

  // Written in place.
  const lost = middleOf(await drawnAt('forgot'));
  await page.mouse.click(lost.x, lost.y);
  await selectedIs('forgot');
  await board.focus();
  await page.keyboard.press('Enter');
  const writing = page.getByRole('textbox', { name: 'The text, written in place' });
  await writing.waitFor();
  await writing.fill('Lost it?');
  await writing.press('Enter');
  await saved((_, screen) => find(screen.root, 'forgot').props.text === 'Lost it?', 'with the new words');
  await page.waitForFunction(() => document.querySelector('iframe[title="Sign in frame"]')?.contentDocument?.querySelector('[data-node="forgot"]')?.textContent === 'Lost it?');

  // A colour from a token; a value that does not fit refused in its sentence, and nothing written.
  const before = await fileNow();
  const inspector = page.getByRole('region', { name: 'Inspector' });
  await inspector.getByLabel('Text colour', { exact: true }).fill('{color.danger}');
  await inspector.getByLabel('Text colour', { exact: true }).press('Enter');
  const coloured = await saved((_, screen) => find(screen.root, 'forgot').style.color === '{color.danger}', 'with the colour of the token');
  await page.waitForFunction(() => {
    const doc = document.querySelector('iframe[title="Sign in frame"]')?.contentDocument;
    return doc && getComputedStyle(doc.querySelector('[data-node="forgot"]')).color === 'rgb(220, 38, 38)';
  });
  await inspector.getByLabel('Padding', { exact: true }).fill('{color.accent}');
  await inspector.getByLabel('Padding', { exact: true }).press('Enter');
  const refusal = inspector.locator('[data-property="padding"] .inspect-wrong');
  await refusal.waitFor({ timeout: 5000 }).catch(async (error) => {
    throw new Error(`${error.message}\n${await inspector.locator('[data-property="padding"]').innerHTML()}\nforgot: ${JSON.stringify(find(JSON.parse(await fileNow()).root, 'forgot'))}\ninspector says: ${await inspector.locator('.inspect-wrong').allTextContents()}`);
  });
  const sentence = (await refusal.textContent()).trim();
  expect(`the refusal's sentence (${sentence})`, sentence === "`forgot`'s `padding` refers to `color.accent`, which is a `color`, where a `dimension` is wanted.");
  expect('nothing written for what was refused', (await fileNow()) === coloured);
  await page.screenshot({ path: join(out, `designedit-${scheme}.png`) });
  await board.focus();
  await page.keyboard.press('Control+KeyZ');
  await saved((text) => text === before, 'as it was before the colour, exactly');
  await page.keyboard.press('Control+KeyY');
  await saved((text) => text === coloured, 'with the colour again, exactly');

  // Changed by another program: drawn, and what is selected stays selected.
  await selectedIs('forgot');
  const theirs = JSON.parse(await fileNow());
  find(theirs.root, 'lead').props.text = 'Changed by an agent.';
  const file = join(out, 'designedit-screen.json');
  await writeFile(file, JSON.stringify(theirs, null, 2));
  await cli('file', 'write', 'shop', SCREEN, '--from', file);
  await page.waitForFunction(() => document.querySelector('iframe[title="Sign in frame"]')?.contentDocument?.querySelector('[data-node="lead"]')?.textContent === 'Changed by an agent.');
  await selectedIs('forgot');
  const kept = await page.locator('.edit-selected').boundingBox();
  const there = await drawnAt('forgot');
  expect('the selection drawn over where the node is now', near(kept.y, there.y) && near(kept.height, there.height));

  // At a phone's width, nothing over anything else or past the window, with a node selected.
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  await whileChanging(phone, phone.locator('iframe[title="Sign in frame"]'), 'the sign-in screen drawn on the canvas at a phone\'s width');
  await phone.getByRole('navigation', { name: 'Layers' }).locator('[data-node-layer="forgot"]').click();
  await phone.locator('.edit-selected[data-selected-node="forgot"]').waitFor();
  for (const at of [0, 600, 1200]) {
    await phone.locator('.design-page .design-scroll').evaluate((body, at) => body.scrollTo(0, at), at);
    const wrong = await pageCrowded(phone, '.design-page');
    expect(`nothing crowded at 390 wide, scrolled ${at} (${wrong.join('; ')})`, wrong.length === 0);
  }
  await phone.screenshot({ path: join(out, `designedit-phone-${scheme}.png`) });

  // A frame taken away asks whether its screen goes too; it does.
  await board.focus();
  await page.keyboard.press('Escape');
  await page.locator('[data-frame="sign-in"] [data-frame-label]').click();
  await board.focus();
  await page.keyboard.press('Delete');
  const asking = page.getByRole('dialog', { name: 'Take sign-in away' });
  await asking.getByRole('button', { name: 'Remove its screen too' }).click();
  await page.locator('[data-frame="sign-in"]').waitFor({ state: 'detached' });
  for (let tries = 0; ; tries += 1) {
    const gone = await cli('file', 'read', 'shop', SCREEN).then(() => false, () => true);
    if (gone) break;
    if (tries > 300) throw new Error('expected the screen taken away with its frame');
  }
  const canvas = JSON.parse((await cli('file', 'read', 'shop', 'design/canvas.json')).stdout);
  expect('no page placing the screen taken away', canvas.pages.every((one) => one.frames.every((frame) => frame.screen !== 'sign-in')));

  expect(`no errors on the page (${problems.join('; ')})`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
} finally {
  changes.kill('SIGTERM');
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`designedit: all good; pictures in ${out}`);
