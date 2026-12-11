// Wherever the client compares an older text with a newer, a text of more
// than one line is drawn as a code review draws a change
// (`views/linediff.tsx`), across its pane (card 1281).
//
//   DAEMON=../target/debug/factory node scripts/textdiffs.mjs [out-dir]
//
// Ada owns the factory. A card's body of eight lines is changed, one word
// of a line, one line taken out and a long one put in, its title from one
// word to another; another card's body holds a block of code in the
// language `diff`, as a three-way merge's card writes one; a page's
// article of twenty lines is changed in two places. At 1280 wide, pressed,
// and on a phone at 390, tapped: the card's Earlier text draws the body
// line by line (lines taken out on red with −, put in on green with +, the
// changed word marked inside its line, counted in lines) and the title, a
// value of one line, with its words marked inline; the merge card's block
// is drawn as a change, its file and piece heads above its lines, its text
// Edit as text away; the page's History, two revisions compared, draws the
// article line by line with its kept lines folded, and Side by side shows
// the two whole. Each difference is as wide as its pane, no line of it is
// outside its box, and nothing scrolls sideways. The environment variables
// are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'textdiffs-data');
const home = join(out, 'textdiffs-home');

const BODY = ['Bake the bread.', 'Use the rye flour from the top shelf.', 'Leave it to rise overnight.', 'Heat the oven to 220.', 'Bake for forty minutes.', 'Let it cool on the rack.', 'Slice it in the morning.', 'Keep the heel for the birds.'];
const FIRST = BODY.join('\n');
const SECOND = [...BODY.slice(0, 2).map((line) => line.replace('rye', 'spelt')), ...BODY.slice(3, 6), 'Wrap it in a cloth so that the crust stays crisp and never goes soft overnight in the tin.', ...BODY.slice(6)].join('\n');
const PATCH = ['--- notes.md as yours', '+++ notes.md put together', '@@ -1,4 +1,4 @@', ' Kept line one.', '-The door is quiet.', '+The door is loud.', ' Kept line three.', ' Kept line four.'].join('\n');
const MERGE = `\`notes.md\` was changed here, and ships changed too.\n\n\`\`\`diff\n${PATCH}\n\`\`\`\n`;
const STEPS = Array.from({ length: 30 }, (_, at) => (at === 7 ? 'Step 8: tag the release quietly.' : `Step ${at + 1}: as it was.`));
const STEPS_BEFORE = STEPS.join('\n');
const STEPS_AFTER = (() => {
  const after = STEPS.map((line) => line.replace('quietly', 'loudly')).filter((_, at) => at !== 19);
  after.splice(24, 0, 'A step put in, long enough to wrap on a phone and never push the page sideways at all.');
  return after.join('\n');
})();

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Bread', '--body', FIRST);
  await cli('board', 'set', 'shop-1', `body=${SECOND}`, 'title=Loaves');
  await cli('board', 'add', 'shop', 'Merge notes', '--body', MERGE);
  const steps = JSON.parse((await cli('page', 'make', 'Release steps', '--body', STEPS_BEFORE, '--json')).stdout).id;
  await cli('record', 'set', steps, `body=${STEPS_AFTER}`);

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const shown = async (locator, what) => {
    await locator.waitFor({ timeout: 15000 }).catch(async () => {
      await locator.page().screenshot({ path: `${out}/textdiffs-failed.png` }).catch(() => {});
      throw new Error(`expected ${what}`);
    });
  };
  const signedIn = async (to, how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.setDefaultTimeout(20000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(to);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.panes').waitFor();
    return page;
  };
  const rgb = (colour) => (colour.match(/[\d.]+/g) ?? []).map(Number);

  /**
   * The difference inside `within` (a selector), by its boxes and colours: its lines, its folds, its marked words and
   * heads, against the pane `pane` (a selector) and the window.
   */
  const drawn = (page, within, pane) =>
    page.evaluate(
      ([within, pane]) => {
        const box = (one) => one?.getBoundingClientRect() ?? null;
        const diff = document.querySelector(`${within} .line-diff`);
        const room = document.querySelector(pane);
        const inner = room ? room.clientWidth - parseFloat(getComputedStyle(room).paddingLeft) - parseFloat(getComputedStyle(room).paddingRight) : 0;
        return {
          diff: box(diff),
          room: inner,
          lines: [...(diff?.querySelectorAll('.line-diff-line') ?? [])].map((one) => ({
            kind: one.dataset.kind,
            mark: one.querySelector('.line-diff-mark')?.textContent ?? '',
            text: one.querySelector('.line-diff-text')?.textContent ?? '',
            ground: getComputedStyle(one).backgroundColor,
            box: box(one),
          })),
          heads: [...(diff?.querySelectorAll('.line-diff-head') ?? [])].map((one) => [one.classList.contains('line-diff-hunk') ? 'hunk' : 'file', one.textContent]),
          folds: [...(diff?.querySelectorAll('.line-diff-fold') ?? [])].map((one) => one.textContent.trim()),
          removed: [...(diff?.querySelectorAll('del.line-diff-word') ?? [])].map((one) => one.textContent),
          added: [...(diff?.querySelectorAll('ins.line-diff-word') ?? [])].map((one) => one.textContent),
          sideways: document.documentElement.scrollWidth - window.innerWidth,
          paneSideways: room ? room.scrollWidth - room.clientWidth : 0,
          boxSideways: diff ? diff.scrollWidth - diff.clientWidth : 0,
          windowWidth: window.innerWidth,
        };
      },
      [within, pane],
    );

  /** What every difference holds: − and + beside its lines, red and green, every line inside its box, as wide as its pane, nothing sideways. */
  const held = async (page, within, pane, what) => {
    const one = await drawn(page, within, pane);
    expect(`${what}: a difference drawn line by line`, one.diff !== null && one.lines.length > 0);
    const removed = one.lines.filter((line) => line.kind === 'removed');
    const added = one.lines.filter((line) => line.kind === 'added');
    expect(`${what}: − beside each line taken out and + beside each put in`, removed.every((l) => l.mark === '−') && added.every((l) => l.mark === '+'));
    expect(
      `${what}: lines taken out on red and put in on green, got ${removed[0]?.ground} and ${added[0]?.ground}`,
      removed.length > 0 && added.length > 0 && rgb(removed[0].ground)[0] > rgb(removed[0].ground)[1] && rgb(added[0].ground)[1] > rgb(added[0].ground)[0],
    );
    expect(`${what}: the difference as wide as its pane, got ${one.diff.width} of ${one.room}`, one.diff.width >= one.room - 40);
    const outside = one.lines.filter((line) => line.box.left < one.diff.left - 0.5 || line.box.right > one.diff.right + 0.5);
    expect(`${what}: every line inside the difference's box, got ${outside.map((l) => l.text.slice(0, 20))}`, outside.length === 0);
    expect(`${what}: the difference inside the window, got ${one.diff.right} of ${one.windowWidth}`, one.diff.right <= one.windowWidth + 0.5);
    expect(`${what}: nothing to scroll sideways, got ${one.sideways}px, ${one.paneSideways}px and ${one.boxSideways}px`, one.sideways <= 0 && one.paneSideways <= 0 && one.boxSideways <= 0);
    return { ...one, removed: removed.map((l) => l.text), added: added.map((l) => l.text), words: { removed: one.removed, added: one.added } };
  };

  const look = async (at, how, press) => {
    // ── A card's Earlier text: its body line by line, its title inline ──
    const page = await signedIn(`${url}/shop/board`, how);
    const card = page.locator('.board .card', { hasText: 'Loaves' });
    await card[press]();
    const drawer = drawerAtRest(page);
    await drawer.getByRole('tab', { name: /^History/ })[press]();
    const earlier = drawer.locator('.journey-earlier').first();
    await shown(earlier, `at ${at}, Earlier text on the line that changed the body`);
    await earlier[press]();
    const body = '.drawer[data-rest] .earlier-field[data-field="body"]';
    await shown(page.locator(`${body} .line-diff`), `at ${at}, the body drawn line by line`);
    const said = await held(page, body, '.drawer[data-rest] .earlier-text', `at ${at}, the body's Earlier text`);
    expect(`at ${at}, the line taken out and the long one put in, got ${JSON.stringify(said.removed)} and ${JSON.stringify(said.added)}`, said.removed.some((l) => l.includes('Leave it to rise overnight.')) && said.added.some((l) => l.includes('Wrap it in a cloth')));
    expect(`at ${at}, the changed word marked inside its line, got ${JSON.stringify(said.words)}`, said.words.removed.includes('rye') && said.words.added.includes('spelt'));
    expect(`at ${at}, the body counted in lines`, /^\+\d+ −\d+ lines$/.test((await page.locator(`${body} .earlier-counted`).textContent()) ?? ''));
    const title = page.locator('.drawer[data-rest] .earlier-field[data-field="title"]');
    expect(`at ${at}, the title a value of one line, its words marked inline`, (await title.locator('.line-diff').count()) === 0 && (await title.locator('.topic-diff del').textContent()).includes('Bread') && (await title.locator('.topic-diff ins').textContent()).includes('Loaves'));
    await page.screenshot({ path: `${out}/textdiffs-${at}-earlier.png` });

    // ── A block of code in the language `diff`, as a merge's card writes one ──
    await page.goto(`${url}/shop/board`);
    await page.locator('.board .card', { hasText: 'Merge notes' })[press]();
    const block = '.drawer[data-rest] .code-diff';
    await shown(page.locator(`${block} .line-diff`), `at ${at}, the merge card's block drawn as a change`);
    const patch = await held(page, block, '.drawer[data-rest] .code-diff', `at ${at}, the merge card's block`);
    expect(`at ${at}, the patch's file heads and its piece's head, got ${JSON.stringify(patch.heads)}`, JSON.stringify(patch.heads) === JSON.stringify([['file', '--- notes.md as yours'], ['file', '+++ notes.md put together'], ['hunk', '@@ -1,4 +1,4 @@']]));
    expect(`at ${at}, one line taken out and one put in, the changed word marked, got ${JSON.stringify(patch.words)}`, patch.removed.length === 1 && patch.added.length === 1 && patch.words.removed.includes('quiet') && patch.words.added.includes('loud'));
    await page.locator(block).scrollIntoViewIfNeeded();
    await page.screenshot({ path: `${out}/textdiffs-${at}-patch.png` });
    // Its text is the editor's Edit as text away, and Done draws it again.
    await page.locator('.drawer[data-rest] .writer-drawn-edit').first()[press]();
    await shown(page.locator('.drawer[data-rest] .writer-drawn-done'), `at ${at}, the block's text shown to be written`);
    expect(`at ${at}, the block's text as it is written`, (await page.locator('.drawer[data-rest] .ProseMirror pre').first().textContent()).includes('@@ -1,4 +1,4 @@'));
    await page.locator('.drawer[data-rest] .writer-drawn-done').first()[press]();
    await shown(page.locator(`${block} .line-diff`), `at ${at}, Done the block drawn as a change again`);

    // ── A page's History: two revisions compared, the article line by line ──
    await page.goto(`${url}/topic/${encodeURIComponent('Release steps')}#history`);
    const history = page.locator('.topic-history');
    await shown(history.locator('.topic-history-line').nth(1), `at ${at}, the page's two revisions`);
    for (const nth of [2, 1]) await history.getByRole('checkbox', { name: `Choose revision ${nth} to compare` })[press === 'tap' ? 'tap' : 'check']();
    await history.getByRole('button', { name: 'Compare', exact: true })[press]();
    const article = '.topic-history-change[data-part="article"]';
    await shown(page.locator(`${article} .line-diff`), `at ${at}, the article compared line by line`);
    const steps = await held(page, article, '.topic-history', `at ${at}, the article's revisions compared`);
    expect(`at ${at}, the step taken out and the one put in, got ${JSON.stringify(steps.removed)} and ${JSON.stringify(steps.added)}`, steps.removed.some((l) => l.includes('Step 20: as it was.')) && steps.added.some((l) => l.includes('A step put in')));
    expect(`at ${at}, the changed word marked, got ${JSON.stringify(steps.words)}`, steps.words.removed.includes('quietly') && steps.words.added.includes('loudly'));
    expect(`at ${at}, kept lines folded round the changes, got ${JSON.stringify(steps.folds)}`, steps.folds.length >= 2 && steps.folds.every((fold) => /^\d+ unchanged lines?$/.test(fold)));
    expect(`at ${at}, the article counted in lines`, /\+\d+ −\d+ lines$/.test(await page.locator(`${article} .topic-history-counted`).textContent()));
    await page.locator(article).scrollIntoViewIfNeeded();
    await page.screenshot({ path: `${out}/textdiffs-${at}-history.png` });
    await history.locator('.diff-view').getByRole('tab', { name: 'Side by side', exact: true })[press]();
    const sides = await page.locator(`${article} .text-side-text`).allTextContents();
    expect(`at ${at}, Side by side the two revisions whole`, sides.length === 2 && sides[0] === STEPS_BEFORE && sides[1] === STEPS_AFTER);
    const wide = await drawn(page, article, '.topic-history');
    expect(`at ${at}, side by side nothing to scroll sideways, got ${wide.sideways}px and ${wide.paneSideways}px`, wide.sideways <= 0 && wide.paneSideways <= 0);
    await page.screenshot({ path: `${out}/textdiffs-${at}-history-sides.png` });
    await history.locator('.diff-view').getByRole('tab', { name: 'Changes', exact: true })[press]();
    await shown(page.locator(`${article} .line-diff`), `at ${at}, Changes the article line by line again`);
    await page.close();
  };

  await look(1280, { viewport: { width: 1280, height: 860 } }, 'click');
  await look(390, { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }, 'tap');

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
