// A drawer and a Tools panel open and close lightly (card 874; the owner, 2026-12-03: "i just want the transition to
// feel light and flowery", and "im backtracking on the drawer scaling the rest of the content"), read off the
// animations the page asks for and every frame it draws, never a wait for a time.
//
//   DAEMON=../target/debug/factory node scripts/lightly.mjs [out-dir]
//
// Ada's shop has a table of stock and a channel, yard. A row of the stock opened, its drawer comes in a short way from
// the right (no more than 41 px) and faded in, by its transform and its opacity alone, in about a fifth of a second,
// eased softly: frame by frame it never grows fainter nor goes back the way it came, and the page beside it is laid out
// once, at its new width, in the first frame and never again while the drawer comes: it does not follow the drawer's
// edge. That page settles lightly as it is laid out, faded a little and back by its opacity alone, over before the
// drawer is at rest. Put away, the drawer's still copy goes out the same short way, faded, a little quicker, the page
// settling the same. The stock's Tools panel, opened by its gear and put away by its », and yard's Tools panel, opened
// and put away by the channel's button, do the same, the table's page and the channel's text settling beside them.
// Where less movement is asked for, nothing of it moves or fades, and each is at rest at once. Pictures of each on its
// way, held a third of its time in. `SCHEME=light` for the light theme; the environment variables are those of
// walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { DRAWER_AT_REST, TOOLS_AT_REST } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `lightly-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

const STOCK = blueprint({
  name: 'stock',
  description: 'A table of stock.',
  holds: ['projects', 'board'],
  steps: [{ key: 'stock', do: 'collection.ensure', with: { name: 'stock', fields: { title: { type: 'text', required: true }, status: { type: 'choice', of: ['todo', 'doing', 'done'] }, points: { type: 'number' } } } }],
});

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** What moves each panel, and what is beside it: the drawer and the page's view, a Tools panel and its page or channel. */
const PANELS = {
  drawer: { coming: '.main > .drawer', leaving: '.drawer-leaving', beside: '.panes > .view:not([hidden])' },
  table: { coming: '.table-with > .table-tools', leaving: '.table-tools-leaving', beside: '.table-with > .table-main' },
  channel: { coming: '.channel > .context', leaving: '.context-leaving', beside: '.channel > .split' },
};

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, home, STOCK);
  await cli('apply', 'stock', '--project', 'shop');
  for (const [title, status, points] of [['Crates', 'doing', 5], ['Shelving', 'todo', 9]]) await cli('record', 'add', 'shop', 'stock', `title=${title}`, `status=${status}`, `points=${points}`);
  await cli('channel', 'create', 'yard', '--project', 'shop');
  for (let n = 1; n <= 12; n += 1) await cli('post', 'yard', `A line about the yard, number ${n}, long enough to wrap again when the room beside it changes.`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };

  /**
   * A page signed in at the stock, which notes, the moment each panel or still copy is put on the page, what moves it
   * and what moves the page beside it, and then reads every frame until it is at rest or gone: its opacity, how far
   * it is moved, and the box of what is beside it.
   */
  const signedIn = async (how = {}) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme, ...how });
    await context.addInitScript((panels) => {
      window.noted = [];
      const of = (one) => {
        const [moving] = one.getAnimations();
        if (!moving) return { name: 'none' };
        const timing = moving.effect.getComputedTiming();
        const frames = moving.effect.getKeyframes();
        const moved = [...new Set(frames.flatMap((frame) => Object.keys(frame)))].filter((key) => !['offset', 'computedOffset', 'easing', 'composite'].includes(key)).sort();
        return { name: moving.animationName, took: timing.duration, eased: frames[0]?.easing, backwards: timing.direction === 'reverse', moved };
      };
      const follow = (kind, way, one) => {
        const beside = document.querySelector(panels[kind].beside);
        const note = { kind, way, panel: of(one), beside: beside ? of(beside) : { name: 'gone' }, rested: 'rest' in one.dataset, frames: [] };
        window.noted.push(note);
        const frame = () => {
          const there = one.isConnected;
          const box = document.querySelector(panels[kind].beside)?.getBoundingClientRect();
          const shown = there ? getComputedStyle(one) : null;
          const moved = shown && shown.transform !== 'none' ? new DOMMatrixReadOnly(shown.transform).m41 : 0;
          note.frames.push({ opacity: shown ? Number(shown.opacity) : null, moved, beside: box ? [Math.round(box.left * 2) / 2, Math.round(box.width * 2) / 2] : null });
          const moving = there && one.getAnimations().length > 0;
          if ((moving || note.frames.length < 2) && note.frames.length < 240) requestAnimationFrame(frame);
          else note.done = true;
        };
        // Read from the first frame drawn after it was put on the page: what the page is is what is drawn.
        requestAnimationFrame(frame);
      };
      const seen = new MutationObserver((changes) => {
        for (const change of changes) {
          for (const one of change.addedNodes) {
            if (!(one instanceof HTMLElement)) continue;
            for (const [kind, at] of Object.entries(panels)) {
              if (one.matches(at.coming)) follow(kind, 'coming', one);
              else if (one.matches(at.leaving)) follow(kind, 'leaving', one);
            }
          }
        }
      });
      addEventListener('DOMContentLoaded', () => seen.observe(document.body, { childList: true, subtree: true }));
    }, PANELS);
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}/#/table/shop/stock`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.view:not([hidden]) table.grid tbody tr[data-row]').first().waitFor();
    return page;
  };
  /** What was noted of the `way` of `kind`, once every frame of it has been read. */
  const noted = async (page, kind, way) => {
    await page.waitForFunction(([kind, way]) => window.noted.some((one) => one.kind === kind && one.way === way && one.done), [kind, way]);
    return page.evaluate(([kind, way]) => window.noted.findLast((one) => one.kind === kind && one.way === way), [kind, way]);
  };
  const forget = (page) => page.evaluate(() => (window.noted = []));
  /** Holds what moves `selector` a third of its way, for a picture, and plays it on after. */
  const pictured = async (page, selector, name) => {
    const held = await page.evaluate((selector) => {
      const one = document.querySelector(selector);
      const [moving] = one?.getAnimations() ?? [];
      if (!moving) return false;
      moving.pause();
      moving.currentTime = moving.effect.getComputedTiming().duration / 3;
      return true;
    }, selector);
    if (held) await page.screenshot({ path: `${out}/lightly-${name}-${scheme}.png` });
    await page.evaluate((selector) => document.querySelector(selector)?.getAnimations().forEach((one) => one.play()), selector);
  };

  /** Holds one coming or going to the light motion: what moves it, frame by frame, and the page beside it. */
  const light = (what, note) => {
    const said = JSON.stringify({ ...note, frames: note.frames.length });
    const coming = note.way === 'coming';
    expect(`${what}: moved by where it is drawn and how clearly it is seen and nothing else, eased softly, ${coming ? 'in about a fifth of a second' : 'a little quicker going'}, got ${said}`, note.panel.name === 'drawer-in' && note.panel.moved.join() === 'opacity,transform' && note.panel.eased === 'cubic-bezier(0.2, 0.8, 0.2, 1)' && note.panel.backwards === !coming && (coming ? note.panel.took >= 200 && note.panel.took <= 240 : note.panel.took >= 160 && note.panel.took <= 200));
    expect(`${what}: not at rest on its way, got ${said}`, !note.rested);
    const seen = note.frames.filter((one) => one.opacity !== null);
    expect(`${what}: frames read on its way, got ${seen.length}`, seen.length >= 2);
    const steps = seen.slice(1).map((one, at) => [one.opacity - seen[at].opacity, one.moved - seen[at].moved]);
    // Coming, it grows clearer and comes nearer; going, fainter and further; never back.
    const ok = coming ? steps.every(([fade, move]) => fade >= -0.001 && move <= 0.5) : steps.every(([fade, move]) => fade <= 0.001 && move >= -0.5);
    expect(`${what}: ${coming ? 'clearer and nearer' : 'fainter and further'} frame by frame, got ${JSON.stringify(seen.map((one) => [one.opacity.toFixed(2), one.moved.toFixed(1)]))}`, ok);
    expect(`${what}: never more than the short way from where it rests, got ${JSON.stringify(seen.map((one) => one.moved.toFixed(1)))}`, seen.every((one) => one.moved >= -0.5 && one.moved <= 41));
    // The page beside it is laid out once, at the width it has now, and does not follow the panel's edge.
    const boxes = note.frames.map((one) => JSON.stringify(one.beside));
    expect(`${what}: the page beside it laid out once and not again while it moves, got ${[...new Set(boxes)].join(' ')}`, new Set(boxes).size === 1);
    expect(`${what}: the page beside it settling lightly, by its opacity alone, over before the panel is at rest, got ${said}`, note.beside.name === 'settle' && note.beside.moved.join() === 'opacity' && note.beside.took <= note.panel.took);
  };

  const page = await signedIn();

  // ── A row's drawer ──
  const crates = page.locator('.view:not([hidden]) tr[data-row="shop-stock-1"]');
  await crates.hover();
  await crates.locator('.grid-open').click();
  light('a row’s drawer opened', await noted(page, 'drawer', 'coming'));
  await page.locator(DRAWER_AT_REST).waitFor();
  await forget(page);
  await page.locator('.drawer .drawer-fold').click();
  light('a row’s drawer put away', await noted(page, 'drawer', 'leaving'));
  await page.locator('.drawer-leaving').waitFor({ state: 'detached' });

  // ── The table's Tools panel, by its gear and its » ──
  await forget(page);
  const gear = page.locator('.view:not([hidden]) .view-head .head-acts').locator('.head-tool');
  await gear.click();
  light('the table’s Tools panel opened', await noted(page, 'table', 'coming'));
  await page.locator('.table-tools[data-rest]').waitFor();
  await forget(page);
  await page.locator('.table-tools').getByRole('button', { name: 'Close the tools panel' }).click();
  light('the table’s Tools panel put away', await noted(page, 'table', 'leaving'));
  await page.locator('.table-tools-leaving').waitFor({ state: 'detached' });

  // Pictures of each on its way, held a third of its time in.
  await crates.hover();
  await crates.locator('.grid-open').click();
  await page.locator('.main > .drawer').waitFor();
  await pictured(page, '.main > .drawer', 'drawer-coming');
  await page.locator(DRAWER_AT_REST).waitFor();
  await page.locator('.drawer .drawer-fold').click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  await page.locator('.drawer-leaving').waitFor({ state: 'detached' });
  await gear.click();
  await page.locator('.table-tools').waitFor();
  await pictured(page, '.table-tools', 'tools-coming');
  await page.locator('.table-tools[data-rest]').waitFor();
  await page.screenshot({ path: `${out}/lightly-tools-at-rest-${scheme}.png` });
  await page.locator('.table-tools').getByRole('button', { name: 'Close the tools panel' }).click();
  await page.locator('.table-tools-leaving').waitFor({ state: 'detached' });

  // ── yard's Tools panel, by the channel's button ──
  await page.evaluate(() => (location.hash = ''));
  await unfoldChannels(page);
  const nav = page.getByRole('navigation', { name: 'Channels' });
  if ((await nav.count()) === 0) await page.locator('.rail').getByRole('button', { name: 'Channels', exact: true }).click();
  await nav.getByText('yard', { exact: true }).click();
  await page.getByRole('heading', { name: '# yard' }).waitFor();
  await page.locator('.messages .message').first().waitFor();
  if ((await page.locator('.channel > .context').count()) > 0) {
    await page.getByRole('button', { name: 'Collapse the tools panel' }).click();
    await page.locator('.context-leaving').waitFor({ state: 'detached' });
  }
  await forget(page);
  await page.getByRole('button', { name: 'Expand the tools panel' }).click();
  light('yard’s Tools panel opened', await noted(page, 'channel', 'coming'));
  await page.locator(TOOLS_AT_REST).waitFor();
  await forget(page);
  await page.getByRole('button', { name: 'Collapse the tools panel' }).click();
  light('yard’s Tools panel put away', await noted(page, 'channel', 'leaving'));
  await page.locator('.context-leaving').waitFor({ state: 'detached' });
  await page.getByRole('button', { name: 'Expand the tools panel' }).click();
  await page.locator('.channel > .context').waitFor();
  await pictured(page, '.channel > .context', 'channel-coming');
  await page.locator(TOOLS_AT_REST).waitFor();

  // ── Less movement asked for: nothing moves or fades, and each is at rest at once ──
  const still = await signedIn({ reducedMotion: 'reduce' });
  const stillRow = still.locator('.view:not([hidden]) tr[data-row="shop-stock-1"]');
  await stillRow.hover();
  await stillRow.locator('.grid-open').click();
  const drawerStill = await noted(still, 'drawer', 'coming');
  expect(`where less movement is asked for, the drawer and the page beside it moved by nothing, got ${JSON.stringify(drawerStill)}`, drawerStill.panel.name === 'none' && drawerStill.beside.name !== 'settle' && !(drawerStill.beside.moved ?? []).includes('opacity') && drawerStill.frames.every((one) => one.opacity === 1 && one.moved === 0));
  await still.locator(DRAWER_AT_REST).waitFor();
  await still.locator('.drawer .drawer-fold').click();
  await still.locator('.drawer').waitFor({ state: 'detached' });
  expect('where less movement is asked for, no copy of the drawer going out', (await still.locator('.drawer-leaving').count()) === 0);
  await still.locator('.view:not([hidden]) .view-head .head-acts').locator('.head-tool').click();
  const toolsStill = await noted(still, 'table', 'coming');
  expect(`where less movement is asked for, the Tools panel and the page beside it moved by nothing, got ${JSON.stringify(toolsStill)}`, toolsStill.panel.name === 'none' && toolsStill.beside.name !== 'settle' && !(toolsStill.beside.moved ?? []).includes('opacity'));

  if (problems.length) throw new Error(`the page reported errors: ${problems.join(' | ')}`);
  console.log(`lightly: a drawer, a table's Tools panel and a channel's come and go lightly, the page beside each laid out once and settling; nothing moves where less movement is asked for (${scheme})`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill();
  await rm(data, { recursive: true, force: true });
  await rm(home, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
