// A workspace's graph (`views/graph.tsx`): its pages, documents, cards and
// records, and what links them, opened from the palette and from the Topics
// panel's head, drawn flat and in three dimensions.
//
//   DAEMON=../target/debug/factory node scripts/graph.mjs [out-dir]
//
// A factory with three pages (one links to another; a document links to it
// too), a document of the project's library linking to another, a card part
// of another and a card that fixes it, and two records of tables of their
// own, one naming the other. The graph is opened from the palette and each
// thing is drawn (counted from what the stage says) and named; a thing
// pressed opens the drawer with what links to it and what it links to, and
// a link there goes to that thing in the graph. By the keyboard alone an
// arrow goes to a thing linked to the one chosen, Enter opens its drawer,
// Escape closes it and then chooses nothing, and `/` filters. A page linked
// while the graph is open is drawn without the graph being asked again. In
// 3D, where the browser can draw it (WebGL in software, SwiftShader, its
// flags given here), the graph is drawn and a thing pressed; where it
// cannot, a sentence says so. It is drawn in the light, and at a phone's
// width, where a thing is pressed too. Nothing on the page throws.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { DRAWER_AT_REST } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'graph-data');
const home = join(out, 'graph-home');
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = async (...args) => (await run(binary, [...args, '--url', url], { cwd: repo, env })).stdout;

const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};
const frames = (page) => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
/** Waits, a frame at a time, for `ok` to be true in the page; says what was expected where it never is. */
async function until(page, what, ok, arg) {
  for (let n = 0; n < 600; n += 1) {
    if (await page.evaluate(ok, arg)) return;
    await frames(page);
  }
  throw new Error(`expected ${what}`);
}
const idIn = (said) => said.match(/@-topics-\d+/)?.[0] ?? null;

// Two tables of the shop's own, a part naming its supplier.
const SUPPLIES = `
var SUPPLIERS = { key: "suppliers", do: "collection.ensure", with: { name: "suppliers", fields: { title: { type: "text", required: true } } } };
var PARTS = { key: "parts", do: "collection.ensure", with: { name: "parts", fields: { title: { type: "text", required: true }, supplier: { type: "record", of: "suppliers" } } } };
var meta = {
  name: "supplies",
  does: ["collection.ensure"],
  holds: ["projects"],
  ends: ["done"],
  cases: [{ name: "the suppliers first", view: { about: {}, done: [] }, answer: { do: [SUPPLIERS] } }],
};
// One after the other: the parts name the suppliers, which are there first.
function next(view) {
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  var steps = [SUPPLIERS, PARTS];
  for (var at = 0; at < steps.length; at++) {
    var made = done[steps[at].key];
    if (!made || made.status === "in hand") return { do: steps.slice(0, at + 1) };
    if (made.status === "failed") return { do: steps.slice(0, at + 1).concat([{ key: "failed", do: "fail", with: { message: made.why } }]) };
  }
  return { end: "done" };
}
`;

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'shop');
  const tools = idIn(await cli('page', 'make', '--discussion', 'Tools', '--project', 'shop', '--body', 'What the workshop keeps.'));
  const workshop = idIn(await cli('page', 'make', '--discussion', 'Workshop', '--body', `We keep [the tools](topic:${tools}) by the door.`));
  const kilns = idIn(await cli('page', 'make', '--discussion', 'Kilns', '--body', 'Fired twice.'));
  expect(`three pages made, got ${tools} ${workshop} ${kilns}`, tools && workshop && kilns);
  await writeFile(join(data, 'projects', 'shop', 'docs', 'glazes.md'), `# Glazes\n\nFired in a kiln: see [the overview](overview.md) and [the tools](topic:${tools}).\n`);
  await cli('board', 'add', 'shop', 'Sell mugs');
  await cli('board', 'add', 'shop', 'Glaze the mugs', '--field', 'part_of=shop-1');
  await cli('board', 'add', 'shop', 'Fix the glaze', '--field', 'fixes=shop-2');
  const supplies = join(out, 'graph-supplies.js');
  await writeFile(supplies, SUPPLIES);
  await cli('blueprint', 'load', supplies);
  await cli('apply', 'supplies', '--project', 'shop');
  const supplier = (await cli('record', 'add', 'shop', 'suppliers', "title=Potters' Supply")).match(/shop-suppliers-\d+/)?.[0];
  await cli('record', 'add', 'shop', 'parts', 'title=Stoneware clay', `supplier=${supplier}`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    // WebGL drawn in software where there are no graphics to draw it with.
    args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist', ...(process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean)],
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const signedIn = async (viewport, scheme = 'dark', more = {}) => {
    const page = await (await browser.newContext({ viewport, colorScheme: scheme, ...more })).newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    // What three or WebGL says is wrong as it draws is a fault too.
    page.on('console', (said) => said.type() === 'error' && /THREE|WebGL|GL_/i.test(said.text()) && problems.push(said.text()));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    globalThis.lastPage = page;
    return page;
  };
  const stage = (page) => page.locator('.graph-stage');
  /** The graph drawn and still: how many things the stage says it holds. */
  const settled = async (page, what) => {
    await until(page, `${what}: the graph drawn and still`, () => {
      const stage = document.querySelector('.graph-stage');
      return stage && stage.dataset.nodes !== undefined && stage.dataset.settled === 'yes';
    });
    return Number(await stage(page).getAttribute('data-nodes'));
  };
  /** Presses the thing `id` where it is drawn, by where its name says it is. */
  const press = async (page, id) => {
    const name = page.locator(`.graph-name[data-node="${id}"]`);
    await until(page, `${id} named where it is drawn`, (id) => {
      const name = document.querySelector(`.graph-name[data-node="${id}"]`);
      return name && !name.hidden && name.dataset.cx !== undefined;
    }, id);
    const box = await stage(page).boundingBox();
    const [cx, cy] = [Number(await name.getAttribute('data-cx')), Number(await name.getAttribute('data-cy'))];
    await page.mouse.click(box.x + cx, box.y + cy);
  };
  const info = (page) => page.locator(`${DRAWER_AT_REST} .graph-info`);
  /** What the drawer lists under a heading, by the things' titles. */
  const listed = (page, heading) => info(page).getByRole('region', { name: heading }).locator('.graph-link-go .truncate').allInnerTexts();

  // ── Opened from the palette, drawn flat ────────────────────────────────
  const page = await signedIn({ width: 1280, height: 860 });
  await page.keyboard.press('Control+Shift+P');
  await page.locator('.commands-dialog').waitFor();
  await page.keyboard.type('graph of the workspace');
  await until(page, 'the graph command first', () => document.querySelector('.command-line[aria-selected="true"]')?.getAttribute('data-command') === 'graph.open');
  await page.keyboard.press('Enter');
  await stage(page).waitFor();
  const count = await settled(page, 'opened from the palette');
  const ids = await page.locator('.graph-name').evaluateAll((names) => names.map((one) => one.dataset.node));
  for (const id of [tools, workshop, kilns, 'shop-docs:glazes', 'shop-docs:overview', 'shop-1', 'shop-2', 'shop-3', supplier, 'shop-parts-1']) expect(`${id} drawn and named, among ${ids.join(', ')}`, ids.includes(id));
  expect(`every thing named in a small graph: ${count} drawn, ${ids.length} named`, count === ids.length && count >= 10);
  expect('the stage drawn flat', (await stage(page).getAttribute('data-drawn')) === 'flat' && Number(await stage(page).getAttribute('data-edges')) >= 6);
  const painted = await page.evaluate(() => {
    const canvas = document.querySelector('.graph-canvas');
    const pixels = canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height).data;
    let inked = 0;
    for (let i = 3; i < pixels.length; i += 16) inked += pixels[i] > 0 ? 1 : 0;
    return inked;
  });
  expect(`dots and lines drawn on the canvas (${painted} points inked)`, painted > 200);
  await page.screenshot({ path: `${out}/graph-1-flat-dark.png` });

  // ── A thing pressed: its drawer, its links, a link going to its thing ──
  await press(page, tools);
  await info(page).waitFor();
  expect('the drawer is of the page pressed', (await info(page).getAttribute('data-node')) === tools);
  expect('the drawer titled by it', (await page.locator(`${DRAWER_AT_REST} .drawer-head h2`).innerText()) === 'Tools');
  const linkedIn = await listed(page, 'Links in');
  expect(`what links to Tools listed: ${linkedIn}`, linkedIn.includes('Workshop') && linkedIn.includes('Glazes'));
  await until(page, 'its first lines and when it was edited', () => /What the workshop keeps/.test(document.querySelector('.graph-info .graph-summary')?.textContent ?? '') && Boolean(document.querySelector('.graph-info .graph-edited')));
  expect('where it lives said', /Page · .* · shop/i.test(await info(page).locator('.graph-lives').innerText()));
  expect('Open offered', (await info(page).getByRole('button', { name: 'Open', exact: true }).count()) === 1);
  await page.screenshot({ path: `${out}/graph-2-drawer-dark.png` });
  await info(page).locator(`.graph-link[data-node="${workshop}"] .graph-link-go`).click();
  await until(page, 'Workshop chosen in the graph and in the drawer', (id) => document.querySelector('.graph-stage')?.dataset.chosen === id && document.querySelector('.graph-info')?.dataset.node === id, workshop);
  expect('Workshop links out to Tools', (await listed(page, 'Links out')).includes('Tools'));
  // Its page, by the second button of a link.
  await info(page).getByRole('button', { name: 'Open Tools' }).click();
  await page.locator('.topic-post').first().waitFor();
  expect('the drawer put away as the page opened', (await page.locator('.drawer').count()) === 0);

  // ── Back to the graph, from the Topics panel's head; the keyboard alone ──
  const rail = page.locator('.rail').getByRole('button', { name: 'Pages', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await page.getByRole('navigation', { name: 'Pages', exact: true }).getByRole('button', { name: 'Graph', exact: true }).click();
  await settled(page, 'opened from the Topics panel');
  expect('as it was left: Workshop still chosen', (await stage(page).getAttribute('data-chosen')) === workshop);
  await stage(page).focus();
  await page.keyboard.press('Escape');
  await until(page, 'nothing chosen', () => document.querySelector('.graph-stage')?.dataset.chosen === undefined);
  await page.keyboard.press('ArrowRight');
  await until(page, 'a thing chosen by an arrow', () => document.querySelector('.graph-stage')?.dataset.chosen !== undefined);
  // From Workshop, linked to Tools alone: the arrow that way goes to Tools, past whatever else is nearer.
  const chooseByName = async (title, id) => {
    await page.keyboard.press('/');
    await page.keyboard.type(title);
    await page.keyboard.press('Enter');
    await page.locator('.graph-seek').fill('');
    await stage(page).focus();
    // And still: the filter cleared shows every thing again laid out anew (`graphstage.tsx`, a shape of its own), and an
    // arrow goes by where things are drawn, so one pressed while they still move goes by where they were then. Down and j
    // pressed each after the graph came back from a filter, one while it still moved, once went to two things (card 855).
    await until(page, `${title} chosen, every thing shown and still`, ([id, count]) => {
      const stage = document.querySelector('.graph-stage');
      return stage?.dataset.chosen === id && stage?.dataset.nodes === String(count) && stage?.dataset.settled === 'yes';
    }, [id, count]);
  };
  const went = [];
  for (const key of ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown']) {
    await chooseByName('Workshop', workshop);
    await page.keyboard.press(key);
    await frames(page);
    went.push(await stage(page).getAttribute('data-chosen'));
  }
  expect(`an arrow from Workshop goes to Tools, which it links to: went ${went.join(', ')}`, went.includes(tools));
  // j goes as Down does, each pressed from Workshop on one and the same layout. Every time the filter is cleared the
  // graph is laid out anew and comes to rest somewhere a little else (`graphstage.tsx`, a shape of its own), and an arrow
  // goes by where things are drawn: Down pressed after one clearing and j after another once went to two things, under
  // load (card 855). So Workshop is chosen again for j by pressing where it is drawn, which lays nothing out anew.
  await chooseByName('Workshop', workshop);
  await page.keyboard.press('ArrowDown');
  await until(page, 'Down gone from Workshop', (id) => {
    const chosen = document.querySelector('.graph-stage')?.dataset.chosen;
    return chosen !== undefined && chosen !== id;
  }, workshop);
  const down = await stage(page).getAttribute('data-chosen');
  const layout = await page.evaluate(() => document.querySelector('.graph-stage')?.dataset.settled);
  await press(page, workshop);
  await info(page).waitFor();
  await page.keyboard.press('Escape');
  await until(page, 'Workshop chosen again by a press, its drawer put away, the graph still', (id) => {
    const stage = document.querySelector('.graph-stage');
    return !document.querySelector('.drawer') && stage?.dataset.chosen === id && stage?.dataset.settled === 'yes';
  }, workshop);
  await stage(page).focus();
  await page.keyboard.press('j');
  await until(page, 'j gone from Workshop', (id) => {
    const chosen = document.querySelector('.graph-stage')?.dataset.chosen;
    return chosen !== undefined && chosen !== id;
  }, workshop);
  const j = await stage(page).getAttribute('data-chosen');
  expect(`j goes as Down does on the same layout (${layout}): Down went to ${down}, j to ${j}`, j === down);
  await page.keyboard.press('Enter');
  await info(page).waitFor();
  expect('Enter opens the drawer of the thing chosen', (await info(page).getAttribute('data-node')) === (await stage(page).getAttribute('data-chosen')));
  expect('the keyboard still on the graph', await page.evaluate(() => document.activeElement?.classList.contains('graph-stage')));
  await page.keyboard.press('Escape');
  await until(page, 'Escape closes the drawer and leaves the thing chosen', () => !document.querySelector('.drawer') && document.querySelector('.graph-stage')?.dataset.chosen !== undefined);
  await page.keyboard.press('/');
  expect('/ goes to the filter', await page.evaluate(() => document.activeElement?.classList.contains('graph-seek')));
  await page.keyboard.type('glaz');
  await until(page, 'the filter leaves what is called so', () => document.querySelector('.graph-stage')?.dataset.nodes === '3');
  await page.keyboard.press('Enter');
  await until(page, 'Enter in the filter goes to the graph at what it found', () => document.activeElement?.classList.contains('graph-stage') && /glaz/i.test(document.querySelector('.graph-status strong')?.textContent ?? ''));
  await page.locator('.graph-seek').fill('');
  await until(page, 'every thing again', (count) => document.querySelector('.graph-stage')?.dataset.nodes === String(count), count);

  // ── Followed: a page linked while it is open is drawn ──────────────────
  const asked = [];
  page.on('request', (request) => request.url().includes('/graph') && asked.push(request.url()));
  const more = idIn(await cli('page', 'make', '--discussion', 'Clay', '--body', `Dug near [the kilns](topic:${kilns}).`));
  await until(page, 'the new page drawn, as the daemon said it was made', (more) => Boolean(document.querySelector(`.graph-name[data-node="${more}"]`)), more);
  expect(`read again once or twice for it, not on a timer: ${asked.length}`, asked.length >= 1 && asked.length <= 3);

  // ── In three dimensions ────────────────────────────────────────────────
  const webgl = await page.evaluate(() => document.createElement('canvas').getContext('webgl2') !== null);
  await page.locator('.graph-head').getByRole('tab', { name: '3D' }).click();
  if (webgl) {
    await until(page, 'drawn in three dimensions, or why not', () => ['deep', 'unable'].includes(document.querySelector('.graph-stage')?.dataset.drawn));
    if ((await stage(page).getAttribute('data-drawn')) === 'unable') throw new Error(`3D not drawn though the browser has WebGL 2: ${await page.locator('.graph-unable').innerText()}`);
    await settled(page, 'in 3D');
    const lit = await page.evaluate(() => {
      const canvas = document.querySelector('.graph-canvas');
      const copy = Object.assign(document.createElement('canvas'), { width: canvas.width, height: canvas.height });
      const drawing = copy.getContext('2d');
      drawing.drawImage(canvas, 0, 0);
      const pixels = drawing.getImageData(0, 0, copy.width, copy.height).data;
      const ground = [pixels[0], pixels[1], pixels[2]];
      let other = 0;
      for (let i = 0; i < pixels.length; i += 16) other += Math.abs(pixels[i] - ground[0]) + Math.abs(pixels[i + 1] - ground[1]) + Math.abs(pixels[i + 2] - ground[2]) > 30 ? 1 : 0;
      return other;
    });
    expect(`spheres drawn in 3D (${lit} points not the ground); said: ${problems.join('; ')}`, lit > 50);
    await page.screenshot({ path: `${out}/graph-3-deep-dark.png` });
    await press(page, tools);
    await info(page).waitFor();
    expect('a thing pressed in 3D opens its drawer', (await info(page).getAttribute('data-node')) === tools);
    await page.screenshot({ path: `${out}/graph-4-deep-drawer-dark.png` });
    await page.keyboard.press('Escape');
  } else {
    console.log('This browser has no WebGL 2 here, even in software: the sentence said in its place is checked instead.');
    await page.locator('.graph-unable').waitFor();
    expect('the sentence says why', /cannot be drawn here/.test(await page.locator('.graph-unable').innerText()));
    await page.screenshot({ path: `${out}/graph-3-no-webgl.png` });
  }
  // The sentence where there is no WebGL, played whatever this browser has.
  await page.locator('.graph-head').getByRole('tab', { name: '2D' }).click();
  await until(page, 'flat again', () => document.querySelector('.graph-stage')?.dataset.drawn === 'flat');
  await page.addInitScript(() => {
    const was = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = function (kind, ...rest) {
      return kind === 'webgl2' ? null : was.call(this, kind, ...rest);
    };
  });
  await page.reload();
  await stage(page).waitFor();
  await page.locator('.graph-head').getByRole('tab', { name: '3D' }).click();
  await page.locator('.graph-unable').waitFor();
  expect('no WebGL said in a sentence', /3D cannot be drawn here/.test(await page.locator('.graph-unable').innerText()));
  await page.locator('.graph-unable').getByRole('button', { name: 'Show it flat' }).click();
  await settled(page, 'shown flat from the sentence');
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await page.context().close();

  // ── In the light, and at a phone's width ────────────────────────────────
  const light = await signedIn({ width: 1280, height: 860 }, 'light');
  await light.goto(`${url}/graph`);
  await settled(light, 'in the light');
  await press(light, workshop);
  await info(light).waitFor();
  await light.screenshot({ path: `${out}/graph-5-flat-light.png` });
  await light.context().close();
  for (const scheme of ['dark', 'light']) {
    const phone = await signedIn({ width: 390, height: 844 }, scheme, { isMobile: true, hasTouch: true });
    await phone.goto(`${url}/graph`);
    await settled(phone, `at a phone's width (${scheme})`);
    const fits = await phone.evaluate(() => {
      const width = document.documentElement.clientWidth;
      const stage = document.querySelector('.graph-stage').getBoundingClientRect();
      return document.documentElement.scrollWidth <= width + 1 && stage.left >= 0 && stage.right <= width + 1 && stage.height > 250;
    });
    expect(`the graph within a phone's width (${scheme})`, fits);
    await phone.screenshot({ path: `${out}/graph-6-phone-${scheme}.png` });
    const box = await stage(phone).boundingBox();
    const name = phone.locator(`.graph-name[data-node="${tools}"]`);
    await until(phone, 'Tools named on the phone', (id) => document.querySelector(`.graph-name[data-node="${id}"]`)?.dataset.cx !== undefined, tools);
    await phone.touchscreen.tap(box.x + Number(await name.getAttribute('data-cx')), box.y + Number(await name.getAttribute('data-cy')));
    await info(phone).waitFor();
    await phone.screenshot({ path: `${out}/graph-7-phone-drawer-${scheme}.png` });
    await phone.context().close();
  }
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (err) {
  failed = err;
  await globalThis.lastPage?.screenshot({ path: `${out}/graph-failed.png` }).catch(() => {});
} finally {
  daemon.kill();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('graph: opened from the palette and the Topics panel, every thing drawn and named, a thing pressed and its drawer, a link there followed, the keyboard alone, a page linked drawn as it was made, 3D (or why not), the light and a phone');
