// A page hard-reloaded (Ctrl+Shift+R, the cache bypassed) is drawn on its theme's ground from its first paint, and
// nothing on it is drawn black over a light ground or white over a dark one (card 1174; the owner: "when I ctrl shift r
// the page to refresh, I see a black rectangle flash").
//
// A hard reload fetches the whole style sheet again, and until it is in, what is drawn is what the page has without it:
// the browser fills the window by the colour scheme the page says it is in, and draws what is there unstyled. The page
// said `dark light` and nothing of its ground, so a page chosen light under a system that asks for dark had the window
// filled near-black (and one chosen dark under a light system, white) until the sheet came; and the start's screen, its
// mark unstyled, was a black mark the window's width.
//
// A page, a board and a channel are each opened signed in, at 1280 and at 390 wide, in four colours: dark and light as
// the system asks, and light chosen under a dark system and dark under a light one (`PUT /api/appearance`, as the
// Appearance settings keep it), the last two in Rosé Pine and Tokyo Midnight (`PUT /api/themes/chosen`). Each is reloaded as Ctrl+Shift+R reloads (`Network.setCacheDisabled`, `Page.reload`
// ignoring the cache), with the style sheet held as a slow network holds it. While it is held, the page as it stands is
// drawn as the browser has it then: its document as it is at that moment, with what its scripts put on it, and with no
// style sheet and no script (`reloadflash-<place>-<width>-<colour>-unstyled.png`), and its window is to be filled with
// the theme's ground itself. Then the sheet is let go, and every
// frame the browser draws until the first view is shown and the start's screen gone is taken (`Page.startScreencast`),
// while the page notes at each of its animation frames the elements drawn: box, tag, class and background.
//
// A picture is wrong where it has a box at least 40 by 24 of nearly black (every pixel darker than a sixth of white)
// over the theme's light ground, or of nearly white over its dark ground (that ground read from the page once shown),
// or a shape of that colour of 4,000 square pixels or more that is not a box (the mark unstyled). The check names the
// element whose box it is or that holds it, from what the page noted in the frame before, and keeps the picture
// (`reloadflash-<place>-<width>-<colour>-<n>.png`).
//
// The desktop window's webview is not run here (there is no screen); what it draws before the page is its own.
//
//   DAEMON=../target/debug/factory node scripts/reloadflash.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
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
const own = `reloadflash-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 26 });

/** Notes, at every animation frame the page runs from its first, each element of some size that is drawn (`window.noted`). */
function noting() {
  window.noted = [];
  const of = (one) => {
    const box = one.getBoundingClientRect();
    if (box.width * box.height < 600 || box.bottom <= 0 || box.right <= 0 || box.top >= innerHeight || box.left >= innerWidth) return null;
    const look = getComputedStyle(one);
    if (look.visibility === 'hidden' || look.display === 'none') return null;
    const cls = typeof one.className === 'string' ? one.className : (one.getAttribute('class') ?? '');
    return { tag: one.tagName.toLowerCase(), id: one.id, cls: cls.slice(0, 80), left: box.left, top: box.top, width: box.width, height: box.height, bg: look.backgroundColor, opacity: look.opacity };
  };
  const note = () => {
    if (window.notingStopped) return;
    const all = [document.documentElement, ...document.querySelectorAll('body, body *')].map(of).filter(Boolean);
    window.noted.push({ at: performance.timeOrigin + performance.now(), all });
    requestAnimationFrame(note);
  };
  requestAnimationFrame(note);
}

/**
 * Of pictures as PNG (base64), read by a page of its own: each box at least 40 by 24 page pixels of nearly black where
 * the ground is light, or of nearly white where it is dark, found as cells of 4 by 4 page pixels all so, joined, and
 * kept where they fill most of their box.
 */
async function wrongBoxes(reader, pictures, wide, groundLight) {
  return reader.evaluate(
    async ({ pictures, wide, groundLight }) => {
      const found = [];
      for (const picture of pictures) {
        const bytes = Uint8Array.from(atob(picture), (c) => c.charCodeAt(0));
        const image = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
        const canvas = new OffscreenCanvas(image.width, image.height);
        const drawn = canvas.getContext('2d', { willReadFrequently: true });
        drawn.drawImage(image, 0, 0);
        const px = drawn.getImageData(0, 0, image.width, image.height).data;
        const scale = image.width / wide;
        const far = (x, y) => {
          const p = (y * image.width + x) * 4;
          const light = 0.299 * px[p] + 0.587 * px[p + 1] + 0.114 * px[p + 2];
          return groundLight ? light < 255 / 6 : light > (255 * 5) / 6;
        };
        const cell = Math.max(1, Math.round(4 * scale));
        const [cols, rows] = [Math.floor(image.width / cell), Math.floor(image.height / cell)];
        const marked = new Uint8Array(cols * rows);
        for (let r = 0; r < rows; r += 1)
          for (let c = 0; c < cols; c += 1) {
            let all = true;
            for (let y = r * cell; all && y < (r + 1) * cell; y += 1) for (let x = c * cell; all && x < (c + 1) * cell; x += 1) if (!far(x, y)) all = false;
            marked[r * cols + c] = all ? 1 : 0;
          }
        const seen = new Uint8Array(cols * rows);
        const boxes = [];
        for (let start = 0; start < marked.length; start += 1) {
          if (!marked[start] || seen[start]) continue;
          const stack = [start];
          seen[start] = 1;
          let [n, c0, c1, r0, r1] = [0, cols, 0, rows, 0];
          while (stack.length) {
            const at = stack.pop();
            const [r, c] = [Math.floor(at / cols), at % cols];
            n += 1;
            [c0, c1, r0, r1] = [Math.min(c0, c), Math.max(c1, c), Math.min(r0, r), Math.max(r1, r)];
            for (const [dr, dc] of [
              [1, 0],
              [-1, 0],
              [0, 1],
              [0, -1],
            ]) {
              const [rr, cc] = [r + dr, c + dc];
              if (rr < 0 || cc < 0 || rr >= rows || cc >= cols) continue;
              const next = rr * cols + cc;
              if (marked[next] && !seen[next]) {
                seen[next] = 1;
                stack.push(next);
              }
            }
          }
          const [w, h] = [((c1 - c0 + 1) * cell) / scale, ((r1 - r0 + 1) * cell) / scale];
          const filled = n / ((c1 - c0 + 1) * (r1 - r0 + 1));
          const area = (n * cell * cell) / (scale * scale);
          if ((w >= 40 && h >= 24 && filled > 0.85) || area >= 4000) boxes.push({ left: (c0 * cell) / scale, top: (r0 * cell) / scale, width: w, height: h, shape: filled <= 0.85 });
        }
        found.push(boxes);
      }
      return found;
    },
    { pictures, wide, groundLight },
  );
}

/** How much of `a` and `b` is shared, of all either covers. */
const overlap = (a, b) => {
  const w = Math.max(0, Math.min(a.left + a.width, b.left + b.width) - Math.max(a.left, b.left));
  const h = Math.max(0, Math.min(a.top + a.height, b.top + b.height) - Math.max(a.top, b.top));
  return (w * h) / (a.width * a.height + b.width * b.height - w * h);
};
const boxOf = (box) => `${Math.round(box.left)},${Math.round(box.top)} ${Math.round(box.width)}x${Math.round(box.height)}`;
const named = (one) => `<${one.tag}${one.id ? `#${one.id}` : ''}${one.cls ? ` class="${one.cls}"` : ''}> at ${boxOf(one)}, background ${one.bg}`;
/** Which noted element a box is: the one whose box it most nearly is. */
const whose = (box, all) => {
  const best = all.map((one) => [overlap(box, one), one]).sort((a, b) => b[0] - a[0])[0];
  if (best && best[0] > 0.5) return `which is ${named(best[1])}`;
  // A shape drawn inside an element's box (a mark, an icon): the least element that holds it.
  const holds = all.filter((one) => one.left <= box.left + 2 && one.top <= box.top + 2 && one.left + one.width >= box.left + box.width - 2 && one.top + one.height >= box.top + box.height - 2);
  const least = holds.sort((a, b) => a.width * a.height - b.width * b.height)[0];
  return least ? `drawn in ${named(least)}` : `which is no element's box (the window's own)`;
};
/** What a wrong box is called: a box, or a shape of some size that is not one. */
const called = (box, groundLight) => `a ${groundLight ? 'black' : 'white'} ${box.shape ? 'shape' : 'box'} ${boxOf(box)}`;

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'shop');
  for (const title of ['Write a README for the shop', 'Price the quinces', 'Open on Sundays']) await cli('board', 'add', 'shop', title);
  const shop = JSON.parse((await cli('channel', 'list', '--json')).stdout).channels.find((one) => one.name === 'shop').id;
  for (const said of ['The quinces came in this morning.', 'Ten crates, two of them bruised.']) await cli('post', 'shop', said);
  const note = JSON.parse((await cli('page', 'make', '--discussion', 'Opening hours', '--body', '# Opening hours\n\nEvery day but Monday, from nine.\n\n- Sunday: ten to four.\n', '--json')).stdout).id;
  const places = [
    ['page', `/page/${note}`, '.page h1'],
    ['board', '/shop/board', '.board'],
    ['channel', `/channels/${encodeURIComponent(shop)}`, '.channel .message'],
  ];
  // What the system asks for, and what the person chose in Appearance.
  // And the theme chosen, so that each that ships is first drawn on its own ground.
  const colours = [
    ['dark', 'dark', 'automatic', 'grid-iron'],
    ['light', 'light', 'automatic', 'grid-iron'],
    ['light-on-dark', 'dark', 'light', 'rose-pine'],
    ['dark-on-light', 'light', 'dark', 'tokyo-midnight'],
  ];

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const reader = await browser.newPage();
  const wrong = [];
  let looked = 0;
  for (const [colour, system, chosen, worn] of colours)
    for (const [wide, high] of [
      [1280, 860],
      [390, 844],
    ]) {
      const context = await browser.newContext({ viewport: { width: wide, height: high }, colorScheme: system });
      const page = await context.newPage();
      page.setDefaultTimeout(60_000);
      const problems = [];
      page.on('pageerror', (err) => problems.push(err.message));
      await page.goto(url);
      await page.getByLabel('Email').fill('ada@example.com');
      await page.getByLabel('Password').fill('correct horse');
      await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
      await page.getByLabel('Password').waitFor({ state: 'detached' });
      // Chosen as Appearance keeps it: with the account, and worn by the page, which keeps it in the browser too.
      await page.evaluate(
        async ([colour, theme]) => {
          const headers = { 'content-type': 'application/json', 'x-page-key': localStorage.getItem('page-key') ?? '' };
          await fetch('/api/appearance', { method: 'PUT', headers, body: JSON.stringify({ colour }) });
          await fetch('/api/themes/chosen', { method: 'PUT', headers, body: JSON.stringify({ theme }) });
        },
        [chosen, worn],
      );
      const light = chosen === 'light' || (chosen === 'automatic' && system === 'light');
      await page.waitForFunction(
        ([light, chosen, worn]) =>
          'light' in document.documentElement.dataset === light &&
          (JSON.parse(localStorage.getItem('client.appearance') ?? 'null')?.colour ?? 'automatic') === chosen &&
          document.documentElement.dataset.theme === worn &&
          localStorage.getItem('client.theme') === worn,
        [light, chosen, worn],
      );
      await context.addInitScript(noting);
      const cdp = await context.newCDPSession(page);
      await cdp.send('Network.enable');
      await cdp.send('Network.setCacheDisabled', { cacheDisabled: true });
      // The style sheet, held as a slow network holds it while `holding`.
      let holding = null;
      await page.route(/\/app-[^/]*\.css$/, async (route) => {
        if (holding) {
          holding.asked();
          await holding.letGo;
        }
        await route.continue();
      });
      for (const [place, path, shown] of places) {
        await page.goto(`${url}${path}`);
        await page.locator(shown).first().waitFor();
        await page.waitForFunction(() => !document.getElementById('booting'));
        const ground = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
        const [r, g, b] = ground.match(/\d+/g).map(Number);
        const groundLight = 0.299 * r + 0.587 * g + 0.114 * b > 128;
        const tag = `${place}-${wide}-${colour}`;

        let letGo;
        let asked;
        holding = { letGo: new Promise((go) => (letGo = go)), asked: () => asked() };
        const sheetAsked = new Promise((it) => (asked = it));
        const frames = [];
        const taken = ({ data, metadata, sessionId }) => {
          frames.push({ data, at: metadata.timestamp * 1000 });
          void cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => {});
        };
        cdp.on('Page.screencastFrame', taken);
        await cdp.send('Page.startScreencast', { format: 'png', everyNthFrame: 1, maxWidth: wide, maxHeight: high });
        // As Ctrl+Shift+R reloads: nothing from the cache.
        const loaded = page.waitForEvent('load');
        await cdp.send('Page.reload', { ignoreCache: true });
        await sheetAsked;
        // The page as it stands with its sheet still on its way: its document whole, once it has its body.
        const unstyled = await page.waitForFunction(() => document.getElementById('app') && document.documentElement.outerHTML, null, { polling: 10 }).then((it) => it.jsonValue());
        const before = await context.newPage();
        await before.setContent(unstyled.replace(/<link[^>]*rel="stylesheet"[^>]*>/g, '').replace(/<script[\s\S]*?<\/script>/g, ''));
        const still = (await before.screenshot()).toString('base64');
        const stillNoted = await before.evaluate(() => [document.documentElement, ...document.querySelectorAll('body, body *')].map((one) => {
          const box = one.getBoundingClientRect();
          const cls = typeof one.className === 'string' ? one.className : (one.getAttribute('class') ?? '');
          return { tag: one.tagName.toLowerCase(), id: one.id, cls, left: box.left, top: box.top, width: box.width, height: box.height, bg: getComputedStyle(one).backgroundColor };
        }));
        await before.close();
        await writeFile(join(out, `reloadflash-${tag}-unstyled.png`), Buffer.from(still, 'base64'));
        const [stillBoxes] = await wrongBoxes(reader, [still], wide, groundLight);
        // And the window is filled with the theme's ground itself, not the browser's for the scheme.
        const filled = await reader.evaluate(async (picture) => {
          const bytes = Uint8Array.from(atob(picture), (c) => c.charCodeAt(0));
          const image = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
          const canvas = new OffscreenCanvas(image.width, image.height);
          const drawn = canvas.getContext('2d', { willReadFrequently: true });
          drawn.drawImage(image, 0, 0);
          return [...drawn.getImageData(image.width - 3, image.height - 3, 1, 1).data.slice(0, 3)];
        }, still);
        if (filled.some((one, at) => Math.abs(one - [r, g, b][at]) > 3))
          wrong.push(`${tag}, before its style sheet came: the window filled with rgb(${filled.join(', ')}), not the theme's ground ${ground} (reloadflash-${tag}-unstyled.png)`);
        if (stillBoxes.length)
          wrong.push(`${tag}, before its style sheet came (the ground ${ground}): ${stillBoxes.map((box) => `${called(box, groundLight)}, ${whose(box, stillNoted)}`).join('; ')} (reloadflash-${tag}-unstyled.png)`);

        const began = Date.now();
        holding = null;
        letGo();
        await loaded;
        await page.locator(shown).first().waitFor();
        await page.waitForFunction(() => !document.getElementById('booting'));
        // The frame drawn last, the page shown, is taken before the pictures stop.
        await page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))));
        const noted = await page.evaluate(() => {
          window.notingStopped = true;
          return window.noted;
        });
        await cdp.send('Page.stopScreencast');
        cdp.off('Page.screencastFrame', taken);
        const these = frames.filter((one) => one.at >= began - 50);
        if (!these.length) throw new Error(`no frame was drawn as the ${place} reloaded at ${wide} in the ${colour}`);
        looked += these.length + 1;
        const read = await wrongBoxes(
          reader,
          these.map((one) => one.data),
          wide,
          groundLight,
        );
        for (const [n, boxes] of read.entries()) {
          if (!boxes.length) continue;
          const at = these[n].at;
          const then = noted.filter((one) => one.at <= at + 20).at(-1) ?? noted[0];
          const file = `reloadflash-${tag}-${n}.png`;
          await writeFile(join(out, file), Buffer.from(these[n].data, 'base64'));
          wrong.push(`${tag}, frame ${n + 1} of ${these.length} (${Math.round(at - began)} ms after the sheet came, the ground ${ground}): ${boxes.map((box) => `${called(box, groundLight)}, ${whose(box, then?.all ?? [])}`).join('; ')} (${file})`);
        }
        console.log(`${tag}: unstyled and ${these.length} frames from the sheet until shown, ${noted.length} noted by the page`);
      }
      if (problems.length) throw new Error(`the page said: ${problems.join('; ')}`);
      await context.close();
    }
  if (wrong.length) throw new Error(`a page hard-reloaded drew a box not its own over its theme's ground:\n  ${wrong.join('\n  ')}`);
  console.log(`reloadflash: ok, ${looked} pictures of a page, a board and a channel hard-reloaded at 1280 and 390, dark, light and each chosen against the system's, and none with a box not its own`);
} catch (err) {
  failed = err;
  for (const context of browser?.contexts() ?? []) for (const [n, one] of context.pages().entries()) await one.screenshot({ path: join(out, `reloadflash-failed-${n}.png`) }).catch(() => {});
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(`reloadflash: ${failed.stack ?? failed.message}`);
  process.exit(1);
}
