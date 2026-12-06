// A card's Members, in its Details (`views/cardmembers.tsx`, `GET`/`POST
// /api/board/items/{id}/members`).
//
//   DAEMON=../target/debug/factory node scripts/cardmembers.mjs [out-dir]
//
// A project whose fleet reviews cards in review and has nobody to review
// them, so a card moved there waits for a person; and an agent of the
// project on a stand-in package, a few lines of shell that wait at a gate
// the check opens and then approve, so that while it looks it is seen to
// have the card; no agent's real program is started. Ada opens the card:
// its row of tabs has no Members, and its Details hold them under the
// card's fields, headed as those are (as small, as dim, as far in): nobody
// is on it yet. Add member offers the agent by part of its name, and Enter
// brings it on, said to be added, the card's form left unsaved and open;
// the head says Members (1). The tabs say how many each holds, History,
// and Comments once something is said, each count within its tab's box; at the
// drawer's usual width and at a phone's, every tab's name is whole, in
// sight or reached by scrolling the row, and the one showing whole in
// sight, the last too once chosen; and on a phone the Members are in the
// card's Details, no wider than the drawer. In its
// settings she makes it a reviewer here and has it answer only when
// named: the card's review begins at once with the agent seated, and its
// line says it is in its review and has the card now. Its name pressed
// opens the agent in the drawer, with the line back to the card's Details,
// which goes back there with the Members where they were, in sight. The gate opened, the agent approves and the card
// is done, its History saying who brought the agent on and made it a
// reviewer. Nothing of the drawer lies over anything else. The environment
// variables are those of walkthrough.mjs; `SHOTS_TO` copies the picture of
// the Members there.
import { execFile, spawn } from 'node:child_process';
import { chmod, copyFile, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'cardmembers-data');
const home = join(out, 'cardmembers-home');
const gate = join(home, 'go');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });

/** The stand-in package: it waits at the gate (two minutes at most), then approves. */
async function stand(name) {
  const dir = join(home, name);
  await mkdir(dir, { recursive: true });
  const program = join(dir, 'stand');
  await writeFile(
    program,
    `#!/bin/sh
cat > /dev/null
n=0
while [ ! -f '${gate}' ] && [ $n -lt 1200 ]; do sleep 0.1; n=$((n + 1)); done
printf '{"text": "It does what the card asks.\\\\nDECISION: approve"}\\n'
`,
  );
  await chmod(program, 0o755);
  await writeFile(
    join(dir, 'extension.yaml'),
    `extension: ${name}
title: ${name}
description: A stand-in that looks at a card and approves it.
agent:
  program: ${program}
  args:
    - ["turn"]
  input: \${ turn.prompt }
  output:
    - when: \${ event.text != null }
      reply: \${ event.text }
`,
  );
  return dir;
}

const looker = await stand('stand-looker');
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off'], {
  cwd: repo,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config') };
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let page = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('package', 'add', looker);
  // A fleet that reviews what is in review, with nobody to: a card there waits for a person.
  const stages = [{ title: 'review', column: 'review', does: 'review', role: 'reviewer', pass: 'done', fail: 'ready' }];
  await cli('project', 'create', '--bare', 'Depot');
  await cli('apply', 'std/board', '--project', 'depot');
  await cli('apply', 'std/fleet', '--project', 'depot', '--param', 'project=depot', '--param', 'agents=[]', '--param', `stages=${JSON.stringify(stages)}`);
  await cli('agent', 'add', 'depot-looker', '--adapter', 'stand-looker', '--project', 'depot', '--template', 'helper', '--yes');
  await cli('board', 'add', 'depot', 'Weigh the parcels');
  await cli('board', 'move', 'depot-1', 'review');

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  page = await context.newPage();
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });
  await page.evaluate(() => (location.hash = '#/board/depot'));
  await page.locator('.board .card', { hasText: 'Weigh the parcels' }).click();
  const drawer = drawerAtRest(page);
  const tabs = drawer.locator('.card-tabs [role="tablist"]').first();
  const tabOf = (name) => tabs.getByRole('tab', { name, exact: true });
  const crowded = async (what) => {
    const wrong = await pageCrowded(page, '.drawer');
    expect(`nothing of the drawer over anything else ${what}, got ${wrong.join('; ')}`, wrong.length === 0);
  };

  // ── Members in its Details, under its fields and headed as they are: nobody on it yet ──
  await tabOf('Comments').waitFor();
  const order = (await tabs.getByRole('tab').allInnerTexts()).map((one) => one.trim());
  expect(`no Members tab, got ${JSON.stringify(order)}`, !order.some((one) => one.startsWith('Members')));
  expect('the card opened on its Details', (await tabOf('Details').getAttribute('aria-selected')) === 'true');
  const section = drawer.locator('form.card-form section.card-members-field');
  const members = section.locator('.card-members');
  await members.locator('p', { hasText: 'Nobody is on this card yet.' }).waitFor();
  const headed = await section.evaluate((section) => {
    const form = section.closest('form');
    const named = (name) => [...form.querySelectorAll('label')].find((one) => one.firstChild?.textContent?.trim() === name);
    const [title, field] = [named('Title'), named('Assigned to')];
    const head = section.querySelector('.card-members-head');
    const look = (one) => {
      const style = getComputedStyle(one);
      return { size: style.fontSize, colour: style.color, weight: style.fontWeight, spacing: style.letterSpacing, transform: style.textTransform };
    };
    // Each name by its letters, as a label's name is no box of its own.
    const letters = (text) => {
      const range = document.createRange();
      range.selectNodeContents(text);
      return range;
    };
    const [words, said] = [letters(title.firstChild), letters(head.firstChild)];
    // How far a field's box is under its name.
    const under = (name, box) => box.getBoundingClientRect().top - name.getBoundingClientRect().bottom;
    return {
      title: look(title),
      head: look(head),
      left: [words.getBoundingClientRect().left, said.getBoundingClientRect().left],
      gaps: [under(words, title.querySelector('input')), under(said, section.querySelector('.card-members'))],
      below: section.getBoundingClientRect().top - field.getBoundingClientRect().bottom,
      width: [section.getBoundingClientRect().width, title.getBoundingClientRect().width],
    };
  });
  expect(`the Members headed as the card's fields are, got ${JSON.stringify(headed)}`, JSON.stringify(headed.head) === JSON.stringify(headed.title));
  expect(`the Members' head as far in as Title, got ${JSON.stringify(headed.left)}`, Math.abs(headed.left[0] - headed.left[1]) <= 0.5);
  expect(`the Members as far under their head as a field's box under its name, got ${JSON.stringify(headed.gaps)}`, Math.abs(headed.gaps[0] - headed.gaps[1]) <= 1);
  expect(`the Members under the card's fields, as wide as they are, got ${JSON.stringify(headed)}`, headed.below > 0 && Math.abs(headed.width[0] - headed.width[1]) <= 0.5);
  await drawer.screenshot({ path: `${out}/cardmembers-0-details.png` });

  // ── Add member: the agent, by part of its name, and Enter, which never saves the card's form ──
  await members.getByRole('button', { name: '+ Add member' }).click();
  await page.keyboard.type('look');
  const offer = members.locator('.card-members-offer', { hasText: 'depot-looker' });
  await offer.waitFor();
  await page.keyboard.press('Enter');
  const line = members.locator('.card-member[data-actor="agent:depot-looker"]');
  await line.locator('.card-member-kind', { hasText: 'agent · Added' }).waitFor();
  expect('the card still open, its form not saved and put away by Enter', (await drawer.locator('.drawer-head h2', { hasText: /^depot-1$/ }).count()) === 1);

  // ── How many are on it, said in its head; each tab says how many it holds, beside its name and within its box ──
  const counted = async (name) => (await tabOf(name).locator('.tab-count').count()) > 0 ? (await tabOf(name).locator('.tab-count').innerText()).trim() : '';
  await section.locator('.card-members-head .tab-count', { hasText: '(1)' }).waitFor();
  expect(`no count on Comments, nothing being said on it, got "${await counted('Comments')}"`, (await counted('Comments')) === '');
  const history = await counted('History');
  expect(`History counted, got "${history}"`, /^\(\d+\)$/.test(history));
  for (const name of ['History']) {
    const [tabBox, countBox] = [await tabOf(name).boundingBox(), await tabOf(name).locator('.tab-count').boundingBox()];
    expect(`${name}'s count inside its tab, got ${JSON.stringify({ tabBox, countBox })}`, countBox.x >= tabBox.x - 0.5 && countBox.x + countBox.width <= tabBox.x + tabBox.width + 0.5 && countBox.y >= tabBox.y - 0.5 && countBox.y + countBox.height <= tabBox.y + tabBox.height + 0.5);
  }
  // Said on the card, Comments counts it, live.
  await cli('record', 'comment', 'depot-1', 'Weighed twice.');
  await tabOf('Comments').locator('.tab-count', { hasText: '(1)' }).waitFor();

  // ── The row of tabs: each name whole, in sight or reached by scrolling the row, the one showing whole in sight ──
  /** What each tab of the row is, by its box: its name whole, in sight, or past the row's edge where the row scrolls. */
  const row = async (what, list = tabs) => {
    const laid = await list.evaluate((list) => {
      const frame = list.getBoundingClientRect();
      const scrolls = list.scrollWidth > list.clientWidth + 1 && getComputedStyle(list).overflowX !== 'hidden';
      return [...list.querySelectorAll('[role="tab"]')].map((tab) => {
        const at = tab.getBoundingClientRect();
        return {
          name: tab.dataset.name,
          chosen: tab.getAttribute('aria-selected') === 'true',
          whole: tab.scrollWidth <= tab.clientWidth + 1,
          inSight: at.left >= frame.left - 0.5 && at.right <= frame.right + 0.5,
          reached: scrolls && at.right - frame.left + list.scrollLeft <= list.scrollWidth + 0.5,
          row: { width: Math.round(frame.width), scrolls: list.scrollWidth, shows: list.clientWidth, right: Math.round(at.right - frame.left) },
        };
      });
    });
    for (const one of laid) {
      expect(`${one.name}'s name whole ${what}, got ${JSON.stringify(laid)}`, one.whole);
      expect(`${one.name} in sight or reached by scrolling the row ${what}, got ${JSON.stringify(laid)}`, one.inSight || one.reached);
    }
    const chosen = laid.find((one) => one.chosen);
    expect(`the tab showing whole in sight ${what}, got ${JSON.stringify(laid)}`, chosen && chosen.inSight);
    return laid;
  };
  await row("at the drawer's usual width");
  // On a phone, signed in there as well.
  const small = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2, colorScheme: process.env.SCHEME ?? 'dark' });
  const phone = await small.newPage();
  phone.on('pageerror', (err) => problems.push(err.message));
  await phone.goto(url);
  await phone.getByLabel('Email').fill('ada@example.com');
  await phone.getByLabel('Password').fill('correct horse');
  await phone.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await phone.locator('.rail, .phone-bar').first().waitFor({ state: 'attached' });
  await phone.evaluate(() => (location.hash = '#/board/depot'));
  await phone.locator('.board .card', { hasText: 'Weigh the parcels' }).click();
  const onPhone = drawerAtRest(phone).locator('.card-tabs [role="tablist"]').first();
  await onPhone.getByRole('tab', { name: 'Details', exact: true }).waitFor();
  await row("at a phone's width", onPhone);
  // Its Members in its Details there too, no wider than the drawer, and nothing of them over anything else.
  const phoned = drawerAtRest(phone).locator('section.card-members-field');
  await phoned.locator('.card-member[data-actor="agent:depot-looker"]').scrollIntoViewIfNeeded();
  const [sectionBox, bodyBox] = [await phoned.boundingBox(), await drawerAtRest(phone).locator('.drawer-body').boundingBox()];
  expect(`the Members within the drawer on a phone, got ${JSON.stringify({ sectionBox, bodyBox })}`, sectionBox.x >= bodyBox.x - 0.5 && sectionBox.x + sectionBox.width <= bodyBox.x + bodyBox.width + 0.5);
  const phoneWrong = await pageCrowded(phone, '.drawer');
  expect(`nothing of the drawer over anything else on a phone, got ${phoneWrong.join('; ')}`, phoneWrong.length === 0);
  await phone.screenshot({ path: `${out}/cardmembers-0-phone-members.png` });
  await onPhone.getByRole('tab', { name: /^Attachments/ }).click();
  const last = await row("at a phone's width, the last tab chosen", onPhone);
  expect(`the last tab whole in sight once chosen, got ${JSON.stringify(last.at(-1))}`, last.at(-1).inSight);
  await phone.screenshot({ path: `${out}/cardmembers-0-phone-tabs.png` });
  await onPhone.getByRole('tab', { name: 'Comments', exact: true }).click();
  await row("at a phone's width, Comments chosen", onPhone);
  await small.close();

  // ── A reviewer here, answering only when named: seated at once ───────────
  await line.getByRole('button', { name: 'Settings of depot-looker on this card' }).click();
  const settings = line.locator('.card-member-settings');
  await settings.locator('[data-setting="role"] select').selectOption('reviewer');
  await line.locator('.card-member-role', { hasText: 'Reviewer' }).waitFor();
  await settings.locator('[data-setting="follows"] select').selectOption('off');
  await line.locator('.card-member-kind', { hasText: 'In its review' }).waitFor();
  const kind = await line.locator('.card-member-kind').innerText();
  expect(`it said to have the card, in its review, a reviewer here, got "${kind}"`, ['Has it now', 'In its review', 'Reviewer', 'Added'].every((mark) => kind.includes(mark)));
  expect('following off chosen', (await settings.locator('[data-setting="follows"] select').inputValue()) === 'off');
  await crowded('with its settings open');
  const shot = `${out}/cardmembers-0-seated.png`;
  await drawer.screenshot({ path: shot });
  if (process.env.SHOTS_TO) await copyFile(shot, join(process.env.SHOTS_TO, 'cardmembers-seated.png'));

  // ── Its name opens it, and the line goes back to the card's Details, the Members in sight ──
  const back = drawer.locator('button.tools-back');
  /** Whether the agent's line is wholly in sight in the drawer's body, which scrolls. */
  const inSight = () => {
    const drawer = document.querySelector('.drawer[data-rest]');
    const body = drawer?.querySelector('.drawer-body')?.getBoundingClientRect();
    const one = drawer?.querySelector('.card-member[data-actor="agent:depot-looker"] .card-member-head')?.getBoundingClientRect();
    return Boolean(body && one && one.top >= body.top - 0.5 && one.bottom <= body.bottom + 0.5);
  };
  await line.locator('.card-member-name').scrollIntoViewIfNeeded();
  const before = await drawer.locator('.drawer-body').evaluate((body) => body.scrollTop);
  expect(`the Members below where the drawer opens, so that going back has somewhere to put them back to, got ${before}`, before > 0);
  await line.locator('.card-member-name').click();
  await drawer.locator('.drawer-head h2', { hasText: /^depot-looker$/ }).waitFor();
  await back.waitFor();
  const says = await back.getAttribute('aria-label');
  expect(`the line back to the card's Details, got "${says}"`, says === 'Back to depot-1, Details');
  await page.screenshot({ path: `${out}/cardmembers-1-opened.png` });
  await back.click();
  await drawer.locator('.drawer-head h2', { hasText: /^depot-1$/ }).waitFor();
  expect('the card back on its Details', (await tabOf('Details').getAttribute('aria-selected')) === 'true');
  // Put back where it was scrolled as the Members are read again: the agent's line in sight, by its box.
  await page.waitForFunction(inSight);
  await page.screenshot({ path: `${out}/cardmembers-1-back.png` });

  // ── It approves, and the card is done; its History says who did what ────
  await writeFile(gate, '');
  const done = page.locator('.board .column', { has: page.locator('.column-name > span', { hasText: /^done$/ }) });
  await done.locator('.card', { hasText: 'Weigh the parcels' }).waitFor({ timeout: 60_000 });
  await tabOf('History').click();
  await drawer.locator('.journey-said', { hasText: 'Ada brought depot-looker onto it' }).waitFor();
  await drawer.locator('.journey-said', { hasText: 'Ada made depot-looker a reviewer here' }).waitFor();
  await drawer.locator('.journey-said', { hasText: 'Ada set depot-looker to answer here only when named' }).waitFor();
  await page.screenshot({ path: `${out}/cardmembers-2-history.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await page?.screenshot({ path: `${out}/cardmembers-failed.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`cardmembers: ${out}`);
