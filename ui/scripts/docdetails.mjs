// A library document's Details in its drawer, as one list (card 842): its
// properties first (its Title, and card 840: Tags and Public, as declared, card 1057), the
// page's lines (Discussion, In, Under, Made) and its file's (Path, Library,
// Size, Changed) at one label column, each label the same size and its
// value starting at the same point, the two groups as far apart as any two
// lines; a label cut where it is long, its whole name its tip (a property's
// saying after it where it is kept); Public said once; and the links
// there (the page it is under, Its history) text links in the theme's
// colours, never the accent. What can be done with it under them (Preview
// as published … Delete this file…) has each icon at the labels' left and
// its words at one gap after it, the rule over them and Its history on that
// edge too, at 1280 and at 390 (card 1220, `docdetails-doings-*.png`).
//
//   DAEMON=../target/debug/factory node scripts/docdetails.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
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
const own = `docdetails-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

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
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  const docs = join(data, 'projects', 'shop', 'docs');
  await rm(docs, { recursive: true, force: true });
  await mkdir(join(docs, 'days'), { recursive: true });
  await writeFile(join(docs, 'days.md'), '# Days\n\nEach day.\n');
  await writeFile(join(docs, 'days', 'thursday.md'), '# Thursday\n\nWhat happened.\n');
  await cli('apply', 'std/docs', '--project', 'shop');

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/shop/repo/docs/days/thursday.md`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.topic-post p', { hasText: 'What happened.' }).waitFor();
  await page.locator('.topic-top .topic-drawer-open').click();
  const drawer = drawerAtRest(page);
  await drawer.getByRole('tab', { name: 'Details', exact: true }).click();
  await drawer.locator('.doc-details dt', { hasText: 'Path' }).waitFor();

  const read = () =>
    drawer.evaluate((one) => {
      const box = (el) => {
        const { left, right, top, bottom } = el.getBoundingClientRect();
        return { left, right, top, bottom };
      };
      const probe = document.createElement('span');
      document.body.append(probe);
      const colour = (said) => {
        probe.style.color = said;
        return getComputedStyle(probe).color;
      };
      const [text, accent] = [colour('var(--text)'), colour('var(--accent)')];
      probe.remove();
      const lines = [...one.querySelectorAll('.topic-details dt')].map((dt) => {
        const dd = dt.nextElementSibling;
        const style = getComputedStyle(dt);
        return {
          label: dt.textContent.trim(),
          tip: dt.getAttribute('title'),
          dt: box(dt),
          dd: box(dd),
          size: style.fontSize,
          cut: style.textOverflow === 'ellipsis' && style.whiteSpace === 'nowrap' && style.overflow === 'hidden',
        };
      });
      const links = [...one.querySelectorAll('.topic-details a, .topic-details button.link')].map((link) => ({ words: link.textContent.trim(), colour: getComputedStyle(link).color, line: getComputedStyle(link).textDecorationLine }));
      return { lines, links, text, accent };
    });
  const now = await read();
  const said = JSON.stringify(now.lines.map((one) => [one.label, Math.round(one.dt.left), Math.round(one.dd.left), one.size]));
  const labels = now.lines.map((one) => one.label);
  expect(`the properties first, then both groups, got ${labels}`, labels[0] === 'Title' && labels[1] === 'Tags' && labels[2] === 'Public' && labels[3] === 'Web page' && labels[4] === 'Template' && labels.indexOf('Discussion') > 4 && ['Under', 'Made', 'Path', 'Library', 'Size'].every((one) => labels.includes(one)));
  expect(`Public said once, got ${labels}`, labels.filter((one) => one === 'Public').length === 1);
  const first = now.lines[0];
  expect(`every label at one left, each the same size, ${said}`, now.lines.every((one) => Math.abs(one.dt.left - first.dt.left) <= 0.5 && one.size === first.size));
  expect(`every value starting at one point, ${said}`, now.lines.every((one) => Math.abs(one.dd.left - first.dd.left) <= 0.5));
  // The two groups as far apart as two lines of one: Made, then Path.
  const at = (label) => now.lines.find((one) => one.label === label);
  const gaps = now.lines.slice(1).map((one, nth) => one.dt.top - now.lines[nth].dt.bottom);
  const between = at('Path').dt.top - at('Made').dt.bottom;
  const usual = Math.min(...gaps);
  expect(`Made and Path as far apart as other lines, ${between} against ${usual}`, between <= usual + 4 && between >= usual - 0.5);
  expect(`each label cut where it is long, its whole name its tip, ${JSON.stringify(now.lines.map((one) => [one.label, one.tip, one.cut]))}`, now.lines.every((one) => one.cut && (one.tip === one.label || one.tip.startsWith(`${one.label}. `))));
  const linked = now.links.map((one) => one.words);
  expect(`the page it is under and Its history among the links, got ${linked}`, linked.includes('Days') && linked.includes('Its history'));
  expect(`the links in the text's colour, underlined, never the accent, ${JSON.stringify(now)}`, now.links.every((one) => one.colour === now.text && one.colour !== now.accent && one.line.includes('underline')));
  await page.screenshot({ path: `${out}/docdetails-${scheme}.png`, clip: await drawer.evaluate((one) => {
    const { left, top, width } = one.getBoundingClientRect();
    return { x: left, y: top, width, height: Math.min(560, window.innerHeight - top) };
  }) });

  // ---- what can be done with it, on the labels' edge (card 1220) ---------------------------------------------------
  /**
   * Each action's icon at the labels' left (card 1220; the owner, 2026-12-09: "the icons have a weird alignment with the
   * rest of the page"), its words after it at one gap; the rule over them and Its history on that edge too.
   */
  const lined = async (width) => {
    const doings = drawer.locator('.doc-doings');
    await doings.scrollIntoViewIfNeeded();
    const laid = await drawer.evaluate((one) => {
      const left = (el) => el.getBoundingClientRect().left;
      const label = one.querySelector('.topic-details dt');
      const words = (button) => {
        const range = document.createRange();
        const text = [...button.childNodes].find((node) => node.nodeType === Node.TEXT_NODE && node.textContent.trim());
        range.selectNodeContents(text);
        return range.getBoundingClientRect().left;
      };
      return {
        label: left(label),
        rule: left(one.querySelector('.doc-doings')),
        history: left(one.querySelector('.doc-history')),
        doings: [...one.querySelectorAll('.doc-doing')].map((button) => {
          const mark = button.querySelector('.doc-doing-mark');
          const drawn = mark.querySelector('svg, img, span') ?? mark;
          return { said: button.textContent.trim(), icon: left(drawn), mark: mark.getBoundingClientRect().right, words: words(button) };
        }),
      };
    });
    const said = `at ${width}: ${JSON.stringify(laid)}`;
    expect(`each action's icon at the labels' left, ${said}`, laid.doings.length >= 5 && laid.doings.every((one) => Math.abs(one.icon - laid.label) <= 1));
    const gap = laid.doings[0].words - laid.doings[0].icon;
    expect(`each action's words at one gap after its icon, ${said}`, laid.doings.every((one) => Math.abs(one.words - one.icon - gap) <= 1));
    expect(`the rule over them and Its history on the labels' edge, ${said}`, Math.abs(laid.rule - laid.label) <= 1 && Math.abs(laid.history - laid.label) <= 1);
    await page.screenshot({ path: `${out}/docdetails-doings-${width}-${scheme}.png`, clip: await drawer.evaluate((one) => {
      const box = one.querySelector('.doc-doings').getBoundingClientRect();
      const { left, width } = one.getBoundingClientRect();
      return { x: left, y: Math.max(0, box.top - 140), width, height: Math.min(box.height + 160, window.innerHeight - Math.max(0, box.top - 140)) };
    }) });
  };
  await lined(1280);
  await page.setViewportSize({ width: 390, height: 860 });
  await page.goto(`${url}/shop/repo/docs/days/thursday.md`);
  await page.locator('.topic-post p', { hasText: 'What happened.' }).waitFor();
  await page.locator('.topic-top .topic-drawer-open').click();
  await drawer.getByRole('tab', { name: 'Details', exact: true }).click();
  await drawer.locator('.doc-details dt', { hasText: 'Path' }).waitFor();
  await lined(390);

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/docdetails-failed-${scheme}.png` }).catch(() => undefined);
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
