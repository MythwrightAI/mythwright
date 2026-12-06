// A factory's own stylesheet (`styles/custom.css` of its application
// project, `ownstylekept.ts`), as a person meets it:
//
//   DAEMON=../target/debug/factory node scripts/ownstyle.mjs [out-dir]
//
// A new factory is given its workspace, and the owner's workspace thirty
// projects, so that the side panel scrolls. A sheet that bends the side
// panel into a curved heads-up display (`ownstyle-hud.css`, a copy of one a
// person made) is written into the application project from the command
// line, and the page already open wears it with no reload: the panel's
// frame (`.sidebar::after`) and its perspective are the sheet's, and the
// page says in Settings › Appearance that it is worn. Written again
// changed, the change is worn; a window opened with `?nocss` wears none;
// `part css off` takes it off every page, and `on` puts it back. A sheet
// that asks for a picture, a font, a sheet, a cursor and a mask at an
// address elsewhere sends nothing off the machine (every request the page
// makes is watched, and any not to the daemon is stopped and counted),
// while a picture of the application project it names beside it is drawn.
// The curved panel is shot dark and light; what the browser makes of the
// sheet (whether it ties animations to scrolling, how a row at the top is
// drawn against one in the middle, and what between the panel and its rows
// flattens a 3D transform) is printed. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'ownstyle-data');
const home = join(out, 'ownstyle-home');
const SHEET = 'styles/custom.css';
const hud = await readFile(new URL('./ownstyle-hud.css', import.meta.url), 'utf8');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const daemonHost = new URL(url).host;
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const application = JSON.parse((await cli('part', '--json')).stdout).application;
  expect('an application project', typeof application === 'string');
  for (let at = 1; at <= 30; at += 1) await cli('project', 'create', `Shelf ${String(at).padStart(2, '0')}`, '--bare');
  /** Writes `text` as the application project's file at `path`, as somebody does from the command line. */
  const written = async (path, text) => {
    const from = join(out, 'ownstyle-written');
    await writeFile(from, text);
    await cli('file', 'write', application, path, '--from', from);
  };
  // A picture of the application project the sheet names beside it: one pixel.
  await written('styles/grid.png', Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==', 'base64'));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const elsewhere = [];
  const refused = [];
  /** A page signed in, every request it makes watched: one not to the daemon is stopped and counted. */
  const opened = async (address = url, scheme = process.env.SCHEME ?? 'dark') => {
    const one = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
    one.on('pageerror', (err) => problems.push(err.message));
    one.on('console', (said) => {
      if (/Content Security Policy/i.test(said.text())) refused.push(said.text());
    });
    await one.route('**/*', (route) => {
      const asked = new URL(route.request().url());
      if (/^(https?|wss?):$/.test(asked.protocol) && asked.host !== daemonHost) {
        elsewhere.push(asked.href);
        return route.abort();
      }
      return route.continue();
    });
    await one.goto(url);
    // The form to sign in, or the client signed in already: whichever is drawn, once it is. Asked at once, before the
    // client had drawn either, the form was taken for not there, nobody signed in, and the rail never came (seven of
    // twenty five at once on two processors; `waysrenewed.mjs` waits the same way).
    await one.getByLabel('Email').or(one.locator('.rail')).first().waitFor();
    if (await one.getByLabel('Email').isVisible()) {
      await one.getByLabel('Email').fill('ada@example.com');
      await one.getByLabel('Password').fill('correct horse');
      await one.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    }
    await one.locator('.rail').waitFor();
    if (address !== url) await one.goto(address);
    // The side panel of the workspace's projects, which the thirty make long.
    const resources = one.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
    await one.getByRole('navigation', { name: 'Resources' }).getByText('Shelf 01', { exact: true }).first().waitFor();
    // Away from the rail, whose tip would lie over the panel.
    await one.mouse.move(900, 700);
    return one;
  };
  /** What the side panel's frame and perspective are, as the page computes them. */
  const panel = (one) =>
    one.evaluate(() => {
      const side = document.querySelector('.sidebar');
      const after = getComputedStyle(side, '::after');
      return { perspective: getComputedStyle(side).perspective, content: after.content, border: after.borderTopColor, clip: after.clipPath, worn: document.getElementById('own-style')?.dataset.version ?? null };
    });

  // ---- the page is open before the sheet is written, and takes it up as it is
  const page = await opened();
  await page.evaluate(() => {
    window.notReloaded = true;
  });
  expect('no sheet worn before there is one', (await panel(page)).worn === null);
  await written(SHEET, hud);
  await page.waitForFunction(() => getComputedStyle(document.querySelector('.sidebar')).perspective === '420px');
  const worn = await panel(page);
  expect(`the panel's frame to be the sheet's, got ${JSON.stringify(worn)}`, worn.content === '""' && worn.clip.startsWith('polygon') && worn.border !== 'rgba(0, 0, 0, 0)');
  expect('the sheet taken up with no reload', await page.evaluate(() => window.notReloaded === true));
  // After every style of the client's: the last of the page's sheets.
  const last = await page.evaluate(() => [...document.querySelectorAll('style, link[rel="stylesheet"]')].at(-1)?.id);
  expect(`the sheet to be the page's last, got ${last}`, last === 'own-style');

  // ---- what the browser makes of it, printed
  // A scroll-driven animation is drawn from its first frame after the sheet is taken up: under load that frame comes
  // after the sheet, so what is read is read once a row is bent (where the browser ties animations to scrolling).
  await page.waitForFunction(() => !CSS.supports('animation-timeline: view()') || [...document.querySelectorAll('.sidebar :is(.nav-row, .nav-line)')].some((row) => getComputedStyle(row).transform !== 'none'));
  const made = await page.evaluate(() => {
    const scroller = document.querySelector('.sidebar .nav');
    const rows = [...document.querySelectorAll('.sidebar :is(.nav-row, .nav-line):not(:has(.nav-row, .nav-line))')].filter((row) => row.getBoundingClientRect().height > 0);
    const box = scroller.getBoundingClientRect();
    const middle = rows.reduce((best, row) => {
      const at = Math.abs(row.getBoundingClientRect().top + row.offsetHeight / 2 - (box.top + box.height / 2));
      return !best || at < best.at ? { row, at } : best;
    }, null)?.row;
    const top = rows.find((row) => row.getBoundingClientRect().top >= box.top);
    const said = (row) => row && { transform: getComputedStyle(row).transform, drawn: Math.round(row.getBoundingClientRect().width), laid: row.offsetWidth, opacity: getComputedStyle(row).opacity };
    // What lies between the panel and a row, and what of each flattens what is drawn in 3D inside it.
    const between = [];
    for (let at = top?.parentElement; at && at !== document.querySelector('.sidebar'); at = at.parentElement) {
      const style = getComputedStyle(at);
      const flattens = [style.overflow !== 'visible' && `overflow ${style.overflow}`, style.contain !== 'none' && `contain ${style.contain}`, style.contentVisibility !== 'visible' && `content-visibility ${style.contentVisibility}`, style.transformStyle !== 'preserve-3d' && 'flat'].filter(Boolean);
      between.push(`${at.tagName.toLowerCase()}.${[...at.classList].join('.')}: ${flattens.join(', ') || 'keeps 3D'}`);
    }
    return { scrollTied: CSS.supports('animation-timeline: view()'), rows: rows.length, top: said(top), middle: said(middle), between };
  });
  console.log(`ownstyle: animations tied to scrolling: ${made.scrollTied}; ${made.rows} rows bent`);
  console.log(`ownstyle: a row at the top ${JSON.stringify(made.top)}`);
  console.log(`ownstyle: a row in the middle ${JSON.stringify(made.middle)}`);
  console.log(`ownstyle: between the panel and a row:\n  ${made.between.join('\n  ')}`);
  await page.screenshot({ path: `${out}/ownstyle-1-hud-dark.png` });
  await page.locator('.sidebar').screenshot({ path: `${out}/ownstyle-1-panel-dark.png` });
  expect('a row at the top drawn otherwise than one in the middle', !made.scrollTied || made.top?.transform !== made.middle?.transform);
  // Scrolled half way, the rows bend where they now stand.
  await page.evaluate(() => {
    const scroller = document.querySelector('.sidebar .nav');
    scroller.scrollTop = (scroller.scrollHeight - scroller.clientHeight) / 2;
  });
  await page.waitForFunction(() => document.querySelector('.sidebar .nav').scrollTop > 0);
  await page.locator('.sidebar').screenshot({ path: `${out}/ownstyle-2-panel-scrolled-dark.png` });

  // ---- light
  const light = await opened(url, 'light');
  await light.waitForFunction(() => getComputedStyle(document.querySelector('.sidebar')).perspective === '420px');
  await light.screenshot({ path: `${out}/ownstyle-3-hud-light.png` });
  await light.locator('.sidebar').screenshot({ path: `${out}/ownstyle-3-panel-light.png` });
  await light.close();

  // ---- Settings › Appearance says it is worn, with its file and its switch
  await page.goto(`${url}/settings/appearance`);
  const line = page.locator('.own-style');
  await line.waitFor();
  const says = await line.innerText();
  expect(`Settings to say the sheet is worn, with its file, got ${says}`, says.includes('A custom stylesheet is in use') && says.includes(SHEET));
  expect('the switch on', (await line.getByRole('radio', { name: 'On' }).getAttribute('aria-checked')) === 'true');
  await line.scrollIntoViewIfNeeded();
  const crowded = await pageCrowded(page, '.view:not([hidden])');
  expect(`nothing of Settings over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/ownstyle-4-settings.png` });

  // ---- written again changed: worn with no reload
  await page.evaluate(() => {
    window.notReloaded = true;
  });
  await written(SHEET, `${hud}\n.sidebar::after { border-color: rgb(1, 2, 3); }\n`);
  await page.waitForFunction(() => getComputedStyle(document.querySelector('.sidebar'), '::after').borderTopColor === 'rgb(1, 2, 3)');
  expect('the change worn with no reload', await page.evaluate(() => window.notReloaded === true));

  // ---- a window opened with ?nocss wears none
  const bare = await opened(`${url}/settings/appearance?nocss`);
  await bare.locator('.own-style').waitFor();
  const without = await panel(bare);
  expect(`no sheet in a window opened with ?nocss, got ${JSON.stringify(without)}`, without.worn === null && without.perspective === 'none');
  expect('Settings in that window to say it leaves it out', (await bare.locator('.own-style').innerText()).includes('This window leaves it out'));
  await bare.screenshot({ path: `${out}/ownstyle-5-nocss.png` });
  await bare.close();

  // ---- switched off from the command line: off every open page at once, and on again
  const off = (await cli('part', 'css', 'off')).stdout;
  expect(`the command to say it is off, got ${off}`, off.includes('switched off'));
  await page.waitForFunction(() => !document.getElementById('own-style') && getComputedStyle(document.querySelector('.sidebar')).perspective === 'none');
  await line.getByRole('radio', { name: 'Off', checked: true }).waitFor();
  await page.screenshot({ path: `${out}/ownstyle-6-off.png` });
  // And on again from Settings.
  await line.getByRole('radio', { name: 'On' }).click();
  await page.waitForFunction(() => getComputedStyle(document.querySelector('.sidebar')).perspective === '420px');
  expect('switched on and off with no reload', await page.evaluate(() => window.notReloaded === true));

  // ---- what it asks for elsewhere leaves nothing; what it names beside it is drawn
  const asking = [
    '@import url("https://example.com/more.css");',
    '@font-face { font-family: "Far"; src: url(https://example.com/far.woff2) format("woff2"); }',
    '.sidebar .nav-item { font-family: "Far", sans-serif; }',
    '.sidebar .brand { background-image: url(https://example.com/far.png); cursor: url(https://example.com/far.cur), auto; }',
    '.rail { mask-image: url(//example.com/far-mask.svg); }',
    '.sidebar .panel-head { filter: url(https://example.com/far.svg#glow); border-image: url(https://example.com/edge.png) 30; }',
    '.sidebar .nav { background: url(grid.png) repeat; }',
  ].join('\n');
  const besides = [];
  page.on('response', (answer) => {
    if (answer.url().includes('/api/parts/style/file?path=styles/grid.png')) besides.push(answer.status());
  });
  await page.goto(url);
  await page.getByRole('navigation', { name: 'Resources' }).getByText('Shelf 01', { exact: true }).first().waitFor();
  await written(SHEET, `${asking}\n${hud}`);
  await page.waitForFunction(() => getComputedStyle(document.querySelector('.sidebar .nav')).backgroundImage.includes('/api/parts/style/file'));
  // What is drawn of it is drawn, and anything fetched has been asked for: the picture beside it has been answered.
  await page.waitForFunction(() => performance.getEntriesByType('resource').some((one) => one.name.includes('path=styles/grid.png')));
  await page.locator('.sidebar').screenshot({ path: `${out}/ownstyle-7-asking-elsewhere.png` });
  expect(`nothing asked of anywhere but the daemon, got ${elsewhere.join(', ')}`, elsewhere.length === 0);
  expect(`the picture beside the sheet drawn, got ${besides.join(', ')}`, besides.includes(200));
  console.log(`ownstyle: refused by the page's policy: ${refused.length} (${[...new Set(refused.map((one) => one.match(/'([^']+)'/)?.[1] ?? one.slice(0, 60)))].join(', ')})`);
  expect(`the page's policy to have refused what was asked elsewhere, got ${refused.length} refusals`, refused.length > 0);

  // ---- for whoever writes such a sheet: a perspective in each row's own transform reaches the row, where one on
  // the panel does not (the list between them scrolls, and what scrolls draws what is in it flat)
  await written(SHEET, hud.replaceAll('transform: translateX(', 'transform: perspective(420px) translateX(').replaceAll('transform: none;', 'transform: perspective(420px);'));
  await page.waitForFunction(() => document.getElementById('own-style')?.textContent.includes('perspective(420px) translateX'));
  const deep = await page.evaluate(() => {
    const box = document.querySelector('.sidebar .nav').getBoundingClientRect();
    const top = [...document.querySelectorAll('.sidebar :is(.nav-row, .nav-line):not(:has(.nav-row, .nav-line))')].find((row) => row.getBoundingClientRect().top >= box.top && row.getBoundingClientRect().height > 0);
    return { drawn: Math.round(top.getBoundingClientRect().width), laid: top.offsetWidth };
  });
  console.log(`ownstyle: with a perspective in each row's transform, a row at the top ${JSON.stringify(deep)}`);
  await page.locator('.sidebar').screenshot({ path: `${out}/ownstyle-8-panel-own-perspective-dark.png` });
  expect(`no error on the page, got ${problems.join('; ')}`, problems.length === 0);
} catch (error) {
  failed = error;
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('ownstyle: the sheet worn live, changed live, left out with ?nocss, switched off and on, and nothing asked of elsewhere');
