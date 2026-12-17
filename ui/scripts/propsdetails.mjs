// A document's properties at the top of Details in its page's tool window
// (card 840: `views/topicdrawer.tsx`, `propsasked.ts`).
//
//   DAEMON=../target/debug/factory node scripts/propsdetails.mjs [out-dir]
//
// Shop's library has Opening hours, whose library declares Public and Tags.
// At a desk's width it opens with its text right under its breadcrumb and
// nothing between, nothing of its properties on the page, and no toggle for
// them in its top row. Alt, Shift and R (the keyboard in its text, nothing
// typed) opens its drawer at Details, with no name of its own in its head
// beside the page that says it: Title, Tags and Public its first lines (as declared, card 1057), above
// Discussion, Under and Made, at the one label column and value column of the
// rest. Title is changed there (Enter keeps, Escape does not) and followed by
// the breadcrumb. A tag written there is kept. The keys again close the drawer, the
// text where it was; opened at Comments by its gear, the keys bring Details,
// and close it from there. At a phone's width the gear opens the drawer, and
// Public switched on in Details is kept, the drawer's head naming it there, the switch drawn in the text's colour
// and not the accent; nothing over anything else and nothing sideways. The
// environment variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a document's properties near the top of Details in its drawer (card 840), after For you (card 1485), a group under a quiet Properties
// heading, then the Page group (what the Page tab held), then the rest, each after the first ruled off; the
// drawer attached, flush right from the page's top, over its top row on that side, to the foot with the row of
// tabs across the top over it (card 1218), square, no shadow, a rule at its left, the page beside it keeping its
// own row, clear of the drawer, and at a phone's width under it (`pageRowKept`, card 1241); at a desk's width
// nothing of them on the page and no toggle in its top row, the text right under the title's line; Alt, Shift and
// R (nothing typed) opening the drawer at Details with no heading of its own, Title, Public and Tags its first
// lines above Discussion, Public said once, Title changed there (Enter keeps, Escape does not) and the breadcrumb
// following, every label at one column and every value at another, alike, each tip its whole name first; a tag
// written there kept; the keys again closing it, the text where it was; opened at Comments by the gear, the keys
// bringing Details and then closing it; at a phone's width Details by the gear, the drawer's head naming it,
// Public switched on there kept, the switch in the text's colour and not the accent, nothing over anything else
// nor sideways (`propsdetails-*-<scheme>.png`).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, pageRowKept, sideSettled } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldAll } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `propsdetails-${process.pid}`;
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
    // In a tab of its own, as Ctrl opens it, and as a phone's tap does: a press alone peeks at it in the drawer (card 872, docpeek.mjs).
    await (how.isMobile ? line.tap() : line.click({ modifiers: ['Control'] }));
    await shown(page);
    return page;
  };
  /** The document drawn, its head and its text there. */
  const shown = async (page) => {
    await page.locator('.topic-post .ProseMirror p', { hasText: 'Closed on the first' }).waitFor();
  };
  const details = (page) => drawerAtRest(page).locator('.topic-drawer[data-pane="details"]');
  const prop = (page, name) => details(page).locator(`.topic-details-list > [data-prop="${name}"]`);
  /** The text's first line, by its box, and how far it is under the last line of the page's head (its icon's). */
  const under = async (page) => {
    const head = await boxOf(page.locator('.topic-icon-row'));
    const text = await boxOf(page.locator('.topic-post .ProseMirror p').first());
    return { head, text, gap: text.top - head.bottom };
  };

  // ── At a desk's width: nothing of the properties on the page ───────────
  const desk = await opened({ viewport: { width: 1280, height: 860 } });
  expect('no toggle for the properties in the top row', (await desk.locator('.topic-top .doc-props-toggle, .topic-top button[aria-label="Properties"]').count()) === 0);
  expect('nothing of the properties on the page', (await desk.locator('.topic-page .doc-prop, .doc-props-panel, .doc-props-dock').count()) === 0);
  const closed = await under(desk);
  expect(`the text right under the icon's line, nothing between, ${JSON.stringify(closed)}`, closed.gap >= 0 && closed.gap <= 40);
  await desk.screenshot({ path: `${out}/propsdetails-1-closed-${scheme}.png` });

  // ── Alt, Shift and R: the drawer at Details, the properties first ──────
  await desk.locator('.topic-post .ProseMirror p', { hasText: 'Nine to five' }).click();
  await desk.keyboard.press('End');
  await desk.keyboard.press('Alt+Shift+R');
  await prop(desk, 'tags').waitFor();
  expect('nothing typed by the keys', (await desk.locator('.topic-post .ProseMirror p').first().innerText()).trim() === 'Nine to five, most days.');
  const lines = await details(desk).locator('.topic-details-list dt').evaluateAll((all) =>
    all.map((dt) => {
      const dd = dt.nextElementSibling;
      const [a, b] = [dt.getBoundingClientRect(), dd.getBoundingClientRect()];
      return { label: dt.textContent.trim(), tip: dt.getAttribute('title'), left: a.left, valueLeft: b.left, size: getComputedStyle(dt).fontSize, colour: getComputedStyle(dt).color };
    }),
  );
  const labels = lines.map((one) => one.label);
  expect(`Public said once, as a property, got ${labels}`, labels.filter((one) => one === 'Public').length === 1);
  expect(`Title, then Tags and Public (as the library declares them, card 1057) the first lines, then the page's (its Web page first where it has one) and Discussion, got ${labels}`, labels.indexOf('Title') === 0 && labels.indexOf('Tags') === 1 && labels.indexOf('Public') === 2 && labels.indexOf('Template') === (labels[3] === 'Web page' ? 4 : 3) && labels.indexOf('Discussion') > labels.indexOf('Template') && labels.includes('Made'));
  // Each group under a quiet heading of its own, Properties then Page, apart from what follows by a rule (the owner).
  const groups = await details(desk).locator('.details-group').evaluateAll((all) => all.map((one) => [one.getAttribute('aria-label'), one.querySelector(':scope > .details-group-head')?.textContent ?? '', getComputedStyle(one).borderTopStyle]));
  expect(`For you, Properties, Page and the rest, each after the first ruled off, got ${JSON.stringify(groups)}`, JSON.stringify(groups.map(([name, head]) => [name, head])) === JSON.stringify([['For you', 'For youOnly you'], ['Properties', 'Properties'], ['Page', 'Page'], ['About it', '']]) && groups.slice(1).every(([, , rule]) => rule === 'solid') && groups[0][2] === 'none');
  const first = lines[0];
  expect(`one label column and one value column, each label alike, ${JSON.stringify(lines)}`, lines.every((one) => Math.abs(one.left - first.left) <= 0.5 && Math.abs(one.valueLeft - first.valueLeft) <= 0.5 && one.size === first.size && one.colour === first.colour));
  expect(`each label's tip its whole name first, ${JSON.stringify(lines.map((one) => one.tip))}`, lines.every((one) => (one.tip ?? '').startsWith(one.label)));
  expect('each property a label and its value', (await prop(desk, 'public').getByRole('switch', { name: 'Public' }).count()) === 1 && (await prop(desk, 'tags').locator('.doc-prop-empty').innerText()) === 'Empty');
  // The tool window attached (the owner): flush with the window's right edge from the page's top, over its top row on
  // that side, with the row of tabs across the top over both (card 1218), to the foot, square, no shadow, one rule at
  // its left, and the page beside it, never under it.
  const attached = await desk.evaluate(() => {
    const drawer = document.querySelector('.drawer');
    const style = getComputedStyle(drawer);
    const [box, row, view] = [drawer.getBoundingClientRect(), document.querySelector('.tabs').getBoundingClientRect(), document.querySelector('.view[data-focused="true"]') ?? document.querySelector('.view')];
    const top = view.querySelector('.page-top').getBoundingClientRect();
    return {
      right: window.innerWidth - box.right, bottom: window.innerHeight - box.bottom, level: box.top - top.top, rowOver: row.right - box.left,
      corners: style.borderTopLeftRadius, shadow: style.boxShadow, left: style.borderLeftStyle, others: [style.borderTopStyle, style.borderRightStyle, style.borderBottomStyle],
      page: view.getBoundingClientRect().right - box.left,
    };
  });
  expect(`the drawer attached at the right, square, ruled at its left, the page beside it, got ${JSON.stringify(attached)}`, Math.abs(attached.right) <= 0.5 && Math.abs(attached.bottom) <= 0.5 && Math.abs(attached.level) <= 0.5 && attached.rowOver > 0 && attached.corners === '0px' && attached.shadow === 'none' && attached.left === 'solid' && attached.others.every((one) => one === 'none') && attached.page <= 0.5);
  await desk.screenshot({ path: `${out}/propsdetails-2-details-${scheme}.png` });
  // The page keeps its own row beside its Details, none of it in the drawer's head (card 1241).
  await pageRowKept(desk, 'with its Details open beside it');

  // No name of its own in the drawer's head beside the page that says it (the owner): the Title in Details, changed there
  // as the breadcrumb changes it, and the breadcrumb following.
  expect("no heading in the drawer's head beside the page", (await drawerAtRest(desk).locator('.drawer-head h2').count()) === 0 && (await drawerAtRest(desk).getAttribute('aria-label')) === 'Opening hours');
  const retitle = async (from, to) => {
    await prop(desk, 'title').getByRole('button', { name: `Title: ${from}` }).click();
    const field = prop(desk, 'title').getByRole('textbox', { name: 'Title' });
    await field.waitFor();
    expect(`the field given the title chosen, got ${await field.inputValue()}`, (await field.inputValue()) === from && (await field.evaluate((one) => one === document.activeElement && one.selectionEnd - one.selectionStart === one.value.length)));
    await field.fill(to);
    await field.press('Enter');
    await desk.locator('.topic-top .topic-path-name', { hasText: new RegExp(`^${to}$`) }).waitFor({ timeout: 10000 }).catch(() => {
      throw new Error(`expected the breadcrumb to say ${to} once Title says it`);
    });
    await prop(desk, 'title').getByRole('button', { name: `Title: ${to}` }).waitFor();
  };
  await retitle('Opening hours', 'Opening times');
  // Escape keeps nothing of what was typed.
  await prop(desk, 'title').getByRole('button', { name: 'Title: Opening times' }).click();
  await prop(desk, 'title').getByRole('textbox', { name: 'Title' }).fill('Not kept');
  await prop(desk, 'title').getByRole('textbox', { name: 'Title' }).press('Escape');
  await prop(desk, 'title').getByRole('button', { name: 'Title: Opening times' }).waitFor();
  await desk.screenshot({ path: `${out}/propsdetails-2b-title-${scheme}.png` });
  await retitle('Opening times', 'Opening hours');

  // A tag written there, kept.
  await prop(desk, 'tags').getByRole('button', { name: 'Tags: Empty' }).click();
  const typing = prop(desk, 'tags').locator('.doc-prop-pick input');
  await typing.waitFor();
  await typing.fill('visiting');
  await typing.press('Enter');
  const tagged = await written(desk, () => prop(desk, 'tags').locator('dt').click());
  expect(`the tag kept, got ${JSON.stringify(tagged.data?.tags)}`, JSON.stringify(tagged.data?.tags) === '["visiting"]');
  await prop(desk, 'tags').locator('.tag', { hasText: 'visiting' }).waitFor();
  await desk.screenshot({ path: `${out}/propsdetails-3-tagged-${scheme}.png` });

  // ── The keys again: the drawer closed, the text where it was ───────────
  await desk.keyboard.press('Alt+Shift+R');
  await desk.locator('.drawer').waitFor({ state: 'detached' });
  const again = await under(desk);
  expect(`the text where it was, ${JSON.stringify([closed.text, again.text])}`, Math.abs(again.text.top - closed.text.top) <= 0.5 && Math.abs(again.text.left - closed.text.left) <= 0.5);

  // ── Opened at Comments by its gear: the keys bring Details, then close ─
  await desk.locator('.topic-top .topic-drawer-open').click();
  await drawerAtRest(desk).getByRole('tab', { name: /^Comments/ }).click();
  await drawerAtRest(desk).locator('.topic-drawer[data-pane="comments"]').waitFor();
  await desk.keyboard.press('Alt+Shift+R');
  await prop(desk, 'tags').locator('.tag', { hasText: 'visiting' }).waitFor();
  await desk.keyboard.press('Alt+Shift+R');
  await desk.locator('.drawer').waitFor({ state: 'detached' });

  // ── At a phone's width: Details by the gear ────────────────────────────
  const phone = await opened({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  expect('nothing of the properties on the page on a phone', (await phone.locator('.topic-page .doc-prop').count()) === 0);
  await phone.locator('.topic-top .topic-drawer-open').tap();
  const tab = drawerAtRest(phone).getByRole('tab', { name: 'Details', exact: true });
  if ((await tab.getAttribute('aria-selected')) !== 'true') await tab.tap();
  // On a phone the drawer lies over the whole page, and says what it is of.
  expect('the drawer named in its head on a phone', (await drawerAtRest(phone).locator('.drawer-head h2').innerText()) === 'Opening hours');
  await pageRowKept(phone, 'with its Details over it on a phone');
  const switched = prop(phone, 'public').getByRole('switch', { name: 'Public' });
  await switched.waitFor();
  await written(phone, () => switched.tap());
  expect('Public switched on in Details', await switched.isChecked());
  // On is drawn in the words' own colour, a grey's, never the accent (the owner: orange is the bell's dot, the rail's mark
  // and a chosen tab's line alone). Read once its colour has come to it: the track's colour goes over a moment as it is switched.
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
  const wrong = await pageCrowded(phone, '.drawer');
  expect(`nothing over anything else in the drawer on a phone: ${wrong.join('; ')}`, wrong.length === 0);
  const sideways = await phone.evaluate(() => [document.documentElement, document.querySelector('.drawer')].map((one) => one.scrollWidth - one.clientWidth));
  expect(`nothing to scroll sideways on a phone, got ${sideways}`, sideways.every((one) => one <= 0));
  await phone.screenshot({ path: `${out}/propsdetails-4-phone-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/propsdetails-failed-${nth}.png` }).catch(() => undefined);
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
