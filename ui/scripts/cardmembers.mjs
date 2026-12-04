// A card's Members tab (`views/cardmembers.tsx`, `GET`/`POST
// /api/board/items/{id}/members`).
//
//   DAEMON=../target/debug/factory node scripts/cardmembers.mjs [out-dir]
//
// A project whose fleet reviews cards in review and has nobody to review
// them, so a card moved there waits for a person; and an agent of the
// project on a stand-in package, a few lines of shell that wait at a gate
// the check opens and then approve, so that while it looks it is seen to
// have the card; no agent's real program is started. Ada opens the card,
// then its Members, after Comments: nobody is on it yet. Add member offers
// the agent by part of its name, and it is brought on, said to be added.
// The tabs say how many each holds, Members (1), History, and Comments
// once something is said, each count within its tab's box; at the
// drawer's usual width and at a phone's, every tab's name is whole, in
// sight or reached by scrolling the row, and the one showing whole in
// sight, the last too once chosen. In its
// settings she makes it a reviewer here and has it answer only when
// named: the card's review begins at once with the agent seated, and its
// line says it is in its review and has the card now. Its name pressed
// opens the agent in the drawer, with the line back to the card's Members,
// which goes back there. The gate opened, the agent approves and the card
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

  // ── Members, right after Comments: nobody on it yet ──────────────────────
  await tabOf('Comments').waitFor();
  const order = (await tabs.getByRole('tab').allInnerTexts()).map((one) => one.trim());
  expect(`Members right after Comments, got ${JSON.stringify(order)}`, order.indexOf('Members') === order.indexOf('Comments') + 1);
  await tabOf('Members').click();
  const members = drawer.locator('.card-members');
  await members.locator('p', { hasText: 'Nobody is on this card yet.' }).waitFor();

  // ── Add member: the agent, by part of its name ───────────────────────────
  await members.getByRole('button', { name: '+ Add member' }).click();
  await page.keyboard.type('look');
  const offer = members.locator('.card-members-offer', { hasText: 'depot-looker' });
  await offer.waitFor();
  await offer.click();
  const line = members.locator('.card-member[data-actor="agent:depot-looker"]');
  await line.locator('.card-member-kind', { hasText: 'agent · Added' }).waitFor();

  // ── Each tab says how many it holds, beside its name and within its box ──
  const counted = async (name) => (await tabOf(name).locator('.tab-count').count()) > 0 ? (await tabOf(name).locator('.tab-count').innerText()).trim() : '';
  await tabOf('Members').locator('.tab-count', { hasText: '(1)' }).waitFor();
  expect(`no count on Comments, nothing being said on it, got "${await counted('Comments')}"`, (await counted('Comments')) === '');
  const history = await counted('History');
  expect(`History counted, got "${history}"`, /^\(\d+\)$/.test(history));
  for (const name of ['Members', 'History']) {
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
  await onPhone.getByRole('tab', { name: 'Members', exact: true }).waitFor();
  await row("at a phone's width", onPhone);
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

  // ── Its name opens it, and the line goes back to the card's Members ──────
  const back = drawer.locator('button.tools-back');
  await line.locator('.card-member-name').click();
  await drawer.locator('.drawer-head h2', { hasText: /^depot-looker$/ }).waitFor();
  await back.waitFor();
  const says = await back.getAttribute('aria-label');
  expect(`the line back to the card's Members, got "${says}"`, says === 'Back to depot-1, Members');
  await page.screenshot({ path: `${out}/cardmembers-1-opened.png` });
  await back.click();
  await drawer.locator('.drawer-head h2', { hasText: /^depot-1$/ }).waitFor();
  expect('the card back on its Members', (await tabOf('Members').getAttribute('aria-selected')) === 'true');
  await members.locator('.card-member[data-actor="agent:depot-looker"]').waitFor();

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
