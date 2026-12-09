// Pictures and files brought into a library: pasted into a document,
// dropped on a folder, opened as themselves and seen as a gallery.
//
//   DAEMON=../target/debug/factory node scripts/brought.mjs [out-dir]
//
// Ada writes a chapter, written in place, and pastes two
// pictures into it at once: each is kept in the folder beside the
// document (`chapter-one/`), written in the text where the caret was as
// `![](chapter-one/<name>)`, drawn there, and saved by itself as that text. Pasted
// into the document's Source, a third is written as its Markdown line. In
// the library, the folder beside the chapter is listed with its pictures;
// two files dropped on it are put in it, a large one saying how far it has
// come while it goes, and one past the most the daemon takes is refused
// before it is sent. A picture opens as itself, fitted, with 100% and the
// pictures of its folder a step away (Next, and the arrow key). The
// folder's Gallery shows each picture large, each opening over the page
// and stepped through; the chapter's Pictures shows those it uses.
// Nothing is fetched from anywhere but the daemon, and nothing on the
// page throws.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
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
const data = join(out, 'brought-data');
const home = join(out, 'brought-home');
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let shown = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Atlas');
  const docs = join(data, 'projects', 'atlas', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'chapter-one.md'), '# Chapter one\n\nThe coast, as it was drawn before the road.\n');
  await cli('apply', 'std/docs', '--project', 'atlas');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  const page = await context.newPage();
  shown = page;
  const problems = [];
  const elsewhere = [];
  page.on('pageerror', (err) => problems.push(err.message));
  page.on('request', (asked) => !asked.url().startsWith(url) && !/^(data|blob|about):/.test(asked.url()) && elsewhere.push(asked.url()));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });

  /**
   * Files made in the page, each a picture drawn on a canvas in a colour
   * of its own (`fill`), of a kind (`type`), or `bytes` long of nothing,
   * put on a DataTransfer that is kept on the page as `window[key]`.
   */
  const carried = (key, files) =>
    page.evaluate(
      async ({ key, files }) => {
        const transfer = new DataTransfer();
        for (const { name, type, fill, bytes, width = 640, height = 400 } of files) {
          let blob;
          if (bytes) blob = new Blob([new Uint8Array(bytes)], { type });
          else {
            const canvas = Object.assign(document.createElement('canvas'), { width, height });
            const drawing = canvas.getContext('2d');
            drawing.fillStyle = fill;
            drawing.fillRect(0, 0, width, height);
            drawing.fillStyle = '#f6e05e';
            drawing.fillRect(width / 8, height / 8, width / 3, height / 3);
            blob = await new Promise((done) => canvas.toBlob(done, type));
          }
          transfer.items.add(new File([blob], name, { type }));
        }
        window[key] = transfer;
      },
      { key, files },
    );
  /** Pastes what `carried` put on the page as `key` into what has the keyboard. */
  const paste = (key) =>
    page.evaluate((key) => document.activeElement.dispatchEvent(new ClipboardEvent('paste', { clipboardData: window[key], bubbles: true, cancelable: true })), key);
  /** Drags what `carried` put on the page as `key` over `target` and lets it go there, as a file from elsewhere is. */
  const drop = (target, key) =>
    target.evaluate((element, key) => {
      const box = element.getBoundingClientRect();
      const at = { bubbles: true, cancelable: true, clientX: box.left + 20, clientY: box.top + 10, dataTransfer: window[key] };
      element.dispatchEvent(new DragEvent('dragenter', at));
      element.dispatchEvent(new DragEvent('dragover', at));
      element.dispatchEvent(new DragEvent('drop', at));
    }, key);
  /** Waits for `count` pictures under `selector`, each brought into view (they are fetched only as they come into it) and drawn. */
  const allDrawn = async (selector, count) => {
    await page.waitForFunction(({ selector, count }) => document.querySelectorAll(selector).length === count, { selector, count });
    for (let at = 0; at < count; at++) {
      const one = page.locator(selector).nth(at);
      await one.scrollIntoViewIfNeeded();
      await one.evaluate((img) => (img.complete && img.naturalWidth > 0) || new Promise((done, failed) => {
        img.addEventListener('load', done, { once: true });
        img.addEventListener('error', () => failed(new Error(`${img.src} was not drawn`)), { once: true });
      }));
    }
  };

  // ── Two pictures pasted into the chapter at once ──────────────────────────
  await page.goto(`${url}/#/file/atlas/docs/chapter-one.md`);
  const editor = page.locator('.ProseMirror');
  await editor.getByText('The coast, as it was drawn').waitFor();
  await editor.getByText('The coast, as it was drawn').click();
  await page.keyboard.press('End');
  await carried('two', [
    { name: 'image.png', type: 'image/png', fill: '#2b6cb0' },
    { name: 'Map of the coast.png', type: 'image/png', fill: '#2f855a', width: 1600, height: 1000 },
  ]);
  await paste('two');
  await allDrawn('.topic-page[data-file] .topic-post .ProseMirror[contenteditable="true"] .writer-picture img', 2);
  // A document saves itself a second after typing stops, as every page does: what is on disk is read until it has it.
  const chapter = join(docs, 'chapter-one.md');
  const savedWith = async (ok) => {
    for (let tries = 0; tries < 200; tries += 1) {
      const now = await readFile(chapter, 'utf8');
      if (ok(now)) return now;
      await page.waitForTimeout(50);
    }
    throw new Error(`expected the chapter saved by itself, it says ${JSON.stringify(await readFile(chapter, 'utf8'))}`);
  };
  let saved = await savedWith((now) => now.includes('![](chapter-one/') && now.indexOf('![](chapter-one/') !== now.lastIndexOf('![](chapter-one/'));
  await page.locator('.topic-page[data-file] .topic-top .topic-saved[data-said="Saved"]').waitFor({ state: 'attached' });
  const written = [...saved.matchAll(/!\[\]\((chapter-one\/[^)]+)\)/g)].map((one) => one[1]);
  expect(`both pictures written in the chapter where the caret was, after its words, got ${JSON.stringify(saved)}`, written.length === 2 && saved.indexOf('before the road.') < saved.indexOf('![](chapter-one/'));
  expect(`the second kept under its name made safe, got ${written}`, written.includes('chapter-one/Map-of-the-coast.png') && /^chapter-one\/pasted-\d{8}-\d{6}\.png$/.test(written[0]));
  const besideIt = await readdir(join(docs, 'chapter-one'));
  expect(`the pictures in the folder beside the chapter, got ${besideIt}`, besideIt.length === 2 && besideIt.includes('Map-of-the-coast.png'));
  await page.mouse.move(700, 400);
  await page.mouse.wheel(0, -4000);
  // A library's document is a page (card 735): its heading is its title, over its words.
  await page.waitForFunction(() => document.querySelector('.topic-page[data-file] .topic-top .topic-page-title')?.textContent.trim() === 'Chapter one' && document.querySelector('.topic-page[data-file] .topic-top .topic-page-title').getBoundingClientRect().top > 0);
  await page.screenshot({ path: `${out}/brought-1-document.png` });

  // ── A third, pasted into its Source, is written as its Markdown line ─────
  await page.locator('.topic-page[data-file] > .topic-top').getByRole('button', { name: 'Source', exact: true }).click();
  const source = page.locator('.cm-content');
  await source.waitFor();
  await source.click();
  await page.keyboard.press('Control+End');
  await carried('third', [{ name: 'tide.png', type: 'image/png', fill: '#9b2c2c' }]);
  await paste('third');
  await source.getByText('![](chapter-one/tide.png)').waitFor();
  saved = await savedWith((now) => now.includes('![](chapter-one/tide.png)'));
  expect(`the third saved at the end, got ${JSON.stringify(saved)}`, saved.trimEnd().endsWith('![](chapter-one/tide.png)'));
  // As the page it would be published as, its pictures drawn from the files beside it.
  await page.locator('.topic-page[data-file] > .topic-top').getByRole('button', { name: 'Details, comments and history', exact: true }).click();
  await page.locator('.drawer[data-rest]').getByRole('button', { name: 'Preview as published', exact: true }).click();
  await page.locator('.drawer[data-rest]').getByRole('button', { name: 'Close', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  const published = page.frameLocator('iframe.page-frame');
  await published.locator('img').nth(2).waitFor({ state: 'attached' });
  const inPage = await published.locator('img').evaluateAll((all) => all.map((img) => [img.complete && img.naturalWidth > 0, img.getAttribute('src')]));
  expect(`the page's three pictures drawn from the project's files, got ${JSON.stringify(inPage)}`, inPage.length === 3 && inPage.every(([shown, src]) => shown && src.startsWith('/api/projects/atlas/raw?path=docs%2Fchapter-one%2F')));
  await page.locator('.topic-page[data-file] > .topic-top').getByRole('button', { name: 'Preview', exact: true }).click();
  await allDrawn('.topic-page[data-file] .topic-post .ProseMirror[contenteditable="true"] .writer-picture img', 3);

  // The pictures the chapter uses, as a gallery of their own.
  await page.getByRole('button', { name: 'Pictures (3)' }).click();
  await allDrawn('.gallery-dialog .gallery img', 3);
  await page.keyboard.press('Escape');
  await page.locator('.gallery-dialog').waitFor({ state: 'detached' });

  // ── Two files dropped on the folder beside the chapter ────────────────────
  await page.goto(`${url}/#/library/atlas/docs`);
  const folder = page.locator('.library-shelf[aria-label="chapter-one"]');
  await folder.waitFor();
  expect('the folder beside the chapter listed with its three pictures', (await folder.locator('.library-file').count()) === 3);
  await carried('dropped', [
    { name: 'harbour.png', type: 'image/png', fill: '#553c9a' },
    { name: 'lighthouse.webp', type: 'image/webp', fill: '#c05621' },
  ]);
  await drop(folder, 'dropped');
  await folder.locator('.library-file', { hasText: 'lighthouse.webp' }).waitFor();
  await folder.locator('.library-file', { hasText: 'harbour.png' }).waitFor();
  expect('both put in the folder', (await readdir(join(docs, 'chapter-one'))).length === 5);
  await page.screenshot({ path: `${out}/brought-4-library.png` });

  // A large one says how far it has come while it goes: held on its way until that is seen.
  let let_go;
  const held = new Promise((done) => (let_go = done));
  await page.route('**/api/projects/atlas/files**', async (route) => {
    await held;
    await route.continue();
  });
  await carried('large', [{ name: 'survey.pdf', type: 'application/pdf', bytes: 3 * 1024 * 1024 }]);
  await drop(folder, 'large');
  await page.locator('.toast.bringing', { hasText: 'Putting in survey.pdf' }).waitFor();
  let_go();
  await folder.locator('.library-file', { hasText: 'survey.pdf' }).waitFor();
  await page.locator('.toast.bringing').waitFor({ state: 'detached' });
  await page.unroute('**/api/projects/atlas/files**');
  // One past the most the daemon takes is refused before anything is sent, named in one line with its size (card 1184).
  let sent = 0;
  page.on('request', (asked) => asked.url().includes('/api/projects/atlas/files') && (sent += 1));
  await carried('huge', [{ name: 'huge.png', type: 'image/png', bytes: 33 * 1024 * 1024 }]);
  await drop(folder, 'huge');
  await page.locator('.toast.bad', { hasText: 'huge.png is 33 MB: the most is' }).waitFor();
  expect('nothing sent for the one that is too large', sent === 0);

  // ── A picture opened as itself, and the next ─────────────────────────────
  await folder.locator('.library-file', { hasText: 'harbour.png' }).click();
  const picture = page.locator('.picture-stage-picture');
  await picture.waitFor();
  await page.waitForFunction(() => document.querySelector('.picture-stage-picture')?.naturalWidth > 0);
  const counted = page.locator('.picture-stage-count');
  expect(`it to say where it is among the five pictures of its folder, got ${await counted.textContent()}`, (await counted.textContent()) === '1 of 5');
  await page.getByRole('button', { name: '100%' }).click();
  await page.waitForFunction(() => document.querySelector('.picture-stage-room.zoomed') !== null);
  const fullSize = await picture.evaluate((img) => [img.getBoundingClientRect().width, img.naturalWidth]);
  expect(`it drawn as large as it is at 100%, got ${fullSize}`, Math.abs(fullSize[0] - fullSize[1]) <= 2);
  await page.getByRole('button', { name: 'Fit' }).click();
  await page.getByRole('button', { name: 'Next picture' }).click();
  await page.locator('.crumbs h1', { hasText: 'lighthouse.webp' }).waitFor();
  await page.waitForFunction(() => document.querySelector('.picture-stage-picture')?.naturalWidth > 0 && document.querySelector('.picture-stage-picture').dataset.path.endsWith('lighthouse.webp'));
  await page.keyboard.press('ArrowRight');
  await page.locator('.crumbs h1', { hasText: 'Map-of-the-coast.png' }).waitFor();
  await page.waitForFunction(() => document.querySelector('.picture-stage-picture')?.naturalWidth === 1600);
  await page.screenshot({ path: `${out}/brought-2-picture.png` });

  // ── The folder's gallery ─────────────────────────────────────────────────
  await page.goto(`${url}/#/library/atlas/docs`);
  await folder.getByRole('button', { name: 'Gallery (5)' }).click();
  await allDrawn('.gallery img', 5);
  const tiles = await page.locator('.gallery-tile').evaluateAll((all) => all.map((one) => one.getBoundingClientRect().width));
  expect(`large thumbnails, got ${tiles}`, tiles.every((width) => width >= 200));
  await page.screenshot({ path: `${out}/brought-3-gallery.png` });
  await page.locator('.gallery-tile', { hasText: 'harbour.png' }).click();
  const viewer = page.locator('.viewer');
  await viewer.locator('.picture-stage-picture').waitFor();
  await viewer.getByText('1 of 5').waitFor();
  await page.keyboard.press('ArrowRight');
  await viewer.getByText('2 of 5').waitFor();
  await viewer.getByText('lighthouse.webp').waitFor();
  await page.keyboard.press('Escape');
  await viewer.waitFor({ state: 'detached' });
  // And the PDF opens in the browser's own viewer, at the file itself.
  await page.getByRole('tab', { name: 'Files', exact: true }).click();
  await folder.locator('.library-file', { hasText: 'survey.pdf' }).click();
  const pdf = page.locator('iframe.file-pdf');
  await pdf.waitFor();
  expect('the PDF opened from the file itself', (await pdf.getAttribute('src')).includes('/raw?path=docs%2Fchapter-one%2Fsurvey.pdf'));

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
  if (elsewhere.length) throw new Error(`fetched from elsewhere: ${elsewhere.join(', ')}`);
} catch (err) {
  failed = err;
  await shown?.screenshot({ path: `${out}/brought-failed.png` }).catch(() => {});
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
