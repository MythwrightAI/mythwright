// The design inspector's border on one side (card 812), by what the page
// shows and by the screen's file: the Border part's marks All, Top, Right,
// Bottom and Left in one row inside the inspector, nothing crowding
// anything; Bottom chosen, its width, style and colour set and written as
// the bottom's own longhands, and refused in its sentence where a colour
// is not one; the node drawn on the canvas with a border at its bottom
// and at no other side (its computed style); the bottom marked as saying
// something and the top not; independent corners (card 818) beside the
// Radius at the end of its row, pressed to four corners two by two, each
// as tall as every field, nothing crowded; one corner set and the toggle
// pressed again taking every corner's own radius away in one edit; the
// top left set alone, written as its own longhand and drawn at that corner
// alone (computed style); a side said in CSS's shorthand by another
// program shown in its fields; and the site published with the bottom's
// border and the top left corner in its page's style, drawn there too.
// Pictures of the Border part in the scheme it runs in.
//
//   DAEMON=../target/debug/factory node scripts/designborder.mjs [out-dir]
//
// Shop is given the design library that ships (`design init`), whose
// canvas has the sign-in screen on it. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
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
const data = join(out, 'designborder-data');
const home = join(out, 'designborder-home');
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
const put = async (path, value) => {
  const file = join(out, `designborder-${path.replaceAll('/', '-')}`);
  await writeFile(file, `${JSON.stringify(value, null, 2)}\n`);
  await cli('file', 'write', 'shop', path, '--from', file);
};
// Each change of the screen's file as the daemon says it (`project.file.changed`): a save is waited for by its own word.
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
    if (JSON.parse(line).data?.path === SCREEN) {
      heard += 1;
      woken();
    }
  }
});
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
const find = (node, id) => (node.id === id ? node : (node.children ?? []).map((child) => find(child, id)).find(Boolean));
/** The screen's file once it is as `want` says; what bounds the wait is a save that never comes, a minute after the last one did. */
const saved = async (want, what) => {
  for (;;) {
    const seen = heard;
    const text = await fileNow();
    if (want(JSON.parse(text))) return text;
    if (await changedAfter(seen, 60_000)) continue;
    throw new Error(`expected the screen to be saved ${what}; no save of it came for a minute, and the form says ${JSON.stringify(find(JSON.parse(await fileNow()).root, 'form').style)}`);
  }
};
async function under(dir, ending) {
  for (const entry of await readdir(dir, { withFileTypes: true }).catch(() => [])) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) {
      const found = await under(path, ending);
      if (found) return found;
    } else if (path.endsWith(ending)) return path;
  }
  return null;
}
/** The danger colour as either scheme draws it. */
const DANGER = ['rgb(220, 38, 38)', 'rgb(248, 113, 113)'];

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
  const context = await browser.newContext({ viewport: { width: 1440, height: 960 }, colorScheme: scheme, deviceScaleFactor: 2 });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });
  await page.goto(`${url}/shop/design`);
  await page.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
  // Opened on a busy machine, the frame may come well after the usual wait: waited for while the page still changes.
  await whileChanging(page, page.locator('iframe[title="Sign in frame"]'), 'the sign-in screen drawn on the canvas');
  await page.waitForFunction(() => document.querySelector('iframe[title="Sign in frame"]')?.contentDocument?.querySelector('[data-node="form"]'));
  await page.locator('[data-frame="sign-in"] [data-frame-label]').click();
  await page.keyboard.press('Shift+Digit2');

  /** The form's computed border on each side, as the canvas draws it. */
  const drawnBorder = () =>
    page.evaluate(() => {
      const doc = document.querySelector('iframe[title="Sign in frame"]')?.contentDocument;
      const form = doc ? [...doc.querySelectorAll('[data-node="form"]')].find((one) => !one.closest('[data-instance]')) : null;
      if (!form) return null;
      const style = getComputedStyle(form);
      return Object.fromEntries(['top', 'right', 'bottom', 'left'].map((side) => [side, `${style.getPropertyValue(`border-${side}-width`)} ${style.getPropertyValue(`border-${side}-style`)} ${style.getPropertyValue(`border-${side}-color`)}`]));
    });
  const pressAt = async (node) => {
    const box = await page.evaluate((node) => {
      const frame = document.querySelector('iframe[title="Sign in frame"]');
      const element = [...frame.contentDocument.querySelectorAll(`[data-node="${node}"]`)].find((one) => !one.closest('[data-instance]')) ?? frame.contentDocument.querySelector(`[data-instance="${node}"]`);
      const outer = frame.getBoundingClientRect();
      const scale = outer.width / frame.offsetWidth;
      const inner = element.getBoundingClientRect();
      return { x: outer.x + (inner.x + inner.width / 2) * scale, y: outer.y + (inner.y + inner.height / 2) * scale };
    }, node);
    await page.mouse.click(box.x, box.y);
  };

  // A press on the e-mail field selects the form round it.
  await pressAt('email');
  await page.locator('.edit-selected[data-selected-node="form"]').waitFor();
  const inspector = page.getByRole('region', { name: 'Inspector' });
  const sides = inspector.getByRole('radiogroup', { name: 'Border sides' });
  await sides.waitFor();

  // The five marks in one row, inside the inspector, each large enough to press, All chosen first.
  const marks = await sides.getByRole('radio').evaluateAll((all) => all.map((one) => ({ name: one.getAttribute('aria-label'), checked: one.getAttribute('aria-checked'), ...one.getBoundingClientRect().toJSON() })));
  const panel = await page.locator('.canvas-side').boundingBox();
  expect(`the marks All, Top, Right, Bottom and Left (${marks.map((one) => one.name).join(', ')})`, marks.map((one) => one.name).join() === 'All sides,Top,Right,Bottom,Left');
  expect('All chosen first', marks[0].checked === 'true' && marks.slice(1).every((one) => one.checked === 'false'));
  expect('the marks in one row', marks.every((one) => Math.abs(one.top - marks[0].top) < 1));
  expect('each mark large enough to press', marks.every((one) => one.width >= 18 && one.height >= 18));
  expect('the marks inside the inspector', marks.every((one) => one.left >= panel.x && one.right <= panel.x + panel.width));
  const title = await inspector.locator('.inspect-border h4').boundingBox();
  expect('the marks on the Border title’s line, after it', marks.every((one) => one.left > title.x + title.width && one.top < title.y + title.height && one.bottom > title.y));
  expect(`nothing drawn at the form's sides before (${JSON.stringify(await drawnBorder())})`, Object.values(await drawnBorder()).every((one) => one.startsWith('0px')));

  // Bottom chosen by the arrows from All: its fields are the bottom's own.
  await sides.getByRole('radio', { name: 'All sides' }).focus();
  for (let i = 0; i < 3; i += 1) await page.keyboard.press('ArrowRight');
  await sides.getByRole('radio', { name: 'Bottom', checked: true }).waitFor();
  expect('the keyboard on the bottom mark', await page.evaluate(() => document.activeElement?.getAttribute('aria-label') === 'Bottom'));
  const width = inspector.getByLabel('Bottom border width', { exact: true });
  await width.fill('2');
  await width.press('Enter');
  await saved((screen) => find(screen.root, 'form').style['border-bottom-width'] === 2, 'with the bottom border two pixels wide');
  await inspector.getByLabel('Bottom border style', { exact: true }).selectOption('solid');
  await saved((screen) => find(screen.root, 'form').style['border-bottom-style'] === 'solid', 'with the bottom border solid');
  const colour = inspector.getByLabel('Bottom border colour', { exact: true });
  await colour.fill('{space.2}');
  await colour.press('Enter');
  const refusal = inspector.locator('[data-property="border-bottom-color"] .inspect-wrong');
  await refusal.waitFor();
  const sentence = (await refusal.textContent()).trim();
  expect(`the refusal's sentence (${sentence})`, sentence === "`form`'s `border-bottom-color` refers to `space.2`, which is a `dimension`, where a `color` is wanted.");
  await colour.fill('{color.danger}');
  await colour.press('Enter');
  let text = await saved((screen) => find(screen.root, 'form').style['border-bottom-color'] === '{color.danger}', 'with the bottom border the danger colour');
  const style = find(JSON.parse(text).root, 'form').style;
  expect(`only the bottom's own longhands written (${JSON.stringify(style)})`, Object.keys(style).filter((one) => one.startsWith('border')).sort().join() === 'border-bottom-color,border-bottom-style,border-bottom-width');

  // Independent corners, as Figma's: beside the Radius, at the end of its row; pressed, the four corners two by two.
  /** The form's computed radius at each corner, as the canvas draws it. */
  const drawnCorners = () =>
    page.evaluate(() => {
      const doc = document.querySelector('iframe[title="Sign in frame"]')?.contentDocument;
      const form = doc ? [...doc.querySelectorAll('[data-node="form"]')].find((one) => !one.closest('[data-instance]')) : null;
      const style = form && getComputedStyle(form);
      return style && { 'top-left': style.borderTopLeftRadius, 'top-right': style.borderTopRightRadius, 'bottom-right': style.borderBottomRightRadius, 'bottom-left': style.borderBottomLeftRadius };
    });
  const cornersOf = (screen) => Object.keys(find(screen.root, 'form').style).filter((one) => /^border-(top|bottom)-(left|right)-radius$/.test(one));
  const roundedBefore = await drawnCorners();
  const toggle = inspector.getByRole('button', { name: 'Independent corners', exact: true });
  expect('independent corners not pressed where no corner says anything', (await toggle.getAttribute('aria-pressed')) === 'false');
  const radiusBox = await inspector.locator('[data-property="border-radius"]').boundingBox();
  const toggleBox = await toggle.boundingBox();
  expect(`the toggle at the end of the Radius's row (${JSON.stringify([radiusBox, toggleBox])})`, toggleBox.x >= radiusBox.x + radiusBox.width - 1 && toggleBox.y >= radiusBox.y - 1 && toggleBox.y + toggleBox.height <= radiusBox.y + radiusBox.height + 1 && toggleBox.x + toggleBox.width <= panel.x + panel.width);
  await toggle.click();
  const group = inspector.getByRole('group', { name: 'Corner radii' });
  await group.waitFor();
  const NAMES = ['Top left corner radius', 'Top right corner radius', 'Bottom left corner radius', 'Bottom right corner radius'];
  const boxes = [];
  for (const name of NAMES) boxes.push(await inspector.getByLabel(name, { exact: true }).boundingBox());
  const widthBox = await inspector.getByLabel('Corner radius', { exact: true }).boundingBox();
  expect(`the four corners two by two, each as tall as every field (${JSON.stringify([boxes, widthBox])})`, Math.abs(boxes[0].y - boxes[1].y) < 1 && Math.abs(boxes[2].y - boxes[3].y) < 1 && boxes[2].y > boxes[0].y + boxes[0].height - 1 && Math.abs(boxes[0].x - boxes[2].x) < 1 && boxes[1].x > boxes[0].x + boxes[0].width && boxes.every((one) => Math.abs(one.height - widthBox.height) < 1 && one.width >= 40));
  const crowdedCorners = await pageCrowded(page, '.canvas-side');
  expect(`nothing in the inspector over anything else with the corners shown (${crowdedCorners.join('; ')})`, crowdedCorners.length === 0);
  await inspector.locator('.inspect-border').screenshot({ path: join(out, `designborder-corners-${scheme}.png`) });
  // A corner set and the toggle pressed again: every corner is the Radius's again, in one edit.
  const topRight = inspector.getByLabel('Top right corner radius', { exact: true });
  await topRight.fill('6');
  await topRight.press('Enter');
  await saved((screen) => find(screen.root, 'form').style['border-top-right-radius'] === 6, 'with the top right corner six pixels round');
  await toggle.click();
  await saved((screen) => cornersOf(screen).length === 0, 'with no corner of its own');
  await group.waitFor({ state: 'detached' });
  // The top left alone, drawn there and nowhere else.
  await toggle.click();
  const topLeft = inspector.getByLabel('Top left corner radius', { exact: true });
  await topLeft.fill('12');
  await topLeft.press('Enter');
  text = await saved((screen) => find(screen.root, 'form').style['border-top-left-radius'] === 12, 'with the top left corner twelve pixels round');
  expect(`the top left's own longhand alone written (${text})`, cornersOf(JSON.parse(text)).join() === 'border-top-left-radius');
  await page.waitForFunction(() => {
    const doc = document.querySelector('iframe[title="Sign in frame"]')?.contentDocument;
    const form = doc && [...doc.querySelectorAll('[data-node="form"]')].find((one) => !one.closest('[data-instance]'));
    return form && getComputedStyle(form).borderTopLeftRadius === '12px';
  });
  const rounded = await drawnCorners();
  expect(`the top left drawn twelve pixels round and the rest as before (${JSON.stringify([roundedBefore, rounded])})`, rounded['top-left'] === '12px' && ['top-right', 'bottom-right', 'bottom-left'].every((corner) => rounded[corner] === roundedBefore[corner]));
  expect('the toggle pressed where a corner says something', (await toggle.getAttribute('aria-pressed')) === 'true');

  // Drawn on the canvas at the bottom alone.
  await page.waitForFunction((danger) => {
    const doc = document.querySelector('iframe[title="Sign in frame"]')?.contentDocument;
    const form = doc && [...doc.querySelectorAll('[data-node="form"]')].find((one) => !one.closest('[data-instance]'));
    const style = form && getComputedStyle(form);
    return style && style.borderBottomWidth === '2px' && style.borderBottomStyle === 'solid' && danger.includes(style.borderBottomColor);
  }, DANGER);
  const drawn = await drawnBorder();
  expect(`a border drawn at the bottom alone (${JSON.stringify(drawn)})`, drawn.bottom.startsWith('2px solid') && ['top', 'right', 'left'].every((side) => drawn[side].startsWith('0px none')));
  await sides.getByRole('radio', { name: 'Bottom' }).and(page.locator('[data-said="true"]')).waitFor();
  expect('the top not marked as saying anything', (await sides.getByRole('radio', { name: 'Top' }).getAttribute('data-said')) === null);
  const crowded = await pageCrowded(page, '.canvas-side');
  expect(`nothing in the inspector over anything else (${crowded.join('; ')})`, crowded.length === 0);
  // The colour's words start right of its swatch, not under it.
  const swatched = await inspector.locator('[data-property="border-bottom-color"]').evaluate((field) => {
    const input = field.querySelector('input').getBoundingClientRect();
    const swatch = field.querySelector('.inspect-swatch').getBoundingClientRect();
    return { textFrom: input.left + Number.parseFloat(getComputedStyle(field.querySelector('input')).paddingLeft), swatchTo: swatch.right };
  });
  expect(`the colour's words right of its swatch (${JSON.stringify(swatched)})`, swatched.textFrom >= swatched.swatchTo);
  // Pictured with the keyboard on the side chosen, not in a field.
  await sides.getByRole('radio', { name: 'Bottom' }).focus();
  await inspector.locator('.inspect-border').screenshot({ path: join(out, `designborder-${scheme}.png`) });

  // A side said in CSS's shorthand, as another program writes it, is shown in the side's fields.
  const written = JSON.parse(text);
  const form = find(written.root, 'form');
  for (const one of ['border-bottom-width', 'border-bottom-style', 'border-bottom-color']) delete form.style[one];
  form.style['border-top'] = '1px dashed {color.accent}';
  await put(SCREEN, written);
  await sides.getByRole('radio', { name: 'Top' }).click();
  await page.waitForFunction(() => document.querySelector('[aria-label="Top border style"]')?.value === 'dashed');
  expect('the top width shown from its shorthand', (await inspector.getByLabel('Top border width', { exact: true }).inputValue()) === '1px');
  expect('the top colour shown from its shorthand', (await inspector.getByLabel('Top border colour', { exact: true }).inputValue()) === '{color.accent}');
  await page.waitForFunction(() => {
    const doc = document.querySelector('iframe[title="Sign in frame"]')?.contentDocument;
    const form = doc && [...doc.querySelectorAll('[data-node="form"]')].find((one) => !one.closest('[data-instance]'));
    return form && getComputedStyle(form).borderTopStyle === 'dashed' && getComputedStyle(form).borderBottomStyle === 'none';
  });
  // Said again at the bottom, by hand, for what is published.
  delete form.style['border-top'];
  form.style['border-bottom-width'] = 2;
  form.style['border-bottom-style'] = 'solid';
  form.style['border-bottom-color'] = '{color.danger}';
  await put(SCREEN, written);

  // Published: the bottom's border in the page's style, drawn there too.
  await put('design/site.json', { title: 'Shop', pages: [{ route: '/', screen: 'sign-in', title: 'Sign in' }] });
  await cli('design', 'publish', 'shop');
  const index = (await cli('file', 'read', 'shop', 'site/index.html')).stdout;
  expect(`the published page's style says the bottom's border (${index.match(/<style>[\s\S]*?<\/style>/)?.[0]})`, /border-bottom-color: var\(--color-danger\); border-bottom-style: solid; border-bottom-width: 2px;/.test(index));
  expect(`the published page's style says the top left corner (${index.match(/<style>[\s\S]*?<\/style>/)?.[0]})`, /border-top-left-radius: 12px;/.test(index));
  const published = (await under(data, join('shop', 'site', 'index.html'))) ?? (await under(home, join('shop', 'site', 'index.html')));
  expect('the published index.html is in the project', published !== null);
  const opened = await browser.newPage({ colorScheme: scheme });
  await opened.goto(pathToFileURL(published).href);
  const there = await opened.evaluate(() => {
    const style = getComputedStyle(document.querySelector('[data-node="form"]'));
    return { bottom: `${style.borderBottomWidth} ${style.borderBottomStyle} ${style.borderBottomColor}`, top: style.borderTopWidth, corner: style.borderTopLeftRadius };
  });
  expect(`the published form drawn with the top left corner twelve pixels round (${JSON.stringify(there)})`, there.corner === '12px');
  expect(`the published form drawn with the bottom's border alone (${JSON.stringify(there)})`, there.bottom.startsWith('2px solid') && DANGER.some((one) => there.bottom.endsWith(one)) && there.top === '0px');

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
console.log(`designborder: all good; pictures in ${out}`);
