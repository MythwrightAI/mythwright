// A page's Design panel (card 1221, P1 and P3; `docs/pages.md`, *Design*): at
// 1280 and at 390 wide, Design stands in the page's top row where Aa stood, and
// opens the panel in the page's drawer (the whole screen on a phone), its parts
// in order (This page, Blocks, The block chosen, Preview, Branches), no For you;
// pressed again, or Alt, Shift and B, it closes; the key opens it too, and the
// command palette offers it. For you is the first group of Details under the
// gear (card 1485), and changes Aa's six as Aa did (kept with the account, worn
// by the page), the key bringing Design back after. This page's Web page switch draws the page as a
// web page (its sections across the column), says it saved, is on in Details'
// Page group too, is kept with the page, and is seen by Grace's window without
// anything saved or read again by her. Preview draws the page at a phone's and
// a tablet's width in place, the columns one over another at a phone's. At
// 1280, a block pressed on the page is chosen by its id, outlined and named in
// the panel; one with no id is given one, written into its own text.
//
//   DAEMON=../target/debug/factory node scripts/designpanel.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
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
const data = join(out, 'designpanel-data');
const home = join(out, 'designpanel-home');
const shot = (name) => join(out, `designpanel-${name}.png`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// A home of its own, so that nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const BODY = [
  '```section',
  'id: hero',
  'background: color.surface-raised',
  '# Handmade stoneware',
  'Thrown and glazed in our studio by the river.',
  '```',
  '',
  '````columns',
  '### Made by hand',
  'Every piece is thrown on the wheel.',
  '---',
  '### Glazes we mix',
  'Lead-free and food safe.',
  '````',
  '',
  '```section',
  'id: visit',
  'background: color.accent',
  '## Visit on Saturdays',
  '```',
  '',
].join('\n');

const PARTS = ['This page', 'Blocks', 'The block chosen', 'Preview', 'Branches'];

let failed = null;
let lastPage = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('design', 'init', 'shop');
  // Grace, a member of the factory, reads the page in a window of her own.
  await cli('tier', 'premium');
  const code = JSON.parse((await cli('invite', '--json')).stdout).code;
  const joined = await fetch(`${url}/api/auth/register`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ email: 'grace@example.com', name: 'Grace', password: 'correct horse', invite: code }) });
  if (!joined.ok) throw new Error(`Grace was not registered: ${joined.status} ${await joined.text()}`);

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
  const signedIn = async (who, width, height, path) => {
    const context = await browser.newContext({ viewport: { width, height }, isMobile: width < 500, hasTouch: width < 500 });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(`${who}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill(`${who}@example.com`);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}${path}`);
    return { context, page };
  };
  // Pictures are taken once nothing is moving (the drawer coming in or going), as the page then shows.
  const settled = (page) => page.waitForFunction(() => document.getAnimations().every((one) => one.playState !== 'running'), null, { timeout: 10000 }).catch(() => {});
  const picture = async (page, name) => {
    await settled(page);
    await page.screenshot({ path: shot(name) });
  };
  const waitFor = async (page, what, holds, arg, timeout = 10000) => {
    await page.waitForFunction(holds, arg, { timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };

  for (const [width, height] of [[1280, 900], [390, 844]]) {
    const phone = width < 500;
    const title = `Fern and Kiln at ${width}`;
    const topic = JSON.parse((await cli('page', 'make', title, '--body', BODY, '--project', 'shop', '--json')).stdout).id;
    await cli('record', 'set', topic, 'page_template=article-page', 'page_hero=none');
    const path = `/topic/${encodeURIComponent(title)}`;
    const { context, page } = await signedIn('ada', width, height, path);
    lastPage = page;
    const grace = await signedIn('grace', width, height, path);
    const top = page.locator('.view .topic-page:not([data-peek]) .page-top').first();
    await page.locator('.topic-article .laid-section').first().waitFor();
    await grace.page.locator('.topic-article .laid-section').first().waitFor();

    // ---- Design where Aa was: no Aa in the page's top row.
    const design = top.getByRole('button', { name: 'Design', exact: true });
    await design.waitFor();
    expect(`no Aa in the page's top row at ${width}`, (await top.getByRole('button', { name: 'Appearance', exact: true }).count()) === 0);
    expect(`the page drawn as a plain document before it is switched at ${width}`, (await page.locator('.topic-page[data-web]').count()) === 0);
    await picture(page, `closed-${width}`);

    // ---- Pressed: the panel, its parts in order; on a phone, over the whole screen.
    const panel = page.getByRole('region', { name: 'Design', exact: true });
    await design.click();
    await panel.waitFor();
    const parts = await panel.locator('.design-part').evaluateAll((all) => all.map((one) => one.getAttribute('data-part')));
    expect(`the panel's parts in order at ${width}, got ${parts.join(', ')}`, parts.join('|') === PARTS.join('|'));
    expect(`Design pressed at ${width}`, (await design.getAttribute('aria-pressed')) === 'true');
    // The drawer it is in, once it has come in: the whole phone, or the right of the page.
    await waitFor(
      page,
      `the panel ${phone ? 'across the whole phone' : 'on the right of the page'} at ${width}`,
      ({ phone, width }) => {
        const box = document.querySelector('.design-pane')?.closest('.drawer')?.getBoundingClientRect();
        return box !== undefined && (phone ? box.left <= 1 && box.width >= width - 2 : box.left > width / 2 && box.right <= width + 1);
      },
      { phone, width },
    );
    await picture(page, `panel-${width}`);

    // ---- Pressed again it closes (on a phone the panel covers the button: the key closes it there).
    if (phone) await page.keyboard.press('Alt+Shift+B');
    else await design.click();
    await panel.waitFor({ state: 'detached' });
    // ---- The key opens it and closes it.
    await page.keyboard.press('Alt+Shift+B');
    await panel.waitFor();
    await page.keyboard.press('Alt+Shift+B');
    await panel.waitFor({ state: 'detached' });
    // ---- The command palette offers it, and runs it.
    await page.keyboard.press('Control+Shift+P');
    await page.locator('.palette-input').fill('Design this page');
    const offered = page.locator('.command-line[data-command="page.design"]');
    await offered.waitFor();
    await offered.click();
    await panel.waitFor();

    // ---- For you is not Design's: it is the first group of Details, under the gear (card 1485).
    expect(`no For you in Design at ${width}`, (await panel.locator('.design-part[data-part="For you"]').count()) === 0);
    await page.keyboard.press('Alt+Shift+B');
    await panel.waitFor({ state: 'detached' });
    await top.locator('.topic-drawer-open').click();
    const details = page.locator('.topic-drawer[data-pane="details"] .topic-details[role="tabpanel"]');
    await details.waitFor();
    const groups = await details.locator(':scope > section').evaluateAll((all) => all.map((one) => one.getAttribute('aria-label')));
    expect(`For you the first group of Details, then Properties, at ${width}, got ${groups.join(', ')}`, groups[0] === 'For you' && groups[1] === 'Properties');
    // ---- For you: Aa's six, changed as Aa changed them, kept with the account.
    const forYou = details.locator('.design-part[data-part="For you"]');
    expect(`For you to hold Aa's six at ${width}`, (await forYou.getByRole('radiogroup').count()) === 6);
    expect(`For you marked Only you at ${width}`, (await forYou.locator('.design-whose').innerText()).trim() === 'Only you');
    const sixth = await forYou.getByRole('radiogroup').evaluateAll((all) => all.map((one) => one.getAttribute('aria-label')));
    expect(`For you's six Text, Width, Colour, Contents, Typeface and Page at ${width}, got ${sixth.join(', ')}`, sixth.join('|') === 'Text|Width|Colour|Contents|Typeface|Page');
    // Inside the drawer, and nothing of it over anything else in it.
    await waitFor(
      page,
      `For you inside the drawer at ${width}`,
      () => {
        const drawer = document.querySelector('.topic-drawer')?.closest('.drawer')?.getBoundingClientRect();
        const part = document.querySelector('.topic-drawer .design-part[data-part="For you"]')?.getBoundingClientRect();
        return !!drawer && !!part && part.width > 0 && part.left >= drawer.left - 1 && part.right <= drawer.right + 1;
      },
    );
    await picture(page, `foryou-${width}`);
    const keeping = page.waitForResponse((answer) => answer.url().endsWith('/api/appearance') && answer.request().method() === 'PUT');
    await forYou.locator('[data-appearance="typeface=serif"]').click();
    await waitFor(page, `Serif worn by the page at ${width}`, () => document.documentElement.dataset.readFace === 'serif');
    // Kept with her account, as Aa kept it: read as her terminal is signed in, once the client said it.
    await keeping;
    const kept = JSON.parse((await cli('api', 'GET', '/api/appearance')).stdout);
    expect(`Serif kept with Ada's account, got ${JSON.stringify(kept)}`, kept?.appearance?.typeface === 'serif');
    // Hers alone: Grace's window still reads the page in its usual typeface.
    expect(`Grace's page not in Serif at ${width}`, (await grace.page.evaluate(() => document.documentElement.dataset.readFace ?? '')) !== 'serif');
    await forYou.locator('[data-appearance="typeface=sans"]').click();
    await waitFor(page, `Sans worn again at ${width}`, () => document.documentElement.dataset.readFace !== 'serif');
    // The key brings Design back from Details.
    await page.keyboard.press('Alt+Shift+B');
    await panel.waitFor();

    // ---- This page: the Web page switch, first; switched on, the page is drawn as a web page, saved for everyone.
    const thisPage = panel.locator('.design-part[data-part="This page"]');
    expect(`the switch the first row of This page at ${width}`, (await thisPage.locator('dt').first().innerText()).trim() === 'Web page');
    const narrow = await page.evaluate(() => {
      const section = document.querySelector('.topic-article .laid-section')?.getBoundingClientRect();
      return section ? section.width : 0;
    });
    await thisPage.getByRole('switch', { name: 'Web page' }).check();
    await page.locator('.topic-page[data-web]').first().waitFor();
    await panel.getByText('Saved, live for everyone').waitFor();
    await thisPage.getByText('On: drawn as a web page').waitFor();
    const read = JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page.data;
    expect(`the switch kept with the page, got ${JSON.stringify(read.page_web)}`, read.page_web === true);
    expect('the page’s text unchanged by the switch', read.body === BODY);
    // Its sections across the column, edge to edge, wider than they were drawn in the reading column.
    const wide = await page.evaluate(() => document.querySelector('.topic-article .laid-section')?.getBoundingClientRect().width ?? 0);
    expect(`a section drawn wider as a web page at ${width} (${narrow} then ${wide})`, wide > narrow);
    const over = await page.evaluate(() => [...document.querySelectorAll('.view')].map((one) => one.scrollWidth - one.clientWidth).filter((by) => by > 0));
    expect(`nothing of the web page wider than where it is read at ${width}, got ${over.join(', ')}`, over.length === 0);
    await picture(page, `web-${width}`);

    // ---- Grace's window sees it at once, with nothing pressed or read again by her.
    await waitFor(grace.page, `Grace's window drawing the page as a web page at ${width}`, () => document.querySelector('.topic-page[data-web]') !== null, undefined, 20000);
    await picture(grace.page, `grace-${width}`);

    // ---- Preview: at a phone's width, the page as wide as a phone, its columns one over another; at a tablet's; back.
    const preview = panel.locator('.design-part[data-part="Preview"]');
    await preview.getByRole('radio', { name: 'Phone 390' }).click();
    await page.locator('.topic-page[data-preview="phone"]').first().waitFor();
    const atPhone = await page.evaluate(() => {
      const article = document.querySelector('.topic-page[data-preview] .topic-article')?.getBoundingClientRect();
      const columns = [...document.querySelectorAll('.topic-article .laid-columns > .laid-column')].map((one) => one.getBoundingClientRect());
      return { width: article?.width ?? 0, stacked: columns.length === 2 && Math.abs(columns[0].left - columns[1].left) < 2 && columns[1].top > columns[0].top };
    });
    expect(`the page 390 wide at a phone's width at ${width}, got ${JSON.stringify(atPhone)}`, atPhone.width > 0 && atPhone.width <= 392);
    expect(`the columns one over another at a phone's width at ${width}, got ${JSON.stringify(atPhone)}`, atPhone.stacked);
    if (!phone) await picture(page, `preview-phone-${width}`);
    await preview.getByRole('radio', { name: 'Tablet 768' }).click();
    await page.locator('.topic-page[data-preview="tablet"]').first().waitFor();
    const atTablet = await page.evaluate(() => document.querySelector('.topic-page[data-preview] .topic-article')?.getBoundingClientRect().width ?? 0);
    expect(`the page at most 768 wide at a tablet's width at ${width}, got ${atTablet}`, atTablet > 0 && atTablet <= 770);
    if (!phone) await picture(page, `preview-tablet-${width}`);
    await preview.getByRole('radio', { name: 'Desktop' }).click();
    await waitFor(page, `no preview at a desktop's width at ${width}`, () => document.querySelector('.topic-page[data-preview]') === null);

    if (!phone) {
      // ---- A block pressed on the page is chosen by its id: outlined, and named in the panel.
      await page.locator('.topic-article [data-block="visit"]').first().click();
      await page.locator('.topic-article [data-block="visit"][data-chosen]').first().waitFor();
      await panel.locator('.design-chosen[data-chosen-block="visit"]').getByText('Section').waitFor();
      await picture(page, `chosen-${width}`);
      // One that says no id is given one, written into its own text, and chosen by it.
      await page.locator('.topic-article .laid-columns').first().click({ position: { x: 4, y: 4 } });
      await waitFor(page, 'the columns given an id and outlined', () => {
        const columns = document.querySelector('.topic-article .laid-columns');
        return columns?.hasAttribute('data-block') && columns.hasAttribute('data-chosen');
      });
      const named = await page.locator('.topic-article .laid-columns').first().getAttribute('data-block');
      await panel.locator(`.design-chosen[data-chosen-block="${named}"]`).getByText('Columns').waitFor();
      await waitFor(page, 'the page saved', () => document.querySelector('.topic-top .topic-saved')?.dataset.said === 'Saved', undefined, 20000);
      const body = JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page.data.body;
      expect(`the columns' id written into their text (${JSON.stringify(body)})`, new RegExp(`\`{3,}columns\nid: ${named}\n`).test(body) && (body.match(/^id: /gm) ?? []).length === 3);
      await picture(page, `named-${width}`);
    }

    // ---- The switch is in Details' Page group too, first, on; switched off there, the page is a plain document again.
    if (phone) await page.keyboard.press('Alt+Shift+B');
    else await design.click();
    await panel.waitFor({ state: 'detached' });
    await top.locator('.topic-drawer-open').click();
    const group = page.getByRole('region', { name: 'Page' }).or(page.locator('section[aria-label="Page"]')).first();
    await group.waitFor();
    expect(`the switch the first row of Details' Page group at ${width}`, (await group.locator('dt').first().innerText()).trim() === 'Web page');
    const inDetails = group.getByRole('switch', { name: 'Web page' });
    expect(`the switch on in Details at ${width}`, await inDetails.isChecked());
    await picture(page, `details-${width}`);
    await inDetails.uncheck();
    await waitFor(page, `the page a plain document again at ${width}`, () => document.querySelector('.topic-page[data-web]') === null);
    await waitFor(grace.page, `Grace's window a plain document again at ${width}`, () => document.querySelector('.topic-page[data-web]') === null, undefined, 20000);
    await grace.context.close();
    await context.close();
  }

  expect(`no errors on the page (${problems.join('; ')})`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  await lastPage?.screenshot({ path: shot('failed') }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`designpanel: all good; pictures in ${out}`);
