// A page's cover, as Notion has one (`views/topiccover.tsx`): a wide
// picture across the top of a topic's page, which its icon overlaps.
//
//   DAEMON=../target/debug/factory node scripts/covers.mjs [out-dir]
//
// Ada, who owns the factory, has a project (Atlas) whose library holds a
// picture, and a page of it (Handbook) with an icon and an article long
// enough for Contents. Add cover is unseen above the title until the head
// is pointed at, and nothing moves as it shows. Pressed, it opens the
// picker at its Gallery; a gradient chosen is drawn across the page, as
// wide as it, 200 to 280px tall, the icon over its foot by the boxes and
// the title under both; the field holds it. Change cover, Upload: a
// picture from a file is attached to the page and drawn. Reposition: the
// picture dragged down shows more of its top, Save position keeps it, and
// after a reload it is drawn from where it was kept. Change cover,
// Library: the library's picture is offered as a tile, chosen and drawn.
// Remove takes the cover away and Add cover is there again; one given from
// a terminal shows with nothing read again. Written in, the page's top row
// stays in sight over the cover as it scrolls, and the Contents column stands under
// the cover, never over it. In the light, a picture pasted on Upload is
// the cover. At a phone's width the cover is lower, its buttons at its top
// out of the icon's way, nothing on the page lies over anything else and
// nothing scrolls sideways. Pictures in the dark and in the light. The
// environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { crc32, deflateSync } from 'node:zlib';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'covers-data');
const home = join(out, 'covers-home');

/** A PNG `width` by `height`, its top half `top` and its foot `foot` (each `[r, g, b]`), with a light line across its middle. */
function png(width, height, top, foot) {
  const row = width * 3 + 1;
  const raw = Buffer.alloc(row * height);
  for (let y = 0; y < height; y += 1) {
    const colour = Math.abs(y - height / 2) < height / 60 ? [240, 240, 230] : y < height / 2 ? top : foot;
    for (let x = 0; x < width; x += 1) raw.set(colour, y * row + 1 + x * 3);
  }
  const chunk = (kind, body) => {
    const length = Buffer.alloc(4);
    length.writeUInt32BE(body.length);
    const sum = Buffer.alloc(4);
    sum.writeUInt32BE(crc32(Buffer.concat([Buffer.from(kind), body])) >>> 0);
    return Buffer.concat([length, Buffer.from(kind), body, sum]);
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(width, 0);
  head.writeUInt32BE(height, 4);
  head.set([8, 2, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]);
}

const words = (seed, many = 60) => Array.from({ length: many }, (_, at) => `${seed.toLowerCase()}${at % 7 === 6 ? '.' : ''}`).join(' ');
const ARTICLE = ['# Opening', words('Opening'), '', '# Stock', words('Stock', 120), '', '# Closing', words('Closing', 120), '', '# Rolling back', words('Rolling', 160), '', 'The last paragraph of the handbook.', ''].join('\n');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const fieldsOf = async (id) => JSON.parse((await cli('record', 'show', id, '--json')).stdout).data;

/** Where the cover, the icon, the title, the cover's buttons and the page are, by their boxes: run in the page. */
function LAID() {
  const box = (one) => {
    if (!one) return null;
    const at = one.getBoundingClientRect();
    return { left: at.left, top: at.top, right: at.right, bottom: at.bottom, width: at.width, height: at.height };
  };
  const cover = document.querySelector('.topic-cover');
  const picture = cover?.querySelector('img.topic-cover-picture');
  const acts = cover?.querySelector('.topic-cover-acts');
  return {
    cover: box(cover),
    said: cover?.dataset.cover ?? null,
    drawn: picture ? picture.complete && picture.naturalWidth > 0 : null,
    at: picture ? getComputedStyle(picture).objectPosition : null,
    fit: picture ? getComputedStyle(picture).objectFit : null,
    acts: box(acts),
    actsShown: acts ? Number(getComputedStyle(acts).opacity) > 0 : false,
    icon: box(document.querySelector('.topic-icon-row .topic-icon')),
    title: box(document.querySelector('.topic-top .topic-page-title')),
    page: box(document.querySelector('.topic-page')),
    add: (() => {
      const add = document.querySelector('.topic-add-cover');
      return add ? Number(getComputedStyle(add).opacity) > 0 : null;
    })(),
  };
}

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Atlas');
  const docs = join(data, 'projects', 'atlas', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(join(docs, 'pictures'), { recursive: true });
  await writeFile(join(docs, 'chapter-one.md'), '# Chapter one\n\nThe coast, as it was drawn before the road.\n');
  await writeFile(join(docs, 'pictures', 'harbour.png'), png(1200, 900, [47, 133, 90], [43, 108, 176]));
  await cli('apply', 'std/docs', '--project', 'atlas');
  const handbook = JSON.parse((await cli('page', 'make', '--discussion', 'Handbook', '--project', 'atlas', '--body', ARTICLE, '--json')).stdout).id;
  await cli('page', 'icon', handbook, '📘');
  const upload = join(out, 'covers-sunset.png');
  await writeFile(upload, png(1600, 1200, [221, 107, 32], [85, 60, 154]));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const elsewhere = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const DESK = { viewport: { width: 1280, height: 860 } };
  const PHONE = { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 };
  const signedIn = async (how = DESK, scheme = 'dark') => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    page.on('request', (asked) => !asked.url().startsWith(url) && !/^(data|blob|about):/.test(asked.url()) && elsewhere.push(asked.url()));
    await page.addInitScript(`window.__laid = ${LAID.toString()}`);
    await page.goto(`${url}/topic/Handbook`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator(`.topic-page[data-topic="${handbook}"] .topic-top`).waitFor();
    return page;
  };
  const laidOf = (page) => page.evaluate(() => window.__laid());
  /** Waits until the page's boxes are as `holds` says (a function of them), and says what they were where they never are. */
  const until = async (page, holds, what, given = null) => {
    try {
      await page.waitForFunction(`(${holds.toString()})(window.__laid(), ${JSON.stringify(given)})`, null, { timeout: 10000 });
    } catch {
      throw new Error(`expected ${what}, got ${JSON.stringify(await laidOf(page))}`);
    }
    return laidOf(page);
  };
  // Read once the page shows it: the page reads the topic again before it says a change is kept.
  const field = async (holds, what) => {
    const now = await fieldsOf(handbook);
    expect(`the topic's fields to hold ${what}, got ${JSON.stringify(now)}`, holds(now));
    return now;
  };
  /** The cover's band as the page's width, of the height it is kept at; the icon over its foot; the title over both, in the top row. */
  const placed = (now, what, [low, high] = [200, 280]) => {
    expect(`the cover as wide as the page ${what}: ${JSON.stringify(now)}`, Math.abs(now.cover.width - now.page.width) <= 1 && Math.abs(now.cover.left - now.page.left) <= 1);
    expect(`the cover ${low}–${high}px tall ${what}, got ${now.cover.height}`, now.cover.height >= low && now.cover.height <= high);
    expect(`the icon over the cover's foot ${what}: ${JSON.stringify([now.cover, now.icon])}`, now.icon.top < now.cover.bottom && now.icon.bottom > now.cover.bottom && now.icon.top > now.cover.top);
    // The title is the end of the page's path, in the top row over the cover (card 848).
    expect(`the title in the top row, over the cover and the icon ${what}: ${JSON.stringify([now.title, now.cover])}`, now.title.bottom <= now.cover.top + 0.5 && now.title.bottom <= now.icon.top);
  };
  const laid = async (on, what) => {
    const wrong = await pageCrowded(on, '.topic-page');
    const sideways = await on.evaluate(() => [document.documentElement, document.querySelector('.topic-page')].map((one) => one.scrollWidth - one.clientWidth));
    expect(`nothing of the page over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
    expect(`nothing to scroll sideways ${what}, got ${sideways.join(', ')}px`, sideways.every((one) => one <= 0));
  };
  const picker = (page) => page.getByRole('dialog', { name: 'Cover', exact: true });
  const changeCover = async (page) => {
    await page.locator('.topic-cover').hover();
    await page.getByRole('button', { name: 'Change cover', exact: true }).click();
    await picker(page).waitFor();
  };

  // ── Add cover, and one of the gallery's ─────────────────────────────────
  const page = await signedIn();
  await page.mouse.move(1270, 850);
  let now = await until(page, (laid) => laid.add === false && laid.icon !== null, 'Add cover unseen where nothing points at the head');
  expect('no cover to begin with', now.cover === null);
  const titleAt = now.title.top;
  await page.locator('.topic-icon-row').hover();
  now = await until(page, (laid) => laid.add === true, 'Add cover shown as the head is pointed at');
  expect('nothing to move as Add cover shows', now.title.top === titleAt);
  await page.screenshot({ path: `${out}/covers-01-add.png` });
  await page.getByRole('button', { name: 'Add cover', exact: true }).click();
  await picker(page).waitFor();
  expect('the picker to open at its Gallery', (await picker(page).getByRole('tab', { name: 'Gallery' }).getAttribute('aria-selected')) === 'true');
  expect('Upload and Library beside it', (await picker(page).getByRole('tab').count()) === 3);
  expect('no Remove where there is no cover', (await picker(page).getByRole('button', { name: 'Remove' }).count()) === 0);
  await page.screenshot({ path: `${out}/covers-02-gallery.png` });
  await picker(page).getByRole('button', { name: 'Dusk', exact: true }).click();
  await picker(page).waitFor({ state: 'detached' });
  now = await until(page, (laid) => laid.said === 'gradient:dusk', 'the dusk gradient drawn across the page');
  placed(now, 'with a gradient');
  await field((data) => data.cover === 'gradient:dusk', 'gradient:dusk');
  expect('no Add cover once it has one', (await page.locator('.topic-add-cover').count()) === 0);
  await page.mouse.move(1270, 850);
  await page.screenshot({ path: `${out}/covers-03-dusk.png` });

  // ── Upload, from a file ─────────────────────────────────────────────────
  await changeCover(page);
  expect('the gradient marked as chosen', (await picker(page).locator('[data-cover="gradient:dusk"]').getAttribute('aria-pressed')) === 'true');
  await picker(page).getByRole('tab', { name: 'Upload' }).click();
  await picker(page).getByRole('button', { name: 'Upload a picture' }).waitFor();
  await picker(page).locator('input.coverpick-file').setInputFiles(upload);
  await picker(page).waitFor({ state: 'detached' });
  now = await until(page, (laid) => laid.said?.startsWith('attachment:ratt_') && laid.drawn === true, 'the picture uploaded drawn as the cover');
  placed(now, 'with a picture');
  expect(`the picture filling its band from its middle, got ${now.fit} ${now.at}`, now.fit === 'cover' && now.at === '50% 50%');
  const attached = (await cli('record', 'attachments', handbook)).stdout;
  expect(`the picture attached to the page, got ${attached}`, attached.includes('covers-sunset.png'));
  await page.mouse.move(1270, 850);
  await page.screenshot({ path: `${out}/covers-04-uploaded.png` });

  // ── Reposition ──────────────────────────────────────────────────────────
  await page.locator('.topic-cover').hover();
  now = await until(page, (laid) => laid.actsShown, "the cover's buttons shown where it is pointed at");
  await page.getByRole('button', { name: 'Reposition', exact: true }).click();
  await page.getByRole('button', { name: 'Save position', exact: true }).waitFor();
  await page.locator('.topic-cover-hint').waitFor();
  const middle = { x: (now.cover.left + now.cover.right) / 2, y: (now.cover.top + now.cover.bottom) / 2 };
  await page.mouse.move(middle.x, middle.y);
  await page.mouse.down();
  await page.mouse.move(middle.x, middle.y + 40, { steps: 4 });
  await page.mouse.move(middle.x, middle.y + 80, { steps: 4 });
  await page.mouse.up();
  now = await laidOf(page);
  const moved = Number(now.at.split(' ')[1].replace('%', ''));
  expect(`the picture dragged down to show more of its top, got ${now.at}`, moved < 50 && moved > 0);
  await page.screenshot({ path: `${out}/covers-05-repositioning.png` });
  await page.getByRole('button', { name: 'Save position', exact: true }).click();
  await page.getByRole('button', { name: 'Save position', exact: true }).waitFor({ state: 'detached' });
  const kept = await field((data) => typeof data.cover_position === 'number', 'a position');
  expect(`the position kept as it was dragged to, got ${kept.cover_position} for ${moved}`, Math.abs(kept.cover_position - moved) < 0.11);
  await page.reload();
  now = await until(page, (laid) => laid.drawn === true, 'the picture drawn again after a reload');
  expect(`the picture drawn from where it was kept after a reload, got ${now.at} for ${kept.cover_position}`, now.at === `50% ${kept.cover_position}%`);
  // Cancel leaves it where it was.
  await page.locator('.topic-cover').hover();
  await page.getByRole('button', { name: 'Reposition', exact: true }).click();
  await page.mouse.move(middle.x, middle.y);
  await page.mouse.down();
  await page.mouse.move(middle.x, middle.y - 120, { steps: 4 });
  await page.mouse.up();
  await page.getByRole('button', { name: 'Cancel', exact: true }).click();
  now = await until(page, (laid) => laid.actsShown !== null && !document.querySelector('.topic-cover.is-moving'), 'Reposition put away by Cancel');
  expect(`Cancel to leave the picture where it was kept, got ${now.at}`, now.at === `50% ${kept.cover_position}%`);

  // ── Library ─────────────────────────────────────────────────────────────
  await changeCover(page);
  await picker(page).getByRole('tab', { name: 'Library' }).click();
  const tile = picker(page).locator('[data-cover="library:docs/pictures/harbour.png"]');
  await tile.waitFor();
  expect('the library offering its picture alone, and no document', (await picker(page).locator('.coverpick-tile').count()) === 1);
  await page.waitForFunction(() => document.querySelector('.coverpick-tile img')?.naturalWidth > 0);
  await page.screenshot({ path: `${out}/covers-06-library.png` });
  await tile.click();
  await picker(page).waitFor({ state: 'detached' });
  now = await until(page, (laid) => laid.said === 'library:docs/pictures/harbour.png' && laid.drawn === true, "the library's picture drawn as the cover");
  expect(`a new picture shown from its middle, got ${now.at}`, now.at === '50% 50%');
  placed(now, "with the library's picture");
  await field((data) => data.cover === 'library:docs/pictures/harbour.png' && (data.cover_position ?? null) === null, "the library's picture, from its middle");

  // ── Remove, and one given from a terminal ───────────────────────────────
  await page.locator('.topic-cover').hover();
  await page.getByRole('button', { name: 'Remove', exact: true }).click();
  await page.locator('.topic-cover').waitFor({ state: 'detached' });
  await page.getByRole('button', { name: 'Add cover', exact: true }).waitFor({ state: 'attached' });
  await field((data) => !data.cover, 'no cover');
  now = await laidOf(page);
  expect('the icon under the top row its title is the end of, over nothing', now.icon.top >= now.title.bottom);
  await cli('page', 'cover', 'Handbook', 'sea');
  now = await until(page, (laid) => laid.said === 'gradient:sea', 'the sea gradient given from a terminal, with nothing read again');
  placed(now, 'given from a terminal');
  await laid(page, 'with a cover');

  // ── The top row held in sight over it, and the Contents under it ────────
  await page.mouse.move(1270, 850);
  now = await laidOf(page);
  const contents = await page.locator('nav.contents').boundingBox();
  expect(`the Contents column under the cover, never over it: ${JSON.stringify([contents, now.cover])}`, contents !== null && contents.y >= now.cover.bottom);
  // Written in place (live editing): the article taken into, its top row held in sight as the page scrolls.
  await page.locator('.topic-post [contenteditable="true"]').first().click();
  await page.waitForFunction(() => document.activeElement?.closest('.topic-post .ProseMirror') !== null);
  await page.evaluate(() => {
    for (let up = document.querySelector('.topic-post'); up; up = up.parentElement) if (up.scrollHeight > up.clientHeight + 1 && getComputedStyle(up).overflowY !== 'visible') up.scrollTop = 600;
  });
  // The Contents column keeps below the top row by the height the page says of it (`--top-row`), said once the
  // row is measured: what is checked is how it stands once that is said.
  await page.waitForFunction(() => {
    const head = document.querySelector('.topic-top').getBoundingClientRect();
    const contents = document.querySelector('nav.contents')?.getBoundingClientRect();
    return !contents || contents.top - head.bottom >= -1;
  }, null, { timeout: 5000 }).catch(() => {});
  const held = await page.evaluate(() => {
    const head = document.querySelector('.topic-top').getBoundingClientRect();
    const cover = document.querySelector('.topic-cover').getBoundingClientRect();
    const met = document.elementFromPoint(head.left + 20, head.top + head.height / 2);
    const contents = document.querySelector('nav.contents')?.getBoundingClientRect();
    return { head: head.top, coverBottom: cover.bottom, seen: Boolean(met?.closest('.topic-top')), contents: contents ? contents.top - head.bottom : null };
  });
  expect(`the top row held in sight with the cover scrolled away under it: ${JSON.stringify(held)}`, held.seen && held.coverBottom <= held.head + 1);
  expect(`the Contents column below the top row, got ${held.contents}`, held.contents === null || held.contents >= -1);
  await page.screenshot({ path: `${out}/covers-07-editing.png` });
  await page.keyboard.press('Escape');
  await page.mouse.click(1270, 850);

  // ── In the light: a picture pasted ──────────────────────────────────────
  const light = await signedIn(DESK, 'light');
  await until(light, (laid) => laid.said === 'gradient:sea', 'the sea gradient in the light');
  await light.mouse.move(1270, 850);
  await light.screenshot({ path: `${out}/covers-08-light-gallery.png` });
  await changeCover(light);
  await light.screenshot({ path: `${out}/covers-09-light-picker.png` });
  await picker(light).getByRole('tab', { name: 'Upload' }).click();
  await picker(light).getByRole('button', { name: 'Upload a picture' }).waitFor();
  await light.evaluate(async () => {
    const canvas = Object.assign(document.createElement('canvas'), { width: 960, height: 540 });
    const drawing = canvas.getContext('2d');
    drawing.fillStyle = '#2c7a7b';
    drawing.fillRect(0, 0, 960, 540);
    drawing.fillStyle = '#f6e05e';
    drawing.fillRect(80, 60, 300, 200);
    const blob = await new Promise((done) => canvas.toBlob(done, 'image/png'));
    const carried = new DataTransfer();
    carried.items.add(new File([blob], 'pasted.png', { type: 'image/png' }));
    document.activeElement.dispatchEvent(new ClipboardEvent('paste', { clipboardData: carried, bubbles: true, cancelable: true }));
  });
  await picker(light).waitFor({ state: 'detached' });
  now = await until(light, (laid) => laid.said?.startsWith('attachment:ratt_') && laid.drawn === true, 'the picture pasted drawn as the cover');
  placed(now, 'pasted, in the light');
  await light.mouse.move(1270, 850);
  await light.screenshot({ path: `${out}/covers-10-light-pasted.png` });
  await until(page, (laid, pasted) => laid.said === pasted && laid.drawn === true, 'the dark page following the pasted cover', now.said);
  await page.evaluate(() => {
    for (let up = document.querySelector('.topic-post'); up; up = up.parentElement) if (up.scrollTop > 0) up.scrollTop = 0;
  });
  await page.mouse.move(1270, 850);
  await page.screenshot({ path: `${out}/covers-11-dark-pasted.png` });

  // ── At a phone's width ──────────────────────────────────────────────────
  const phone = await signedIn(PHONE);
  now = await until(phone, (laid) => laid.drawn === true && laid.icon !== null, "the cover at a phone's width");
  placed(now, "at a phone's width", [120, 200]);
  expect('its buttons shown under a finger', now.actsShown);
  const apart = (one, other) => one.right <= other.left || other.right <= one.left || one.bottom <= other.top || other.bottom <= one.top;
  expect(`the cover's buttons out of the icon's way: ${JSON.stringify([now.acts, now.icon])}`, apart(now.acts, now.icon));
  expect(`the cover's buttons inside it: ${JSON.stringify([now.acts, now.cover])}`, now.acts.left >= now.cover.left && now.acts.right <= now.cover.right && now.acts.top >= now.cover.top && now.acts.bottom <= now.cover.bottom);
  await laid(phone, "at a phone's width");
  await phone.screenshot({ path: `${out}/covers-12-phone.png` });
  await phone.getByRole('button', { name: 'Change cover', exact: true }).tap();
  await picker(phone).waitFor();
  const box = await picker(phone).boundingBox();
  expect(`the picker wholly in the window: ${JSON.stringify(box)}`, box.x >= 0 && box.x + box.width <= 390 && box.y >= 0 && box.y + box.height <= 844);
  const inside = await pageCrowded(phone, '.coverpick');
  expect(`nothing in the picker over anything else: ${inside.join('; ')}`, inside.length === 0);
  await phone.screenshot({ path: `${out}/covers-13-phone-picker.png` });

  await browser.close();
  if (elsewhere.length) throw new Error(`asked for something elsewhere: ${elsewhere.join(', ')}`);
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
