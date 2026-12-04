// The Add column popover in today's look (card 884; the owner, 2026-12-03:
// "this probably needs to be reviewed and revised to match current
// styling").
//
//   DAEMON=../target/debug/factory node scripts/colformlook.mjs [out-dir]
//
// Shop has a table, Builds. Its `+` after the last head opens the form a
// column is added by, made a Button. Held here, by the page's computed
// styles and the boxes:
//
//   - the panel is drawn as the side panel's menus are (ground, edge,
//     corners, shadow), and its kinds are lines of those menus: as tall,
//     as far in, their icons in the same grey, the chosen one ticked and
//     no line in the accent;
//   - every field and select in it (the column's name, the words on the
//     button, what it opens, where it opens) is the field the client has
//     everywhere (card 854): one height, edge, ground, corners and size of
//     text, as a field put beside them for the measure;
//   - Opens and Does are the client's segmented control (`.pills`), the
//     one pressed on the control's ground with no edge of its own;
//   - every label and the line at its foot are one size, in the faint grey;
//   - Add column is the client's primary button, as tall as a field;
//   - its parts stand on the client's grid: the fields as wide as each
//     other, at one inset from the panel's edges.
//
// Run with SCHEME=light too (`colformlook-*.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfold } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `colformlook-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

const TABLES = blueprint({
  name: 'shop-builds',
  holds: ['projects'],
  steps: [{ key: 'builds', do: 'collection.ensure', with: { name: 'builds', fields: { title: { type: 'text', required: true }, log: { type: 'text' }, state: { type: 'text' } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--bare');
  await loaded(cli, home, TABLES);
  await cli('apply', 'shop-builds', '--project', 'shop');
  await cli('record', 'add', 'shop', 'builds', 'title=Cart', 'log=target/cart.log');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, colorScheme: scheme });
  const page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const rail = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  await rail.waitFor();
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfold(page, 'Shop');
  await resourcesOf(page).getByRole('button', { name: 'Builds', exact: true }).click();
  await page.locator('.view-head h1', { hasText: 'Shop builds' }).waitFor();
  await page.locator('.split table.grid tbody tr[data-row]').first().waitFor();
  await page.getByRole('button', { name: 'Add a column', exact: true }).click();
  const form = page.locator('.headmenu.colform');
  await form.waitFor();
  const shot = async (name) => {
    const box = await form.boundingBox();
    await page.screenshot({ path: `${out}/colformlook-${name}-${scheme}.png`, clip: { x: box.x - 16, y: box.y - 16, width: box.width + 32, height: box.height + 32 } });
  };
  await shot('text');
  await form.getByLabel('What the column is called').fill('Process logs');
  await form.getByRole('menuitemradio', { name: 'Button' }).click();
  await form.getByLabel('What it opens').waitFor();
  await shot('button');
  await form.getByRole('button', { name: 'Does', exact: true }).click();
  await form.getByLabel('What to do').waitFor();
  await shot('does');
  await form.getByRole('button', { name: 'Opens', exact: true }).click();
  await form.getByLabel('What it opens').waitFor();
  await page.evaluate(() => document.activeElement?.blur());
  await page.mouse.move(1200, 800);
  const look = await form.evaluate((panel) => {
    const css = (el) => getComputedStyle(el);
    const pick = (el, keys) => Object.fromEntries(keys.map((key) => [key, css(el)[key]]));
    const probe = (html, inside = document.body) => {
      const holder = document.createElement('div');
      holder.innerHTML = html;
      const made = holder.firstElementChild;
      inside.appendChild(made);
      return made;
    };
    // The side panel's menu, the client's field, its segmented control and its primary button, put beside for the measure.
    const menu = probe('<div class="row-menu" role="menu" style="left:-999px;top:0"><button type="button"><span class="menu-sign"><svg width="14" height="14"></svg></span><span>Text</span></button></div>');
    const field = probe('<input type="text" aria-label="measure">', panel.querySelector('.buttonform'));
    const pills = probe('<div class="pills" style="position:fixed;left:-999px"><button type="button" aria-pressed="true">A</button><button type="button" aria-pressed="false">B</button></div>');
    const primary = probe('<button type="button" class="primary" style="position:fixed;left:-999px">Add</button>');
    const accent = css(primary).backgroundColor;
    const faint = (() => {
      const one = probe('<span style="color:var(--faint)"></span>');
      const said = css(one).color;
      one.remove();
      return said;
    })();
    const FRAME = ['backgroundColor', 'borderTopColor', 'borderTopWidth', 'borderTopLeftRadius', 'boxShadow'];
    const FIELD = ['height', 'borderTopColor', 'borderTopWidth', 'backgroundColor', 'borderTopLeftRadius', 'fontSize', 'paddingLeft', 'fontWeight'];
    const named = (label) => panel.querySelector(`[aria-label="${label}"]`);
    const fields = ['What the column is called', 'Words on the button', 'What it opens', 'Where it opens'].map((label) => ({ label, look: pick(named(label), FIELD), box: named(label).getBoundingClientRect() }));
    const line = panel.querySelector('.headmenu-line');
    const ways = panel.querySelector('.buttonform-ways');
    const [pressed, unpressed] = [ways.querySelector('[aria-pressed="true"]'), ways.querySelector('[aria-pressed="false"]')];
    const add = [...panel.querySelectorAll('button')].find((one) => one.textContent.trim() === 'Add column');
    const said = [...panel.querySelectorAll('.buttonform label > span, .colform-foot .faint')].map((one) => ({ words: one.textContent, size: css(one).fontSize, color: css(one).color }));
    const inner = panel.getBoundingClientRect().left + panel.clientLeft;
    const orange = [...panel.querySelectorAll('*')].filter((one) => one !== add && !add.contains(one) && (css(one).color === accent || css(one).backgroundColor === accent || css(one).borderTopColor === accent)).map((one) => one.className || one.tagName);
    const out = {
      frame: [pick(panel, FRAME), pick(menu, FRAME)],
      line: [{ height: line.getBoundingClientRect().height, padding: css(line).paddingLeft, icon: css(line.querySelector('svg')).color }, { height: menu.querySelector('button').getBoundingClientRect().height, padding: css(menu.querySelector('button')).paddingLeft, icon: css(menu.querySelector('.menu-sign')).color }],
      fields: fields.map((one) => ({ label: one.label, same: JSON.stringify(one.look) === JSON.stringify(pick(field, FIELD)), look: one.look })),
      measure: pick(field, FIELD),
      grid: fields.map((one) => ({ label: one.label, inset: Math.round(one.box.left - inner), width: Math.round(one.box.width) })),
      ways: {
        track: [pick(ways, ['backgroundColor', 'borderTopColor', 'borderTopWidth', 'borderTopLeftRadius']), pick(pills, ['backgroundColor', 'borderTopColor', 'borderTopWidth', 'borderTopLeftRadius'])],
        pressed: [pick(pressed, ['backgroundColor', 'color', 'boxShadow', 'borderTopWidth']), pick(pills.querySelector('[aria-pressed="true"]'), ['backgroundColor', 'color', 'boxShadow', 'borderTopWidth'])],
        unpressed: [pick(unpressed, ['backgroundColor', 'color', 'borderTopWidth']), pick(pills.querySelector('[aria-pressed="false"]'), ['backgroundColor', 'color', 'borderTopWidth'])],
      },
      said,
      faint,
      add: { primary: add.classList.contains('primary'), background: css(add).backgroundColor, height: add.getBoundingClientRect().height, measure: primary.getBoundingClientRect().height },
      accent,
      orange,
    };
    for (const one of [menu, field, pills, primary]) one.remove();
    return out;
  });
  const same = (pair) => JSON.stringify(pair[0]) === JSON.stringify(pair[1]);
  expect(`the panel drawn as the side panel's menus, got ${JSON.stringify(look.frame)}`, same(look.frame));
  expect(`its kinds as the side panel's menu lines, got ${JSON.stringify(look.line)}`, same(look.line));
  expect(`every field and select the client's one field, got ${JSON.stringify(look.fields.filter((one) => !one.same))} against ${JSON.stringify(look.measure)}`, look.fields.every((one) => one.same));
  expect(`the fields at one inset and one width, 8 px in, got ${JSON.stringify(look.grid)}`, look.grid.every((one) => one.inset === 8 && Math.abs(one.width - look.grid[0].width) <= 1));
  expect(`Opens and Does the client's segmented control, got ${JSON.stringify(look.ways)}`, same(look.ways.track) && same(look.ways.pressed) && same(look.ways.unpressed));
  expect(`its labels and its foot one size in the faint grey, got ${JSON.stringify(look.said)} (faint ${look.faint})`, look.said.length >= 4 && look.said.every((one) => one.size === look.said[0].size && one.color === look.faint));
  expect(`Add column the primary button as tall as the client's, got ${JSON.stringify(look.add)}`, look.add.primary && look.add.background === look.accent && Math.abs(look.add.height - look.add.measure) <= 0.5);
  expect(`nothing else in the accent, got ${JSON.stringify(look.orange)}`, look.orange.length === 0);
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
