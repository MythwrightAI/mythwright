// Every mark of a thing is drawn, never a letter a font may lack (card 1014).
//
//   DAEMON=../target/debug/factory node scripts/glyphless.mjs [out-dir]
//
// The marks of the side panel's lines, the tabs, the bar over what shows in a
// browser, a workspace's tree and a library's files were letters from the
// corners of Unicode (▦ ▥ ❏ ▭ ◇ ⎇ ↻ ◔ …), which many fonts lack: on Windows the
// rows of a table, a library and a folder of notes were drawn as empty boxes.
// Each is a drawing now (`kindSign` in `views/signs.tsx`).
//
// Ada's Shop is a git repository with a board, a table Interests with two rows
// in an outline folder Years, a library Docs with a document in a folder of
// its own, a channel and a page linked from its outline, a page with an icon
// the set has no drawing of, and Mill has the fleet: a channel and its agents.
// Her workspace's tree links a table, a record, a library, a channel, an agent,
// a page, a repository, a process and a project. In a browser at 1280 and 390,
// with Resources unfolded whole, Channels with Mill's members, Pages, the tree,
// the bar over a library's page with the panel folded and the rail hidden
// (where a browser draws one since card 1255), and in the desktop
// app's window with a tab of each kind open: every element that stands for a
// thing's mark holds a drawing (an svg), or else only letters of ASCII (a
// channel's `#`); a page's own emoji is its own and is let be. A page whose
// icon names no drawing of the set is drawn as a page. Every line of the side
// panel is as tall as one with no mark at all (27px, 40 on a phone).
//
// A library's page with the side panel folded (and the rail hidden) says its name once (card 1015):
// the bar over it says where it is, its project with the project's mark, and
// the page's own head its name.
//
// The environment variables are those of walkthrough.mjs; pictures are put in
// the out folder.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `glyphless-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const folder = join(out, `${own}-shop`);
const scheme = process.env.SCHEME ?? 'dark';

const TABLES = blueprint({
  name: 'glyphless-things',
  holds: ['projects'],
  steps: [
    { key: 'interests', do: 'collection.ensure', with: { name: 'interests', fields: { title: { type: 'text', required: true } } } },
    {
      key: 'docs',
      do: 'collection.ensure',
      with: { name: 'docs', store: 'documents', at: 'docs', fields: { title: { type: 'text', required: true }, body: { type: 'text' }, path: { type: 'text' } } },
    },
  ],
});

/**
 * What stands for a thing's mark, in the page: each element with what it says in letters (none of a drawing's) and
 * whether it holds a drawing. Read in the page, under `within`.
 */
const MARKS = [
  // The side panel's lines, the members of a channel, the box's line, the trees of pages.
  '.sidebar .nav-item > .glyph',
  '.sidebar .nav-who > .glyph',
  '.sidebar .lately-thing .glyph',
  '.sidebar .page-icon',
  '.sidebar .linked-line > .glyph',
  // A row's menu, its three dots.
  '.sidebar .row-more',
  // The tabs, one held, and the bar over what shows in a browser.
  '.tabs .tab > .faint',
  '.placebar-shown > .faint',
  // The start page's things, a library's files.
  '.start-thing .glyph',
  '.library-file-kind',
].join(', ');

function marksIn() {
  const ASCII = /^[\x20-\x7e]*$/;
  // What a style puts before or after anything of the side panel, the tabs and the bar (a line's dot of how it stands):
  // a letter there is drawn by a font as much as one in the page.
  const put = [...document.querySelectorAll('.sidebar *, .tabs *, .placebar *')]
    .filter((one) => one.getClientRects().length > 0)
    .flatMap((one) =>
      ['::before', '::after']
        .map((at) => getComputedStyle(one, at).content)
        .filter((content) => content && content !== 'none' && content !== 'normal' && !ASCII.test(content))
        .map((content) => ({ said: `${one.className} ${(one.closest('.nav-row, .tab')?.querySelector('.truncate') ?? one).textContent.trim()}`.slice(0, 80), words: content, drawing: false, emoji: false, ok: false })),
    );
  return [...put, ...[...document.querySelectorAll(window.__marks)]
    .filter((one) => one.getClientRects().length > 0)
    .map((one) => {
      // What it says in letters, leaving out what a drawing holds (an svg's own text, which there is none of).
      let words = '';
      const walk = (node) => {
        for (const child of node.childNodes) {
          if (child.nodeType === Node.TEXT_NODE) words += child.textContent;
          else if (child.nodeType === Node.ELEMENT_NODE && child.namespaceURI !== 'http://www.w3.org/2000/svg') walk(child);
        }
      };
      walk(one);
      words = words.trim();
      const drawing = one.querySelector('svg') !== null || one.tagName.toLowerCase() === 'svg';
      const emoji = one.closest('.page-icon.emoji') !== null;
      const line = one.closest('.nav-row, .tab, .placebar-shown, .start-thing, .library-file, .nav-who, .linked-line');
      const said = ((line?.querySelector('.truncate') ?? line)?.textContent ?? '').replace(/\s+/g, ' ').trim().slice(0, 60);
      // A mark that holds nothing is named by where it is, since it has no words to name it by.
      const at = said || `${one.className} in ${one.parentElement?.className ?? ''} ${one.parentElement?.getAttribute('aria-label') ?? ''}`.trim();
      // What is drawn by the page's own styles (how an agent stands, a dot) is an element with no words, and is drawn.
      const held = one.children.length > 0;
      return { said: at, words, drawing, emoji, ok: emoji || (ASCII.test(words) && (drawing || held || words !== '')) };
    })];
}

await mkdir(out, { recursive: true });
for (const dir of [data, home, folder]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
await mkdir(join(folder, 'docs', 'years'), { recursive: true });
await writeFile(join(folder, 'README.md'), '# Shop\n');
await writeFile(join(folder, 'docs', 'intro.md'), '# Intro\n\nWhere to begin.\n');
await writeFile(join(folder, 'docs', 'years', '2026.md'), '# 2026\n\nWhat this year was.\n');
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config'), XDG_DATA_HOME: join(dir, 'share') });
await run('git', ['init', '-q', folder], { env: as(home) });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env: as(home), stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const json = async (...args) => JSON.parse((await cli(...args, '--json')).stdout);

let failed = null;
let browser = null;
const problems = [];
const wrong = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await cli('project', 'create', 'Shop', '--bare', '--path', folder);
  await cli('apply', 'std/board', '--project', 'shop');
  await loaded(cli, home, TABLES);
  await cli('apply', 'glyphless-things', '--project', 'shop');
  await cli('record', 'add', 'shop', 'interests', 'title=NVIDIA');
  await cli('record', 'add', 'shop', 'interests', 'title=GPU programming');
  await cli('project', 'environment', 'shop', 'dev', 'add');
  await cli('project', 'outline', 'shop', '--folder', 'Years', '--put', 'table:interests', '--in', 'Years');
  await cli('project', 'create', 'Mill');
  const notes = (await json('page', 'make', 'Notes', '--project', 'shop', '--body', 'What is kept.')).id;
  const odd = (await json('page', 'make', 'Odd one', '--body', 'An icon the set has no drawing of.')).id;
  await cli('page', 'icon', odd, 'no-such-drawing');
  await cli('project', 'outline', 'shop', '--link-to', 'channel:mill');
  await cli('project', 'outline', 'shop', '--link-to', 'page:Odd one');
  const workspace = (await json('workspace', 'list')).workspaces[0].id;
  const interests = (await json('record', 'list', 'shop', 'interests')).records ?? [];
  const agent = (await json('agent', 'list')).agents[0].name;
  const channel = (await json('channel', 'list')).channels.find((one) => one.name === 'mill').id;
  await cli('tree', workspace, 'folder', 'Linked');
  for (const address of [
    'table:shop/interests',
    ...(interests[0] ? [`record:shop/interests/${interests[0].id}`] : []),
    'library:shop/docs',
    `channel:${channel}`,
    `agent:${agent}`,
    `page:${notes}`,
    'repository:shop',
    'project:mill',
  ])
    await cli('tree', workspace, 'link', address, '--in', 'w1');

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
  /** What the cards ask, said all together at the end, so that one missed hides none after it. */
  const claim = (what, ok) => {
    if (!ok) wrong.push(`expected ${what}`);
  };

  /** A page signed in as Ada: in a browser, or (`windowed`) in the desktop app's window, which keeps tabs. */
  const signedIn = async (how, windowed = false) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.addInitScript((marks) => {
      window.__marks = marks;
    }, MARKS);
    if (windowed)
      await page.addInitScript(() => {
        window.ipc = { postMessage: () => undefined };
        window.desktop = { frame: 'system', awake: 0 };
      });
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  const rail = (page, name) => page.locator('.rail').getByRole('button', { name, exact: true });
  const showPanel = async (page, name) => {
    const button = rail(page, name);
    if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
    await page.locator(`nav.sidebar[aria-label="${name}"]`).waitFor();
  };

  /** Unfolds every line of Resources by its arrow, as somebody would, until nothing is left folded or read is still coming. */
  const unfoldEverything = async (page) => {
    await showPanel(page, 'Resources');
    await unfoldAll(page);
    const panel = resourcesOf(page);
    for (let presses = 0; presses < 80; presses += 1) {
      const shut = panel.locator('.nav-twist[aria-expanded="false"]:not([aria-disabled="true"])');
      if ((await shut.count()) === 0) break;
      await shut.first().click();
    }
    await panel.locator('.nav-note', { hasText: 'Reading…' }).first().waitFor({ state: 'detached' });
    await panel.locator('.nav-item .truncate', { hasText: /^GPU programming$/ }).waitFor();
    // A page whose icon is of the set is drawn once the set is read: its square holds the drawing, or the page's.
    await page.waitForFunction(() => [...document.querySelectorAll('.page-icon.drawn')].every((one) => one.querySelector('svg')));
  };

  /** Notes every mark drawn by a letter outside ASCII, or by nothing, in what the page shows now, under `where`. */
  const marked = async (page, where) => {
    const found = await page.evaluate(marksIn);
    for (const one of found.filter((each) => !each.ok)) wrong.push(`${where}: "${one.words}" before "${one.said}"`);
    return found;
  };

  /** Every line of the side panel's trees is as tall as one with no mark at all: its mark moves nothing. */
  const heights = async (page, where) => {
    const { tall, was } = await page.locator('.sidebar .nav-row.marked > .nav-item').evaluateAll((all) => ({
      tall: [...new Set(all.map((one) => Math.round(one.getBoundingClientRect().height)))],
      // What a line is without its mark, by a copy of one with its mark taken out, put where the lines are.
      was: (() => {
        const row = all[0].parentElement;
        const bare = row.cloneNode(true);
        for (const mark of bare.querySelectorAll('.glyph')) mark.remove();
        row.after(bare);
        const high = Math.round(bare.querySelector('.nav-item').getBoundingClientRect().height);
        bare.remove();
        return high;
      })(),
    }));
    claim(`every line of the side panel ${was}px tall ${where}, got ${tall}`, tall.length === 1 && tall[0] === was);
  };

  // ── In a browser, at 1280 ───────────────────────────────────────────────
  const page = await signedIn({ viewport: { width: 1280, height: 1400 } });
  await unfoldEverything(page);
  const seen = await marked(page, 'Resources at 1280');
  const drawn = seen.filter((one) => one.drawing).length;
  expect(`the rows of Interests, Docs and Years among the lines drawn, got ${seen.map((one) => one.said).join(' | ')}`, ['NVIDIA', 'GPU programming', 'Docs', 'Years', 'Intro'].every((name) => seen.some((one) => one.said === name)));
  claim(`most marks drawn, got ${drawn} of ${seen.length}`, drawn > seen.length / 2);
  await heights(page, 'at 1280');
  // The page whose icon names nothing of the set is drawn as a page, never as an empty square.
  const oddIcon = resourcesOf(page).locator('[data-project="shop"] .nav-row', { hasText: 'Odd one' }).first().locator('.page-icon');
  await oddIcon.waitFor();
  claim('the page whose icon is no drawing of the set drawn as a page', (await oddIcon.getAttribute('data-page-icon')) === 'page' && (await oddIcon.locator('svg').count()) === 1);
  await page.screenshot({ path: join(out, `glyphless-resources-1280-${scheme}.png`), clip: { x: 0, y: 0, width: 420, height: 1400 } });

  await showPanel(page, 'Channels');
  // Mill's channel unfolded, under its group where it has one: who is in it, by kind.
  for (const name of ['Unfold Mill', 'Unfold mill']) {
    const twist = page.locator('nav.sidebar[aria-label="Channels"]').getByRole('button', { name, exact: true });
    if ((await twist.count()) > 0) await twist.first().click();
  }
  await page.locator('.sidebar .nav-who').first().waitFor();
  await marked(page, 'Channels at 1280');
  await showPanel(page, 'Pages');
  await page.locator('.sidebar .page-icon').first().waitFor();
  await marked(page, 'Pages at 1280');

  // A workspace's tree: each link by its own mark.
  await showPanel(page, 'Resources');
  const tree = page.locator('.workspace-tree');
  await tree.waitFor();
  const linked = tree.locator('.tree-folder[data-tree-folder="w1"]');
  const twist = linked.locator(':scope > .nav-row > .nav-twist');
  if ((await twist.getAttribute('aria-expanded')) !== 'true') await twist.click();
  await tree.locator('.tree-line[data-tree-link="library:shop/docs"]').waitFor();
  await tree.locator(`.tree-line[data-tree-link="agent:${agent}"]`).waitFor();
  const treeMarks = await marked(page, 'the tree at 1280');
  const links = await linked.locator('.tree-line .glyph').evaluateAll((all) => all.map((one) => one.querySelector('svg')?.dataset.sign ?? one.textContent.trim()));
  const KINDS = ['table', 'record', 'library', '#', 'robot', 'page', 'git', 'mark'];
  claim(`each link of the tree by its kind's drawing (${KINDS}), got ${links}`, links.join() === KINDS.join());
  claim(`the tree's folder drawn as a folder`, (await linked.locator('.tree-folder-name .glyph svg[data-sign="folder"]').count()) === 1);
  void treeMarks;
  await page.screenshot({ path: join(out, `glyphless-tree-1280-${scheme}.png`), clip: { x: 0, y: 0, width: 420, height: 1400 } });

  // A library's page, the side panel folded and the rail hidden by its key, where a bar is drawn over the page in a
  // browser (card 1255: nowhere else): it says where it is, and the library's name is said once, in its head.
  await resourcesOf(page).locator('[data-project="shop"] .nav-item', { has: page.locator('.truncate:text-is("Docs")') }).first().click();
  await page.locator('.view .library-file, .view .rows-line').first().waitFor();
  await page.keyboard.press('Control+Alt+Backslash');
  await page.locator('.shell.rail-hidden').waitFor();
  await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).click();
  await sideSettled(page);
  const bar = page.locator('.placebar-shown');
  await bar.waitFor();
  await marked(page, 'the bar over Docs');
  const barSays = (await bar.innerText()).replace(/\s+/g, ' ').trim();
  claim(`the bar over Docs to say where it is, Shop, with the project's mark, and not its name, got "${barSays}"`, barSays === 'Shop' && (await bar.locator('svg[data-sign="mark"]').count()) === 1);
  const named = `${await bar.innerText()}\n${await page.locator('.view .head-title').first().innerText()}`;
  claim(`the library's name, Shop docs, said once over its page, got "${named.replace(/\s+/g, ' ')}"`, named.split('Shop docs').length - 1 === 1);
  await page.screenshot({ path: join(out, `glyphless-library-bar-1280-${scheme}.png`), clip: { x: 0, y: 0, width: 1280, height: 200 } });
  // A page of a wiki, so: the bar says where it is, the page's head its name.
  await page.getByRole('button', { name: 'Expand the side panel', exact: true }).click();
  await sideSettled(page);
  await page.keyboard.press('Control+Alt+Backslash');
  await page.locator('.shell:not(.rail-hidden) > .rail').waitFor();
  await showPanel(page, 'Pages');
  await page.locator('.sidebar .nav-item', { has: page.locator('.truncate:text-is("Odd one")') }).first().click();
  await page.keyboard.press('Control+Alt+Backslash');
  await page.locator('.shell.rail-hidden').waitFor();
  await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).click();
  await sideSettled(page);
  await bar.waitFor();
  await marked(page, 'the bar over a page');
  await page.screenshot({ path: join(out, `glyphless-page-bar-1280-${scheme}.png`), clip: { x: 0, y: 0, width: 1280, height: 200 } });
  await page.context().close();

  // ── In a browser, at a phone's width ───────────────────────────────────
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  await phone.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
  await sideSettled(phone);
  await unfoldEverything(phone);
  await marked(phone, 'Resources at 390');
  await heights(phone, 'at 390');
  await phone.screenshot({ path: join(out, `glyphless-resources-390-${scheme}.png`) });
  await phone.context().close();

  // ── In the desktop app's window, with a tab of each kind ───────────────
  const windowed = await signedIn({ viewport: { width: 1280, height: 900 } }, true);
  await unfoldEverything(windowed);
  const panel = resourcesOf(windowed);
  const opens = async (line) => {
    await line.first().click();
    await windowed.locator('.tabs .tab[aria-selected="true"]').first().waitFor();
  };
  for (const name of ['Board', 'Interests', 'Docs', 'Environments', 'Git', 'Notes', 'Activity', 'Measurements', 'API', 'Members', 'Trash'])
    await opens(panel.locator('.nav-item', { has: windowed.locator(`.truncate:text-is("${name}")`) }));
  await opens(panel.locator('.nav-item', { has: windowed.locator('.truncate:text-is("Shop")') }));
  await opens(panel.locator('.nav-item', { has: windowed.locator('.truncate:text-is("Intro")') }));
  await opens(windowed.locator('.rail').getByRole('button', { name: 'System', exact: true }));
  const tabs = await marked(windowed, 'the tabs');
  expect(`a tab of each kind open, got ${tabs.filter((one) => one.said).length}`, (await windowed.locator('.tabs .tab').count()) >= 13);
  await windowed.screenshot({ path: join(out, `glyphless-tabs-1280-${scheme}.png`), clip: { x: 0, y: 0, width: 1280, height: 120 } });
  await windowed.context().close();

  expect(`every mark drawn, never by a letter a font may lack, and a library's name said once over it; missed:\n  ${[...new Set(wrong)].join('\n  ')}`, wrong.length === 0);
  expect(`no errors on the page, got ${problems.join(' | ')}`, problems.length === 0);
} catch (error) {
  failed = error;
} finally {
  await browser?.close();
  daemon.kill();
}
if (failed) {
  console.error(`glyphless: ${failed.message}`);
  process.exit(1);
}
console.log(`glyphless: every mark drawn (${scheme})`);
