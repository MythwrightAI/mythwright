// Settings as Notion's are (card 984; the owner, of the row of seventeen links card 939 put across its top: "when did
// i agree to listing all the nav items like this?"): `views/settings.tsx`.
//
//   DAEMON=../target/debug/factory node scripts/settingsnav.mjs [out-dir]
//
// Ada, the owner, opens System (Settings until card 1116): a list of its sections down the left under small headings
// (Account, Workspace, Security, This machine, Developer, Version), the first shown alone on the right, and no row of links. Pressing Secrets shows it alone,
// and the address says `/system/secrets` (System since card 1116); an address of a section opens it there. Up and down move along the
// list and Enter shows. The Workspace section ends with Remove this workspace, which the list does not name. On a
// narrow window the list is a menu at the top, which shows a section as it is chosen. Each section of the list has its
// mark before its name (card 1108; the owner: "lets add icons for these"), the one of its kind, in the side panel's muted
// ink (the chosen one's in the words'), as wide as a side panel line's and as far from the words, every name beginning
// at one line; at a phone's 390 the menu has the chosen section's mark beside it, inside the screen. With the pointer
// over another section, the chosen one stays marked the strongest (`--bg3` and bold; the one pointed at `--bg2`). Each laid out by
// its boxes, with nothing over anything (`settingsnav-*-<scheme>.png`). The environment variables are those of
// walkthrough.mjs.
import { spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `settingsnav-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const { execFile } = await import('node:child_process');
const cli = (...args) => new Promise((done, failed) => execFile(binary, [...args, '--url', url], { cwd: repo, env }, (err, stdout) => (err ? failed(err) : done(stdout))));

let failed = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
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
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').getByRole('button', { name: 'System', exact: true }).click();
  await page.getByRole('heading', { name: 'System', level: 1 }).waitFor();

  // ── The list down the left, under its headings; the first shown alone; no row of links ──
  const nav = page.locator('.settings-nav');
  await nav.waitFor();
  const headings = await nav.locator('.settings-nav-heading').allInnerTexts();
  expect(`the groups, got ${headings}`, JSON.stringify(headings) === JSON.stringify(['Account', 'Workspace', 'Security', 'This machine', 'Developer', 'Version']));
  const items = await nav.locator('.settings-nav-item').allInnerTexts();
  for (const name of ['Appearance', 'Hotkeys', 'Code blocks', 'Links', 'Time', 'Following', 'What you are told', 'Workspace', 'People', 'Groups', 'Experiments', 'Elevated access', 'Devices', 'Secrets', 'Credentials']) {
    expect(`${name} listed, got ${items}`, items.includes(name));
  }
  expect(`no Plan in the list (card 1530), got ${items}`, !items.includes('Plan'));
  const developer = await nav.getByRole('group', { name: 'Developer', exact: true }).locator('.settings-nav-item').allInnerTexts();
  expect(`Code blocks alone under Developer (card 1544), got ${developer}`, JSON.stringify(developer.map((one) => one.trim())) === JSON.stringify(['Code blocks']));
  expect('Remove this workspace not in the list', !items.some((one) => one.includes('Remove')));
  // Each with its mark (card 1108), drawn as a side panel line's is.
  const MARKS = { appearance: 'design', hotkeys: 'keys', code: 'code', links: 'link', time: 'clock', following: 'eye', told: 'bell', views: 'table', workspace: 'home', people: 'person', groups: 'council', experiments: 'flask', elevated: 'shield', grants: 'link', devices: 'device', secrets: 'secret', credentials: 'key', memory: 'bars', logs: 'run', variables: 'environments', files: 'folder', trash: 'bin', version: 'mark' };
  const marked = await nav.locator('.settings-nav-item').evaluateAll((all) => {
    const probe = document.createElement('span');
    probe.style.color = 'var(--faint)';
    document.body.append(probe);
    const faint = getComputedStyle(probe).color;
    probe.remove();
    return all.map((item) => {
      const mark = item.querySelector('.settings-nav-mark');
      const sign = mark?.querySelector('svg')?.dataset.sign ?? null;
      const name = item.querySelector('.settings-nav-name')?.getBoundingClientRect();
      const at = mark?.getBoundingClientRect();
      return { section: item.dataset.section, sign, on: item.classList.contains('on'), muted: mark ? getComputedStyle(mark).color === faint : false, markLeft: at?.left, markWidth: at?.width, gap: at && name ? name.left - at.right : null, nameLeft: name?.left, middle: at && name ? Math.abs(at.top + at.height / 2 - (name.top + name.height / 2)) : null };
    });
  });
  for (const one of marked) expect(`${one.section} marked as ${MARKS[one.section]}, got ${JSON.stringify(one)}`, MARKS[one.section] !== undefined && one.sign === MARKS[one.section]);
  expect(`every mark but the chosen one's in the side panel's muted ink, got ${JSON.stringify(marked)}`, marked.every((one) => one.on || one.muted));
  expect(`every mark as wide as a side panel line's, as far from its name, and level with it, got ${JSON.stringify(marked)}`, marked.every((one) => Math.abs(one.markWidth - 14) < 0.5 && Math.abs(one.gap - 7) < 0.5 && one.middle < 1.5));
  expect(`every name beginning at one line, got ${JSON.stringify(marked.map((one) => one.nameLeft))}`, new Set(marked.map((one) => Math.round(one.nameLeft))).size === 1 && new Set(marked.map((one) => Math.round(one.markLeft))).size === 1);
  expect('no row of links across the top', (await page.locator('.settings-sections').count()) === 0);
  const shown = page.locator('.settings-shown');
  // Theme is a part of Appearance (card 1053): no section of its own, the first section Appearance with Theme in it.
  expect('Theme not a section of its own', !items.includes('Theme'));
  expect('one section shown, the first: Appearance, its Theme in it', (await shown.getAttribute('data-section')) === 'appearance' && (await shown.locator('.panel-head > h2').first().innerText()) === 'Appearance' && (await shown.getByRole('radiogroup', { name: 'Theme' }).count()) === 1);
  const left = await nav.boundingBox();
  const right = await shown.boundingBox();
  expect(`the list at the left of what it shows, got ${JSON.stringify([left, right])}`, left && right && left.x + left.width <= right.x + 1 && Math.abs(left.y - right.y) < 40);
  const crowded = await pageCrowded(page, '.settings-page');
  expect(`nothing over anything: ${crowded.join('; ')}`, crowded.length === 0);
  await page.screenshot({ path: `${out}/settingsnav-1-theme-${scheme}.png` });

  // ── Secrets pressed: shown alone, its address said ──
  await nav.locator('[data-section="secrets"]').click();
  await page.locator('.settings-shown[data-section="secrets"]').waitFor();
  await page.waitForFunction(() => location.pathname === '/system/secrets');
  expect('the pressed one marked', (await nav.locator('[data-section="secrets"]').getAttribute('aria-current')) === 'page');
  await page.screenshot({ path: `${out}/settingsnav-2-secrets-${scheme}.png` });

  // ── The pointer over another section: the chosen one stays marked the strongest (the client's grey of a thing chosen,
  //    `--bg3`, and bold), the one pointed at a step lighter (`--bg2`), as the About page's list has it ──
  await nav.locator('[data-section="devices"]').hover();
  const marks = await nav.evaluate((list) => {
    const drawn = (colour) => {
      const probe = document.createElement('span');
      probe.style.backgroundColor = colour;
      document.body.append(probe);
      const said = getComputedStyle(probe).backgroundColor;
      probe.remove();
      return said;
    };
    const of = (one) => ({ ground: getComputedStyle(one).backgroundColor, weight: Number(getComputedStyle(one).fontWeight), hovered: one.matches(':hover') });
    return { chosen: of(list.querySelector('[data-section="secrets"]')), pointed: of(list.querySelector('[data-section="devices"]')), bg2: drawn('var(--bg2)'), bg3: drawn('var(--bg3)') };
  });
  expect(
    `the chosen section marked stronger than the one pointed at, got ${JSON.stringify(marks)}`,
    marks.pointed.hovered && marks.chosen.ground === marks.bg3 && marks.pointed.ground === marks.bg2 && marks.bg2 !== marks.bg3 && marks.chosen.weight >= 600 && marks.pointed.weight < 600,
  );
  await page.screenshot({ path: `${out}/settingsnav-2-pointed-${scheme}.png` });
  // Pointed at itself, the chosen one is as it was.
  await nav.locator('[data-section="secrets"]').hover();
  const itself = await nav.locator('[data-section="secrets"]').evaluate((one) => getComputedStyle(one).backgroundColor);
  expect(`the chosen one as it was with the pointer on it, got ${itself} for ${marks.bg3}`, itself === marks.bg3);

  // ── A long section scrolls by itself; the list and the title never move, and another section shows from its top
  //    (card 1056) ──
  await nav.locator('[data-section="hotkeys"]').click();
  await page.locator('.settings-shown[data-section="hotkeys"]').waitFor();
  const still = () =>
    page.evaluate(() => {
      const box = (one) => one && one.getBoundingClientRect();
      const list = box(document.querySelector('.settings-nav'));
      const title = box(document.querySelector('.settings-page > .view-head h1'));
      const shown = document.querySelector('.settings-shown');
      return { list: list && [list.x, list.y], title: title && [title.x, title.y], scrolled: shown?.scrollTop ?? -1, room: shown ? shown.scrollHeight - shown.clientHeight : 0 };
    });
  const before = await still();
  expect(`Keys taller than its room, so that it scrolls, got ${JSON.stringify(before)}`, before.room > 100);
  await page.locator('.settings-shown').evaluate((shown) => (shown.scrollTop = 600));
  const scrolled = await still();
  expect(`the section scrolled, the list and the title where they were, got ${JSON.stringify([before, scrolled])}`, scrolled.scrolled > 0 && JSON.stringify(scrolled.list) === JSON.stringify(before.list) && JSON.stringify(scrolled.title) === JSON.stringify(before.title));
  await nav.locator('[data-section="code"]').click();
  await page.locator('.settings-shown[data-section="code"]').waitFor();
  const after = await still();
  expect(`another section from its top, the list and the title where they were, got ${JSON.stringify([before, after])}`, after.scrolled === 0 && JSON.stringify(after.list) === JSON.stringify(before.list) && JSON.stringify(after.title) === JSON.stringify(before.title));

  // ── An address of a section opens Settings there ──
  await page.goto(`${url}/settings/devices`);
  await page.locator('.settings-shown[data-section="devices"]').waitFor();

  // ── Up and down move along the list; Enter shows ──
  await nav.locator('[data-section="devices"]').focus();
  await page.keyboard.press('ArrowDown');
  expect('down to the next', (await page.evaluate(() => document.activeElement?.dataset.section)) === 'secrets');
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowUp');
  expect('up past where it began', (await page.evaluate(() => document.activeElement?.dataset.section)) === 'grants');
  await page.keyboard.press('Enter');
  await page.locator('.settings-shown[data-section="grants"]').waitFor();

  // ── The Workspace section ends with its removal ──
  await nav.locator('[data-section="workspace"]').click();
  const workspace = page.locator('.settings-shown[data-section="workspace"]');
  await workspace.getByRole('heading', { name: 'Remove this workspace' }).waitFor();
  const last = await workspace.evaluate((section) => [...section.querySelectorAll(':scope > .panel, :scope > section, :scope > div')].filter((one) => one.getBoundingClientRect().height > 0).at(-1)?.textContent ?? '');
  expect(`its removal last in the section, got ${last.slice(0, 60)}`, last.includes('Remove this workspace'));
  await page.screenshot({ path: `${out}/settingsnav-3-workspace-${scheme}.png` });

  // ── A narrow window: a menu at the top ──
  await page.setViewportSize({ width: 600, height: 860 });
  const menu = page.locator('.settings-menu select');
  await menu.waitFor();
  expect('the list put away', !(await nav.isVisible()));
  const menuBox = await menu.boundingBox();
  const shownBox = await page.locator('.settings-shown').boundingBox();
  expect(`the menu over what it shows, got ${JSON.stringify([menuBox, shownBox])}`, menuBox && shownBox && menuBox.y + menuBox.height <= shownBox.y + 1);
  await menu.selectOption('hotkeys');
  await page.locator('.settings-shown[data-section="hotkeys"]').waitFor();
  const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(`nothing scrolling sideways, got ${sideways}`, sideways <= 0);
  await page.screenshot({ path: `${out}/settingsnav-4-narrow-${scheme}.png` });

  // ── A phone's 390: the menu with the chosen section's mark beside it, inside the screen ──
  const phone = await browser.newContext({ storageState: await page.context().storageState(), viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: scheme });
  const small = await phone.newPage();
  small.on('pageerror', (err) => problems.push(err.message));
  await small.goto(`${url}/settings/keys`);
  await small.locator('.settings-shown[data-section="hotkeys"]').waitFor();
  const phoneMenu = small.locator('.settings-menu');
  expect('the keys\' mark beside the menu', (await phoneMenu.locator('.settings-nav-mark svg').getAttribute('data-sign')) === 'keys');
  await phoneMenu.locator('select').selectOption('devices');
  await small.locator('.settings-shown[data-section="devices"]').waitFor();
  expect('the devices\' mark once Devices is chosen', (await phoneMenu.locator('.settings-nav-mark svg').getAttribute('data-sign')) === 'device');
  const inside = await small.evaluate(() => {
    const box = (one) => one.getBoundingClientRect();
    const [mark, select] = [box(document.querySelector('.settings-menu .settings-nav-mark')), box(document.querySelector('.settings-menu select'))];
    return { mark: [mark.left, mark.right, mark.top + mark.height / 2], select: [select.left, select.right, select.top + select.height / 2], width: window.innerWidth, wide: document.documentElement.scrollWidth };
  });
  expect(`the mark before the menu, level with it, both inside the screen, got ${JSON.stringify(inside)}`, inside.mark[1] <= inside.select[0] && Math.abs(inside.mark[2] - inside.select[2]) < 2 && inside.mark[0] >= 0 && inside.select[1] <= inside.width && inside.wide <= inside.width);
  await small.screenshot({ path: `${out}/settingsnav-5-phone-${scheme}.png` });
  await phone.close();

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`Settings listed down the left, one section shown, its address said, and a menu on a narrow window; pictures are in ${out}`);
