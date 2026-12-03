// A document's properties in a panel at its page's right, shown or hidden
// (card 840: `views/docpanel.tsx`).
//
//   DAEMON=../target/debug/factory node scripts/docpanel.mjs [out-dir]
//
// Shop's library has Opening hours, whose library declares Public and Tags.
// At a desk's width it opens with its properties in a panel at the page's
// right, by the boxes beside the text and under nothing, from the title's
// line, the head's toggle pressed; none are under the title. A tag written
// in the panel is kept. The toggle hides it: the text then starts right
// under the title, and a reload keeps it hidden (it is kept with Ada's
// account). Alt, Shift and R shows it again, which a reload keeps too. At a
// phone's width the page opens with no panel, whatever is kept; the toggle
// opens it over the text, whole on the screen, with the keyboard in it;
// Public switched on there is kept, the switch drawn in the text's colour and not the accent; Escape puts it away, the keyboard back
// on the toggle; and a reload opens it closed again. The environment
// variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `docpanel-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const HOURS = '# Opening hours\n\nNine to five, most days.\n\nClosed on the first of the month.\n';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(docs, { recursive: true });
  await writeFile(join(docs, 'hours.md'), HOURS);
  await cli('apply', 'std/docs', '--project', 'shop', '--param', 'fields_kept=beside');
  const record = async () => JSON.parse((await cli('record', 'show', 'shop-docs:hours', '--json')).stdout);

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
  const boxOf = (locator) =>
    locator.evaluate((el) => {
      const { left, top, right, bottom, width, height } = el.getBoundingClientRect();
      return { left, top, right, bottom, width, height };
    });
  const apart = (a, b) => a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top;
  /** Waits for the change of a record `act` asks for to be answered. */
  const written = async (page, act) => {
    const answered = page.waitForResponse((response) => response.url().includes('/api/records/') && response.request().method() === 'PATCH');
    await act();
    const response = await answered;
    expect(`the change to be taken, got ${response.status()}`, response.ok());
    return response.json();
  };
  /** Signed in, with the document open by its line in its library. */
  const opened = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    if (!how.isMobile) await page.locator('.rail').waitFor();
    if (how.isMobile) {
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await sideSettled(page);
    }
    const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
    if ((await resources.getAttribute('aria-pressed')) !== 'true') await (how.isMobile ? resources.tap() : resources.click());
    await unfoldAll(page);
    const docsLine = page.locator('.nav').getByRole('button', { name: 'Docs', exact: true }).first();
    await (how.isMobile ? docsLine.tap() : docsLine.click());
    const line = page.locator('.library-line', { hasText: 'Opening hours' }).locator('.rows-line');
    await (how.isMobile ? line.tap() : line.click());
    await shown(page);
    return page;
  };
  /** The document drawn, its head and its text there. */
  const shown = async (page) => {
    await page.locator('.topic-post .ProseMirror p', { hasText: 'Closed on the first' }).waitFor();
    await page.locator(`.topic-top .doc-props-toggle`).waitFor();
  };
  const toggle = (page) => page.locator('.topic-top .doc-props-toggle');
  const panel = (page) => page.locator('.doc-props-panel');
  const prop = (page, name) => panel(page).locator(`[data-prop="${name}"]`);

  // ── At a desk's width: shown beside the text ───────────────────────────
  const desk = await opened({ viewport: { width: 1280, height: 860 } });
  await prop(desk, 'tags').waitFor();
  expect('the toggle pressed while the panel shows', (await toggle(desk).getAttribute('aria-pressed')) === 'true');
  expect('no properties under the title', (await desk.locator('.topic-article .doc-props, .doc-props-band').count()) === 0);
  const deskBoxes = async () => ({
    panel: await boxOf(panel(desk)),
    text: await boxOf(desk.locator('.topic-post .ProseMirror')),
    head: await boxOf(desk.locator('.topic-page-head')),
    page: await boxOf(desk.locator('.topic-page')),
  });
  let at = await deskBoxes();
  expect(`the panel beside the text and the title's line, under neither, at the page's right, ${JSON.stringify(at)}`, apart(at.panel, at.text) && apart(at.panel, at.head) && at.panel.left > at.text.right && at.panel.right <= at.page.right && at.page.right - at.panel.right <= 24);
  expect(`the panel from the title's line, ${JSON.stringify(at)}`, Math.abs(at.panel.top - at.head.top) <= 12);
  expect('each property a label and its value', (await prop(desk, 'tags').locator('dt').innerText()).trim() === 'Tags' && (await prop(desk, 'public').getByRole('switch', { name: 'Public' }).count()) === 1);
  await desk.screenshot({ path: `${out}/docpanel-1-shown-${scheme}.png` });

  // A tag written in the panel, kept.
  await prop(desk, 'tags').getByRole('button', { name: 'Tags: Empty' }).click();
  const typing = prop(desk, 'tags').locator('.doc-prop-pick input');
  await typing.waitFor();
  await typing.fill('visiting');
  await typing.press('Enter');
  const tagged = await written(desk, () => prop(desk, 'tags').locator('dt').click());
  expect(`the tag kept, got ${JSON.stringify(tagged.data?.tags)}`, JSON.stringify(tagged.data?.tags) === '["visiting"]');
  await prop(desk, 'tags').locator('.tag', { hasText: 'visiting' }).waitFor();
  await desk.screenshot({ path: `${out}/docpanel-2-tagged-${scheme}.png` });

  // ── Hidden by the toggle: the text right under the title, kept ─────────
  await toggle(desk).click();
  await panel(desk).waitFor({ state: 'detached' });
  expect('the toggle not pressed', (await toggle(desk).getAttribute('aria-pressed')) === 'false');
  const under = async () => {
    const head = await boxOf(desk.locator('.topic-page-head'));
    const text = await boxOf(desk.locator('.topic-post .ProseMirror p').first());
    return { head, text, gap: text.top - head.bottom };
  };
  const hidden = await under();
  expect(`the text right under the title, ${JSON.stringify(hidden)}`, hidden.gap >= 0 && hidden.gap <= 40 && (await desk.locator('.doc-props').count()) === 0);
  await desk.screenshot({ path: `${out}/docpanel-3-hidden-${scheme}.png` });
  await desk.reload();
  await shown(desk);
  expect('still hidden after a reload', (await panel(desk).count()) === 0 && (await toggle(desk).getAttribute('aria-pressed')) === 'false');

  // ── Shown again by the command's keys, kept ────────────────────────────
  await desk.locator('.topic-post .ProseMirror p', { hasText: 'Nine to five' }).click();
  await desk.keyboard.press('Alt+Shift+R');
  await prop(desk, 'tags').locator('.tag', { hasText: 'visiting' }).waitFor();
  expect('nothing typed by the keys', !(await desk.locator('.topic-post .ProseMirror').innerText()).match(/[®‰R]\s*$/m));
  await desk.reload();
  await shown(desk);
  await prop(desk, 'tags').waitFor();
  at = await deskBoxes();
  expect(`shown after a reload, beside the text, ${JSON.stringify(at)}`, apart(at.panel, at.text));

  // ── At a phone's width: over the text, when asked ──────────────────────
  const phone = await opened({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  expect('no panel as the page opens on a phone, though it is kept shown', (await panel(phone).count()) === 0 && (await toggle(phone).getAttribute('aria-pressed')) === 'false');
  await toggle(phone).tap();
  await prop(phone, 'public').waitFor();
  const over = { panel: await boxOf(panel(phone)), text: await boxOf(phone.locator('.topic-post .ProseMirror')) };
  expect(`the panel over the text, whole on the screen, ${JSON.stringify(over)}`, !apart(over.panel, over.text) && over.panel.left >= 0 && over.panel.right <= 390 && over.panel.bottom <= 844);
  expect(`the panel over the text has the keyboard, it is on ${await phone.evaluate(() => document.activeElement?.outerHTML.slice(0, 120))}`, await panel(phone).evaluate((one) => one.contains(document.activeElement)));
  const stacked = await phone.evaluate(() => {
    const box = document.querySelector('.doc-props-panel').getBoundingClientRect();
    const top = document.elementFromPoint(box.left + box.width / 2, box.top + 12);
    return top?.closest('.doc-props-panel') !== null;
  });
  expect('the panel drawn over what is under it', stacked);
  const switched = prop(phone, 'public').getByRole('switch', { name: 'Public' });
  await written(phone, () => switched.tap());
  expect('Public switched on in the panel', await switched.isChecked());
  // On is drawn in the words' own colour, a grey's, never the accent (the owner: orange is the bell's dot, the rail's mark
  // and a chosen tab's line alone).
  // Read once its colour has come to it: the track's colour goes over a moment as it is switched.
  const colours = (one) => {
    const probe = document.createElement('span');
    probe.style.color = 'var(--accent)';
    document.body.append(probe);
    const accent = getComputedStyle(probe).color;
    probe.style.color = 'var(--text)';
    const text = getComputedStyle(probe).color;
    probe.remove();
    return { track: getComputedStyle(one).backgroundColor, accent, text };
  };
  await switched.evaluate((one) => one.getAnimations().forEach((going) => going.finish()));
  const drawn = await switched.evaluate(colours);
  expect(`the switch on in the text's colour, not the accent, ${JSON.stringify(drawn)}`, drawn.track === drawn.text && drawn.track !== drawn.accent);
  expect('Public kept', (await record()).data?.public === true);
  await phone.screenshot({ path: `${out}/docpanel-4-phone-${scheme}.png` });
  await phone.keyboard.press('Escape');
  await panel(phone).waitFor({ state: 'detached' });
  expect(`the keyboard back on the toggle, it is on ${await phone.evaluate(() => document.activeElement?.outerHTML.slice(0, 100))}`, await toggle(phone).evaluate((one) => one === document.activeElement));
  await phone.reload();
  await shown(phone);
  expect('opened closed again after a reload', (await panel(phone).count()) === 0);
  // Put away on the phone, it is still shown at the desk: nothing kept was changed.
  await desk.reload();
  await shown(desk);
  await prop(desk, 'public').waitFor();

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/docpanel-failed-${nth}.png` }).catch(() => undefined);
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
