// A diagram wider than the reading column, read and written in place
// (`views/diagram.tsx`, `diagramWidth` in `diagrams.ts`; in the editor by
// `write/drawn.ts`). One up to 1.6 times as wide as the column is made as
// small as the column, its words still read so: the whole of it inside the
// column at 1440 px, no node of it cut off, nothing to scroll. One wider is
// drawn as large as it was, opened at its left edge, its first node whole,
// with the shade only at its right, where there is more; scrolled to its
// end, the shade only at its left. At 390 px the first is wider than 1.6
// times the column too, and is opened at its left edge the same way.
//
//   DAEMON=../target/debug/factory node scripts/diagramfit.mjs [out-dir]
//
// Ada makes an article from a terminal with the two diagrams. She reads it
// as a reader does (the page told she may not write it) and as she writes
// it, at 1440 px and at 390. The environment variables are those of
// walkthrough.mjs (`SCHEME`, `LOOK` among them).
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a topic's article with a diagram 1.36 times as wide as the reading column and
// one 4.4 times, read (the page told its reader may not write) and written in
// place, at 1440 and 390 px, by element boxes: the first made as small as the
// column at 1440, every node inside it, its words 10 px or more, nothing to
// scroll; the second as large as it was drawn, opened at its left edge with its
// first node whole and the shade only at its right, and at its end only at its
// left; at 390 both opened at their left edges, the page not scrolling
// sideways. `FITS` and `WIDE` set how many nodes each has; `SCHEME`, `LOOK`.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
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
const data = join(out, 'diagramfit-data');
const home = join(out, 'diagramfit-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const chain = (count, word) => Array.from({ length: count }, (_, at) => `${word}${at}[${word} ${at}]`).join(' --> ');
const FITS = Number(process.env.FITS ?? 5);
const WIDE = Number(process.env.WIDE ?? 16);
const ARTICLE = ['How the pages connect.', '', '```mermaid', 'flowchart LR', `  ${chain(FITS, 'Page')}`, '```', '', 'And all of it:', '', '```mermaid', 'flowchart LR', `  ${chain(WIDE, 'Part')}`, '```', '', 'The end.', ''].join('\n');
const TITLE = 'Data structures and algorithms';

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', '--discussion', TITLE, '--body', ARTICLE);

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

  /** Ada at the article, signed in, at `width`: as she writes it, or as a reader reads it, the page told she may not write. */
  const opened = async (width, reading) => {
    const context = await browser.newContext({ viewport: { width, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark', ...(width < 500 ? { hasTouch: true, isMobile: true } : {}) });
    const page = await context.newPage();
    page.setDefaultTimeout(60_000);
    page.on('pageerror', (err) => problems.push(err.message));
    if (reading)
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read', 'themes:read', 'themes:write', 'projects:read']);
        await route.fulfill({ response: answer, json: me });
      });
    await page.goto(`${url}/topic/${encodeURIComponent(TITLE)}`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    const within = reading ? '.topic-post' : '.topic-post .ProseMirror .writer-drawn[data-drawn="mermaid"]';
    if (!reading) await page.locator('.topic-post .ProseMirror').waitFor();
    else expect('the article read, not written in place', (await page.locator('.topic-post .ProseMirror').count()) === 0);
    const diagrams = page.locator(`${within} .diagram`);
    await page.waitForFunction((within) => [...document.querySelectorAll(`${within} .diagram-box svg`)].length >= 2, within);
    return { page, diagrams };
  };

  /** Where a diagram stands: its column (the block it is drawn in), its box and what it scrolls, its drawing and each node of it. */
  const standing = (diagram) =>
    diagram.evaluate((whole) => {
      const box = whole.querySelector('.diagram-box');
      const svg = box.querySelector('svg');
      const frame = whole.querySelector('.diagram-frame');
      const nodes = [...svg.querySelectorAll('g.node')].map((one) => one.getBoundingClientRect().toJSON()).sort((a, b) => a.left - b.left);
      const words = [...svg.querySelectorAll('g.node :is(text, foreignObject span, foreignObject div)')].filter((one) => one.textContent.trim() !== '');
      const drawnAt = svg.getBoundingClientRect().width / svg.viewBox.baseVal.width;
      const sizes = words.map((one) => parseFloat(getComputedStyle(one).fontSize) * drawnAt);
      return {
        column: whole.parentElement.getBoundingClientRect().toJSON(),
        diagram: whole.getBoundingClientRect().toJSON(),
        box: box.getBoundingClientRect().toJSON(),
        svg: svg.getBoundingClientRect().toJSON(),
        natural: svg.viewBox.baseVal.width,
        scrolled: box.scrollLeft,
        scrolls: box.scrollWidth > box.clientWidth + 1,
        moreLeft: frame.hasAttribute('data-more-left'),
        moreRight: frame.hasAttribute('data-more-right'),
        nodes,
        smallest: Math.min(...sizes),
        sideways: document.scrollingElement.scrollWidth - innerWidth,
      };
    });

  /** The first diagram fitted whole inside the column at 1440 px; the second drawn as large as it was, opened at its left edge. */
  const wide = async (how) => {
    const { page, diagrams } = await opened(1440, how === 'read');
    const [fits, spread] = [diagrams.nth(0), diagrams.nth(1)];
    await fits.scrollIntoViewIfNeeded();
    const one = await standing(fits);
    const times = one.natural / one.column.width;
    console.log(`${how}, 1440: the first drawn ${Math.round(one.natural)} px, ${times.toFixed(2)} times its column of ${Math.round(one.column.width)}, at ${Math.round(one.svg.width)} with words of ${one.smallest.toFixed(1)} px`);
    expect(`the first diagram wider than its column and at most 1.6 times as wide (${how}), got ${times.toFixed(2)}: the check's diagram is to be made of another number of nodes (FITS)`, times > 1.05 && times <= 1.6);
    expect(`the first diagram inside its column at 1440 px (${how}), got the drawing ${JSON.stringify([one.svg.left, one.svg.right])} in ${JSON.stringify([one.column.left, one.column.right])}`, one.svg.left >= one.column.left - 1 && one.svg.right <= one.column.right + 1 && one.diagram.right <= one.column.right + 1);
    expect(`nothing of the first diagram to scroll (${how}), and no shade`, !one.scrolls && !one.moreLeft && !one.moreRight);
    expect(`each of its ${one.nodes.length} nodes whole inside the column (${how})`, one.nodes.length === FITS && one.nodes.every((node) => node.left >= one.box.left - 1 && node.right <= one.box.right + 1));
    expect(`its words still read so, at 10 px or more (${how}), got ${one.smallest.toFixed(1)}`, one.smallest >= 9.9);
    await fits.screenshot({ path: `${out}/diagramfit-${how}-fits${looked}.png` });

    await spread.scrollIntoViewIfNeeded();
    const two = await standing(spread);
    const twice = two.natural / two.column.width;
    console.log(`${how}, 1440: the second drawn ${Math.round(two.natural)} px, ${twice.toFixed(2)} times its column, at ${Math.round(two.svg.width)}, scrolled ${two.scrolled}`);
    expect(`the second diagram more than 1.6 times as wide as its column (${how}), got ${twice.toFixed(2)} (WIDE)`, twice > 1.6);
    leftEdge(two, `the second at 1440 px (${how})`);
    // Scrolled to its end: the shade at its left alone, and its last node whole.
    await spread.locator('.diagram-box').evaluate((box) => (box.scrollLeft = box.scrollWidth));
    await page.waitForFunction((at) => document.querySelectorAll(at)[1]?.querySelector('.diagram-frame')?.hasAttribute('data-more-left'), `${how === 'read' ? '.topic-post' : '.topic-post .ProseMirror .writer-drawn[data-drawn="mermaid"]'} .diagram`);
    const end = await standing(spread);
    expect(`scrolled to its end, the shade at its left and none at its right (${how})`, end.moreLeft && !end.moreRight && end.nodes.at(-1).right <= end.box.right + 1);
    await spread.locator('.diagram-box').evaluate((box) => (box.scrollLeft = 0));
    await spread.screenshot({ path: `${out}/diagramfit-${how}-wide${looked}.png` });
    expect(`nothing of the page to scroll sideways at 1440 px (${how}), got ${one.sideways}`, one.sideways <= 0);
    await page.context().close();
  };

  /** A diagram that scrolls, as it is opened: at its left edge, its first node whole, the shade only at its right. */
  const leftEdge = (one, what) => {
    expect(`${what} drawn as large as it was, ${Math.round(one.natural)} px, got ${Math.round(one.svg.width)}`, Math.abs(one.svg.width - one.natural) <= 2 && one.scrolls);
    expect(`${what} opened at its left edge, scrolled ${one.scrolled} px, its drawing beginning at ${Math.round(one.svg.left)} where its box does at ${Math.round(one.box.left)}`, one.scrolled === 0 && Math.abs(one.svg.left - one.box.left) <= 1);
    expect(`${what}: its first node whole, from ${Math.round(one.nodes[0]?.left)}`, one.nodes[0] && one.nodes[0].left >= one.box.left - 1 && one.nodes[0].right <= one.box.right + 1);
    expect(`${what}: the shade only at its right, where there is more (left ${one.moreLeft}, right ${one.moreRight})`, !one.moreLeft && one.moreRight);
    expect(`${what}: its box inside the column, ${JSON.stringify([one.box.left, one.box.right])} in ${JSON.stringify([one.column.left, one.column.right])}`, one.box.left >= one.column.left - 1 && one.box.right <= one.column.right + 1);
  };

  /** At a phone's width both are wider than 1.6 times the column: each opened at its left edge, the page not scrolling sideways. */
  const narrow = async (how) => {
    const { page, diagrams } = await opened(390, how === 'read');
    for (const nth of [0, 1]) {
      const diagram = diagrams.nth(nth);
      await diagram.scrollIntoViewIfNeeded();
      const one = await standing(diagram);
      console.log(`${how}, 390: diagram ${nth + 1} drawn ${Math.round(one.natural)} px in a column of ${Math.round(one.column.width)}, scrolled ${one.scrolled}`);
      leftEdge(one, `diagram ${nth + 1} at 390 px (${how})`);
      expect(`nothing of the page to scroll sideways at 390 px (${how}), got ${one.sideways}`, one.sideways <= 0);
      if (nth === 0) await diagram.screenshot({ path: `${out}/diagramfit-${how}-phone${looked}.png` });
    }
    await page.context().close();
  };

  for (const how of ['read', 'written']) {
    await wide(how);
    await narrow(how);
  }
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
console.log(`diagramfit: a diagram up to 1.6 times its column fitted whole, a wider one opened at its left edge, read and written; pictures in ${out}`);
