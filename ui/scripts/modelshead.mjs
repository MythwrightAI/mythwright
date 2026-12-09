// An extension's Models head (card 1160; the owner, 2026-12-08: "Models" sat low on a line of its own, "as the program
// itself lists them" high beside it, and Ask again at a third height): the title and its note on one baseline, the note
// smaller and muted after the title as other section heads have it, and Ask again on the head's middle.
//
//   DAEMON=../target/debug/factory node scripts/modelshead.mjs [out-dir]
//
// A package of agents of the check's own is installed, its program a stand-in that is there, so that it can be asked
// and Ask again is offered; its models are written in it. Its page is opened at 1280 and at 390 wide: the title's and
// the note's (first line's) baselines within 2 px of each other (at 390, where the note goes under the title, its left edge on the
// title's, within 1 px), and the middle of Ask again within 1 px of the middle of the head's line it stands on. No
// package that comes with the program is named here (the `providers` gate). Pictures are `modelshead-<width>.png`. The
// environment variables are those of walkthrough.mjs; several may run at once.

import { execFile, spawn } from 'node:child_process';
import { chmod, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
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
const own = `modelshead-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(join(home, 'listed'), { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

// The stand-in is never started here: it is there, so that the package is ready and its models can be asked again.
const program = join(home, 'listed.sh');
await writeFile(program, '#!/bin/sh\ncat >/dev/null\necho Done.\n');
await chmod(program, 0o755);
await writeFile(
  join(home, 'listed', 'extension.yaml'),
  `extension: listed
title: Listed
description: A stand-in whose models are written out.
agent:
  program: ${program}
  input: \${ turn.prompt }
  output:
    - when: \${ true }
      reply: \${ line }
  models:
    list:
      - { id: small-1, label: Small, note: Quick and cheap, default: true }
      - { id: large-1, label: Large, note: Slower and more careful }
`,
);

/** The boxes of the Models head: its line, the title's and the note's, each with where its baseline is, and Ask again's. */
const measured = (page) =>
  page.evaluate(() => {
    const head = [...document.querySelectorAll('.view:not([data-away]) .panel-head')].find((one) => one.querySelector('h2')?.textContent === 'Models');
    if (!head) return null;
    // Where the first line of a text stands: an empty inline box laid on its baseline before it, read and taken away.
    const baseline = (el) => {
      const mark = document.createElement('span');
      mark.style.cssText = 'display:inline-block;width:0;height:0;vertical-align:baseline';
      el.prepend(mark);
      const at = mark.getBoundingClientRect().bottom;
      mark.remove();
      return at;
    };
    const box = (el) => {
      const r = el.getBoundingClientRect();
      return { top: r.top, bottom: r.bottom, left: r.left, right: r.right, middle: (r.top + r.bottom) / 2 };
    };
    const title = head.querySelector('h2');
    const note = [...head.children].find((one) => one !== title && one.tagName !== 'BUTTON' && /as the program itself lists them/.test(one.textContent));
    const again = [...head.querySelectorAll('button')].find((one) => one.textContent.trim() === 'Ask again');
    const style = (el) => getComputedStyle(el);
    return {
      head: box(head),
      title: { ...box(title), baseline: baseline(title), size: parseFloat(style(title).fontSize) },
      note: note && { ...box(note), baseline: baseline(note), size: parseFloat(style(note).fontSize), colour: style(note).color, titleColour: style(title).color },
      again: again && box(again),
    };
  });

let failed = null;
let browser = null;
let last = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('package', 'add', join(home, 'listed'));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  // What the boxes miss at each width is gathered, so that a picture is taken at both before the check fails.
  const missed = [];
  const held = (what, ok) => {
    if (!ok) missed.push(what);
  };
  for (const [width, height] of [
    [1280, 860],
    [390, 844],
  ]) {
    const phone = width < 500;
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme, ...(phone ? { hasTouch: true, isMobile: true } : {}) });
    const page = await context.newPage();
    last = page;
    const problems = [];
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/packages/listed`);
    const models = page.locator('.view:not([data-away]) .panel', { has: page.getByRole('heading', { name: 'Models', exact: true }) });
    await models.getByRole('button', { name: 'Ask again', exact: true }).waitFor();
    await models.getByText('Large', { exact: true }).waitFor();
    await models.scrollIntoViewIfNeeded();
    await page.screenshot({ path: `${out}/modelshead-${width}.png` });
    const at = await measured(page);
    const said = `at ${width}: ${JSON.stringify(at)}`;
    expect(`the note beside the title, ${said}`, at?.note);
    held(`the note smaller than the title, ${said}`, at.note.size < at.title.size);
    const under = at.note.top >= at.title.bottom - 0.5;
    if (under) {
      held(`where the note is under the title (only on a narrow window), its left edge on the title's within 1 px, ${said}`, phone && Math.abs(at.note.left - at.title.left) <= 1);
    } else {
      held(`the title's and the note's baselines within 2 px, ${said}`, Math.abs(at.note.baseline - at.title.baseline) <= 2);
    }
    // Ask again stands on the middle of the line it is on: the head's, or where the note is under the title, the title's.
    const line = under ? at.title.middle : at.head.middle;
    held(`the middle of Ask again within 1 px of the middle of its line (${line.toFixed(1)}), ${said}`, Math.abs(at.again.middle - line) <= 1);
    expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
    await context.close();
  }
  expect(missed.join('; and '), missed.length === 0);
} catch (error) {
  failed = error;
  await last?.screenshot({ path: `${out}/modelshead-failed.png` }).catch(() => {});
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
console.log(`modelshead: all good; pictures in ${out}`);
