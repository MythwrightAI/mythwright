// What the checks of keys everywhere share (`keyspanes`, `keystree`,
// `keysboard`, `keysgrid`, `keysmenus`): a daemon of their own, a browser,
// a page signed in, and the walk itself held to keys alone.
//
// A walk is armed once the page is signed in: from then on any press,
// movement or wheel of the pointer the page hears fails the check, at the
// step that needed it (`keysOnly`). Every step is named (`step`), so that
// a failure says which. Where the keyboard is, is asked of the page
// (`where`): the pane it is in and what it is, and the ring it wears is
// read from its computed style and held to the one ring (`--ring`, a
// strong neutral), at least two pixels and solid (`ringed`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
export const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');

/** A daemon of the check's own, with a home and data under `out`; `cli` runs the command line against it. */
export async function factory(name) {
  const data = join(out, `${name}-data`);
  const home = join(out, `${name}-home`);
  await mkdir(out, { recursive: true });
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
  await mkdir(home, { recursive: true });
  const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
  const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
  endsWithThis(daemon);
  const url = await saysWhere(daemon);
  const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  return { url, cli, home, stop: () => daemon.kill() };
}

export async function browser() {
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  return chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
}

/** Every press, movement and wheel of the pointer the page hears, kept while a walk is armed. */
function pointerGuard() {
  const heard = [];
  window.__pointerHeard = heard;
  window.__walking = false;
  for (const kind of ['pointerdown', 'pointerup', 'pointermove', 'mousedown', 'mouseup', 'mousemove', 'wheel', 'dblclick', 'auxclick']) {
    window.addEventListener(
      kind,
      (event) => {
        if (window.__walking && event.isTrusted) heard.push(`${kind} on ${event.target?.tagName ?? '?'}.${event.target?.className ?? ''}`);
      },
      true,
    );
  }
  // A click the browser makes of a key (Enter or Space on a button) has no pointer: its detail is 0.
  window.addEventListener(
    'click',
    (event) => {
      if (window.__walking && event.isTrusted && event.detail > 0) heard.push(`click on ${event.target?.tagName ?? '?'}`);
    },
    true,
  );
}

/**
 * A page of `scheme` at `width`, signed in as Ada and armed: what follows is done by keys alone. `local` is what the
 * browser keeps before the page loads (a remembered side panel).
 */
export async function signedIn(chrome, url, { scheme = 'dark', width = 1360, height = 860, problems = [] } = {}) {
  const context = await chrome.newContext({ viewport: { width, height }, colorScheme: scheme });
  await context.addInitScript(pointerGuard);
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByLabel('Password').press('Enter');
  await page.locator('.rail').waitFor({ state: 'attached' });
  await page.evaluate(() => (window.__walking = true));
  return page;
}

/** Fails where the pointer was heard since the walk was armed, naming the step that needed it. */
export async function keysOnly(page, step) {
  const heard = await page.evaluate(() => window.__pointerHeard.splice(0));
  if (heard.length > 0) throw new Error(`${step} needed the pointer: ${heard.slice(0, 3).join('; ')}`);
}

/** Runs a named step, and says its name where it fails, and where the pointer was needed for it. */
export async function step(page, name, work) {
  try {
    await work();
  } catch (err) {
    throw new Error(`${name}: ${err.message}`);
  }
  await keysOnly(page, name);
}

export const expect = (what, ok) => {
  if (!ok) throw new Error(`expected ${what}`);
};

/** Two frames, for what a key changed to be drawn. */
export const frames = (page) => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));

/** Where the keyboard is: the pane, the element (tag, classes, label, words) and its ring as drawn. */
export const where = (page) =>
  page.evaluate(() => {
    const at = document.activeElement;
    if (!at || at === document.body) return { pane: null, what: 'body' };
    const pane = at.closest('.rail') ? 'rail' : at.closest('.sidebar') ? 'side' : at.closest('.panes > .tabs') ? 'tabs' : at.closest('.main > .drawer') ? 'drawer' : at.closest('.panes > .view') ? 'page' : at.closest('.row-menu') ? 'menu' : at.closest('[role="dialog"]') ? 'dialog' : 'elsewhere';
    const style = getComputedStyle(at);
    const probe = document.createElement('span');
    probe.style.color = 'var(--ring)';
    document.body.append(probe);
    const ring = getComputedStyle(probe).color;
    probe.remove();
    return {
      pane,
      what: `${at.tagName.toLowerCase()}.${[...at.classList].join('.')}`,
      label: at.getAttribute('aria-label') ?? '',
      text: (at.textContent ?? '').trim().slice(0, 60),
      name: (at.querySelector('.truncate, strong')?.textContent ?? at.textContent ?? '').trim().slice(0, 60),
      card: at.closest('[data-card]')?.getAttribute('data-card') ?? null,
      editable: at.isContentEditable,
      ring: { style: style.outlineStyle, width: parseFloat(style.outlineWidth), color: style.outlineColor, wanted: ring, visible: at.matches(':focus-visible') },
    };
  });

/** Holds where the keyboard is to wearing the one ring: the strong neutral (`--ring`), solid, two pixels at least, and only by keys. */
export function ringed(now, step) {
  expect(`${step}: the keyboard somewhere, got ${now.what}`, now.pane !== null);
  // A box written in is marked by its own edge, as it is whether a key or the pointer put the caret there.
  if (/^(input|textarea|select)\b/.test(now.what) || now.editable) return;
  const ring = now.ring;
  expect(`${step}: ${now.what} to wear the ring (${ring.wanted}), got ${ring.style} ${ring.width}px ${ring.color}${ring.visible ? '' : ', not :focus-visible'}`, ring.visible && ring.style === 'solid' && ring.width >= 2 && ring.color === ring.wanted);
}

/** Presses `key` until `ok` holds of where the keyboard is, at most `most` times: by keys alone, so reached or failed. */
export async function pressUntil(page, key, ok, what, most = 40) {
  for (let n = 0; n < most; n += 1) {
    const now = await where(page);
    if (ok(now)) return now;
    await page.keyboard.press(key);
  }
  const now = await where(page);
  if (ok(now)) return now;
  throw new Error(`${key} pressed ${most} times did not reach ${what}; the keyboard is on ${now.what} "${now.label || now.text}"`);
}

/** Turns Vim mode on or off for Ada, as the command line does, and reads the page again for it. */
export async function vim(cli, on) {
  await cli('keymap', 'vim', on ? 'on' : 'off');
}
