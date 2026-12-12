// Videos and sounds attached to a page, played on it (card 1240).
//
//   DAEMON=../target/debug/factory node scripts/pagevideo.mjs [out-dir]
//
// A short film is made in the browser (a canvas recorded as WebM) and a
// chime written as a WAV, each attached to a page from the terminal
// (`record attach`) and named in its text as a picture is
// (`![caption](attachment:<id>)`): the film across the column and again at
// its side, the chime, the film in a cell of a table, and one that was
// never there. Read by Ada, who
// writes it (in its editor), and by somebody who may only read it, at 1280
// and a phone's 390: each film is a player of the attachment's own address,
// with its controls, asking only for what says how long it is and nothing
// playing by itself, no wider than the column, its caption under it; at the
// side on a wide window and across on a phone; its length read, and
// played, it goes on; in the table's cell it is never too small to press
// Play. The chime is a player of sound, and the one never
// there the line a picture that is not there is. In the page's Details,
// under Attachments, the film pressed opens over the page and plays there.
// A film pasted into the text, as a picture is, is attached to the page
// and played where it was put, called by its name.
// Each part of the film a player asks for is handed over as that part
// (206), so that a long one starts at once and plays from anywhere.
// Nothing on the page over anything else, nothing fetched from anywhere but
// the daemon, nothing said in error.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 1240) videos and sounds attached to a page played on it: a film
// recorded in the browser (a canvas as WebM) and a WAV attached from the
// terminal and named in the page's text, read by its writer (the editor) and by
// somebody who may only read, at 1280 and 390: each film a `<video>` of the
// attachment's own address with its controls, `preload="metadata"` and nothing
// playing by itself, no wider than the column, its caption under it, at the
// side beside the words on a wide window and across on a phone, its length read
// (readyState of 1 or more) and played muted, its time going on; a film in a
// table's cell at least 200px wide (or 60% of a phone's width), the table
// scrolling sideways where it must; the chime an `<audio>` of its address; one
// never there the line a missing picture is, once brought into view; in the
// page's Details the Attachments group listing them, nothing over anything, the
// film pressed opening over the page and playing there; last, a film pasted
// into the editor attached and played where it was put, captioned by its name;
// every ask the player made for the film answered with a part (206); nothing
// fetched elsewhere (`pagevideo-*.png`). `WIDTHS=390` draws the phone's first.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { openPane } from './topicdrawer.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'pagevideo-data');
const home = join(out, 'pagevideo-home');
const scheme = process.env.SCHEME ?? 'dark';
const shot = (name) => `${out}/pagevideo-${name}${scheme === 'light' ? '-light' : ''}.png`;

const TITLE = 'Promo films';
const WORDS = 'Each version of the film is kept here, oldest first, and plays where it is named. '.repeat(4).trim();

/** A second of a tone, as 16-bit PCM in a WAV: a sound any browser plays. */
function chime() {
  const rate = 8000;
  const samples = rate;
  const wav = Buffer.alloc(44 + samples * 2);
  wav.write('RIFF', 0);
  wav.writeUInt32LE(36 + samples * 2, 4);
  wav.write('WAVEfmt ', 8);
  wav.writeUInt32LE(16, 16);
  wav.writeUInt16LE(1, 20);
  wav.writeUInt16LE(1, 22);
  wav.writeUInt32LE(rate, 24);
  wav.writeUInt32LE(rate * 2, 28);
  wav.writeUInt16LE(2, 32);
  wav.writeUInt16LE(16, 34);
  wav.write('data', 36);
  wav.writeUInt32LE(samples * 2, 40);
  for (let at = 0; at < samples; at++) wav.writeInt16LE(Math.round(Math.sin((2 * Math.PI * 660 * at) / rate) * 8000), 44 + at * 2);
  return wav;
}

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });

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
  const problems = [];
  const elsewhere = [];
  // How the daemon answered each ask for a film: a part (206) where the player asked for one, as it always does.
  const answered = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };

  // ── The film, made here: 45 frames of a canvas recorded as the browser records one ─────────────────────────
  const studio = await browser.newPage();
  const filmBytes = await studio.evaluate(async () => {
    const canvas = Object.assign(document.createElement('canvas'), { width: 320, height: 180 });
    document.body.append(canvas);
    const draw = canvas.getContext('2d');
    const type = ['video/webm;codecs=vp8', 'video/webm'].find((one) => MediaRecorder.isTypeSupported(one));
    const recorder = new MediaRecorder(canvas.captureStream(30), { mimeType: type });
    const parts = [];
    recorder.ondataavailable = (event) => parts.push(event.data);
    let frame = 0;
    const paint = () => {
      draw.fillStyle = `hsl(${frame * 8} 60% 40%)`;
      draw.fillRect(0, 0, 320, 180);
      draw.fillStyle = '#fff';
      draw.fillRect((frame * 6) % 280, 70, 40, 40);
      frame += 1;
    };
    paint();
    recorder.start();
    await new Promise((done) => {
      const next = () => (paint(), frame < 45 ? requestAnimationFrame(next) : done());
      requestAnimationFrame(next);
    });
    const stopped = new Promise((done) => (recorder.onstop = done));
    recorder.stop();
    await stopped;
    const bytes = new Uint8Array(await new Blob(parts).arrayBuffer());
    let text = '';
    for (const byte of bytes) text += String.fromCharCode(byte);
    return btoa(text);
  });
  await studio.close();
  await writeFile(join(home, 'telemetry-v1.webm'), Buffer.from(filmBytes, 'base64'));
  await writeFile(join(home, 'chime.wav'), chime());

  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const topic = JSON.parse((await cli('page', 'make', TITLE, '--body', `${WORDS}\n`, '--json')).stdout).id;
  const attached = async (name) => {
    const id = /ratt_\w+/.exec((await cli('record', 'attach', topic, join(home, name))).stdout)?.[0];
    expect(`${name} attached, with its id said`, !!id);
    return id;
  };
  const filmId = await attached('telemetry-v1.webm');
  const chimeId = await attached('chime.wav');
  const BODY = [
    WORDS,
    '',
    `![The first film](attachment:${filmId})`,
    '',
    `![The film at the side](attachment:${filmId} "side")`,
    '',
    `${WORDS} ${WORDS}`,
    '',
    `![The chime](attachment:${chimeId})`,
    '',
    '| # | Film | What it is |',
    '|---|---|---|',
    `| 1 | ![telemetry-v1.webm](attachment:${filmId}) | The first film, in a row of the table of versions. |`,
    '',
    '![A film taken away](attachment:ratt_nothinghere)',
    '',
  ].join('\n');
  await cli('record', 'set', topic, `body=${BODY}`);
  const fileUrl = (id) => `/api/attachments/${id}`;

  const READS = ['projects:read', 'channels', 'records:read', 'board:read', 'search'];
  /** Ada's page at `width`; with `holds`, the page is told she holds only those, as somebody who may only read. */
  const signedIn = async (width, holds = null) => {
    const phone = width < 500;
    const context = await browser.newContext({ viewport: { width, height: phone ? 844 : 900 }, isMobile: phone, hasTouch: phone, colorScheme: scheme });
    const page = await context.newPage();
    lastPage = page;
    page.on('pageerror', (err) => problems.push(err.message));
    page.on('request', (asked) => !asked.url().startsWith(url) && !/^(data|blob|about):/.test(asked.url()) && elsewhere.push(asked.url()));
    page.on('response', (answer) => answer.url().includes(fileUrl(filmId)) && answer.request().headers()['range'] && answered.push(answer.status()));
    if (holds) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = holds;
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/page/${encodeURIComponent(TITLE)}`);
    await page.locator('.topic-page').waitFor();
    return page;
  };
  const box = (locator) => locator.evaluate((one) => one.getBoundingClientRect().toJSON());
  /** Plays `video` muted (a browser plays nothing aloud unasked) and waits for it to have gone on. */
  const plays = async (page, selector, what) => {
    await page.waitForFunction((sel) => document.querySelector(sel)?.readyState >= 1, selector, { timeout: 15000 }).catch(() => {
      throw new Error(`expected ${what} to have read what says how long it is (readyState >= 1)`);
    });
    await page.evaluate((sel) => {
      const video = document.querySelector(sel);
      video.muted = true;
      return video.play();
    }, selector);
    await page.waitForFunction((sel) => document.querySelector(sel)?.currentTime > 0.05, selector, { timeout: 15000 }).catch(() => {
      throw new Error(`expected ${what} to play, its time going on`);
    });
  };

  // `WIDTHS=390` draws the phone's first, for a picture of it where the wide one fails.
  for (const width of (process.env.WIDTHS ?? '1280,390').split(',').map(Number)) {
    for (const [who, holds] of [
      ['writer', null],
      ['reader', READS],
    ]) {
      const page = await signedIn(width, holds);
      const post = page.locator('.topic-post');
      const videos = post.locator('video');
      await videos.nth(1).waitFor({ timeout: 15000 }).catch(() => {
        throw new Error(`expected two players of the film in the page's text, at ${width} for its ${who}`);
      });
      const said = await videos.evaluateAll((all) =>
        all.map((one) => ({ src: one.getAttribute('src'), controls: one.controls, preload: one.getAttribute('preload'), autoplay: one.autoplay, paused: one.paused })),
      );
      for (const one of said) {
        expect(`each player of the film to play its attachment's address, got ${one.src}`, one.src?.split('?')[0].endsWith(fileUrl(filmId)));
        expect(`each player with its controls, its length read first and nothing playing by itself, got ${JSON.stringify(one)}`, one.controls && one.preload === 'metadata' && !one.autoplay && one.paused);
      }
      const column = await box(post.locator(holds ? '.topic-doc-read' : '.ProseMirror').first());
      const across = post.locator('figure.place-across', { has: page.locator('video') }).first();
      const side = post.locator('figure.place-side', { has: page.locator('video') }).first();
      await plays(page, '.topic-post figure.place-across video', `the film across, at ${width} for its ${who}`);
      const [film, caption, sideBox] = [await box(across.locator('video')), await box(across.locator('figcaption')), await box(side)];
      expect(`the film no wider than the column at ${width}, got ${film.width} in ${column.width}`, film.left >= column.left - 1 && film.right <= column.right + 1);
      expect(`its caption under it, got ${caption.top} under ${film.bottom}`, caption.top >= film.bottom - 1);
      expect(`its caption said, got ${await across.locator('figcaption').innerText()}`, (await across.locator('figcaption').innerText()).trim() === 'The first film');
      if (width > 760) expect(`the film at the side beside the words on a wide window, got ${JSON.stringify(sideBox)} in ${JSON.stringify(column)}`, sideBox.width < column.width * 0.5 && sideBox.right >= column.right - 30);
      else expect(`the film at the side across the column on a phone, got ${sideBox.width} of ${column.width}`, sideBox.width >= column.width * 0.9);
      // A film in a table's cell: a player too, never too small to press Play (the table scrolls sideways where it must).
      const celled = post.locator('td video');
      await celled.scrollIntoViewIfNeeded();
      const cell = await box(celled);
      expect(`the film in a table's cell at least ${Math.min(200, width * 0.6)}px wide at ${width}, got ${cell.width}`, cell.width >= Math.min(200, width * 0.6) - 1);
      await page.screenshot({ path: shot(`${width}-${who}-table`) });
      // The chime, a player of sound; the one never there, the line a picture that is not there is.
      const sound = post.locator('audio');
      await sound.waitFor();
      expect('the chime a player of its own address with its controls', (await sound.getAttribute('src'))?.split('?')[0].endsWith(fileUrl(chimeId)) && (await sound.evaluate((one) => one.controls && one.preload === 'metadata')));
      // Tried as a picture, which is read only once it is in view (`loading="lazy"`): brought into view first.
      await post.locator('figure', { hasText: 'A film taken away' }).scrollIntoViewIfNeeded();
      await post.locator('.picture-missing', { hasText: '“A film taken away” is not here' }).waitFor();
      const crowded = await pageCrowded(page, '.topic-page');
      expect(`nothing of the page over anything else at ${width} for its ${who}, got ${crowded.join('; ')}`, crowded.length === 0);
      await across.scrollIntoViewIfNeeded();
      await page.screenshot({ path: shot(`${width}-${who}`) });

      // ── In its Details, under Attachments: the film pressed opens over the page and plays ───────────────────
      if (!holds) {
        const details = await openPane(page, 'details', "the page's Details");
        const listed = details.locator('.record-file', { hasText: 'telemetry-v1.webm' });
        await listed.waitFor({ timeout: 10000 }).catch(() => {
          throw new Error("expected the film listed under Attachments in the page's Details");
        });
        await listed.scrollIntoViewIfNeeded();
        const drawerCrowded = await pageCrowded(page, '.drawer');
        expect(`nothing of the Details over anything else at ${width}, got ${drawerCrowded.join('; ')}`, drawerCrowded.length === 0);
        await page.screenshot({ path: shot(`${width}-details`) });
        await listed.locator('.record-file-name').click();
        const viewer = page.locator('.modal.carousel');
        await viewer.locator('video.carousel-video').waitFor();
        expect('the film over the page its own address', (await viewer.locator('video').getAttribute('src'))?.split('?')[0].endsWith(fileUrl(filmId)));
        await plays(page, '.modal.carousel video.carousel-video', `the film opened from Attachments at ${width}`);
        await page.screenshot({ path: shot(`${width}-attachments`) });
        await page.keyboard.press('Escape');
        await viewer.waitFor({ state: 'detached' });
      }
      await page.context().close();
    }
  }
  // Last, so that what the others read is the page as it was written.
  // A film pasted into the text, as a picture is: attached to the page, and played where it was put, called by its name.
  {
    const page = await signedIn(1280);
    const post = page.locator('.topic-post');
    const editor = post.locator('.ProseMirror');
    await editor.locator('p', { hasText: 'Each version' }).first().click();
    await page.keyboard.press('Control+End');
    await page.evaluate(async (b64) => {
      const bytes = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
      const carried = new DataTransfer();
      carried.items.add(new File([bytes], 'telemetry-v2.webm', { type: 'video/webm' }));
      document.activeElement.dispatchEvent(new ClipboardEvent('paste', { clipboardData: carried, bubbles: true, cancelable: true }));
    }, filmBytes);
    const pastedIn = post.locator('figure', { has: page.locator('video'), hasText: 'telemetry-v2' });
    await pastedIn.waitFor({ timeout: 15000 }).catch(() => {
      throw new Error('expected the film pasted into the text played where it was put');
    });
    const src = (await pastedIn.locator('video').getAttribute('src')) ?? '';
    expect(`the film pasted a new attachment of the page's, got ${src}`, /\/api\/attachments\/ratt_\w+/.test(src) && !src.includes(filmId));
  }
  expect(`nothing fetched from anywhere but the daemon, got ${elsewhere.join(', ')}`, elsewhere.length === 0);
  expect(`each part of the film the player asked for handed over as a part (206), got ${answered.join(', ')}`, answered.length > 0 && answered.every((status) => status === 206));
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  // What each figure of the text was drawn as, said with the failure.
  console.error(await lastPage?.evaluate(() => [...document.querySelectorAll('.topic-post figure')].map((one) => `${one.className}: ${one.textContent}`).join('\n')).catch(() => ''));
  await lastPage?.screenshot({ path: shot('failed'), fullPage: true }).catch(() => {});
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
