// A card left blocked, as its line's page in the inbox says it: read as
// well as a channel's message.
//
//   DAEMON=../target/debug/factory node scripts/toldreport.mjs [out-dir]
//
// Ada applied the shop's fleet; its card shop-1 is given to the fleet's
// worker, and is left for a person as one whose agent could not do what it
// needed (`card.left` with `as: blocked`), with a report in the Markdown
// agents write: the card and its word again, a bold heading, a list, a
// heading of `#`, inline code, a block of code, and a bold heading over a
// numbered list of what it needs. The fleet tells her (`std/told`).
//
// In the box the line says the words short, with none of their marks. Its
// page is headed by the card, its id and title once, with its state as a
// badge (Blocked); its tab is called by the title and state; nothing on
// the page says the card and its state twice. Who told it is the factory's
// bot, telling what the card's agent said, as the line keeps it: still that
// agent once the card is given to another. The report is drawn: its
// headings, bold, list items, inline code and block of code as elements,
// none of their marks left; what it needs is a box of its own, heading
// kept, with a way to the answer. Beside it what can be done to the card:
// moved to another of its board's columns, given to nobody and back,
// answered on (which lands as a comment in its history and in its drawer),
// and opened. The words are as wide as a document is read, and wider where
// whoever reads chose Wide; nothing over anything else at three widths and
// a phone's. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { drawerAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'toldreport-data');
const home = join(out, 'toldreport-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

const TITLE = 'Make the check run offline';
// What the agent said, as an agent writes it.
const REPORT = [
  'shop-1: blocked.',
  '',
  '**Why it came back**',
  '- The check needs the network, which the wall keeps from me.',
  '- `cargo xtask check` stops at the `offline` gate.',
  '',
  '## What I tried',
  'I ran it twice:',
  '```',
  'cargo xtask check --fast',
  '```',
  '',
  '**What I need**',
  '1. Let the check reach the network once, or',
  '2. run `cargo xtask check` yourself and say what it printed.',
  '',
  'Nothing was changed in the cart.',
].join('\n');
/** Leaves a card for a person as one whose agent (`agent`) could not do what it needed, as what works it says. */
const blocks = (agent) =>
  blueprint({ name: 'blocks-shop-1', steps: [{ key: 'left', do: 'emit', with: { topic: 'card.left', card: 'shop-1', project: 'shop', why: REPORT, as: 'blocked', agent } }] });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('fleet', 'init', 'shop');
  await cli('apply', 'fleet', '--project', 'shop');
  await cli('board', 'add', 'shop', TITLE);
  const names = JSON.parse((await cli('agent', 'list', '--json')).stdout).agents.map((one) => one.name);
  const worker = names.find((name) => name.startsWith('shop-worker'));
  const architect = names.find((name) => name.startsWith('shop-architect'));
  await cli('board', 'give', 'shop-1', worker);
  await loaded(cli, home, blocks(worker));

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const scheme = process.env.SCHEME ?? 'dark';
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  const signedIn = async (how = { viewport: { width: 1280, height: 860 } }) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    // A phone's rail is put away with its panel, which is shown by its button.
    await (how.isMobile ? page.getByRole('button', { name: 'Expand the side panel', exact: true }) : page.locator('.rail')).waitFor();
    return page;
  };
  // The boxes of what `selector` picks inside `within`: none lies over another, each is inside it, nothing scrolls sideways.
  const apart = async (within, selector, what) => {
    const found = await within.evaluate((frame, picked) => {
      const edge = frame.getBoundingClientRect();
      const boxes = [...frame.querySelectorAll(picked)].map((one) => ({ said: one.textContent.trim().slice(0, 30) || one.className, box: one.getBoundingClientRect() })).filter((one) => one.box.width > 0);
      const wrong = [];
      for (const [index, one] of boxes.entries()) {
        if (one.box.left < edge.left - 0.5 || one.box.right > edge.right + 0.5) wrong.push(`${one.said} leaves it`);
        for (const two of boxes.slice(index + 1)) {
          if (one.box.left <= two.box.left && one.box.right >= two.box.right && one.box.top <= two.box.top && one.box.bottom >= two.box.bottom) continue;
          if (two.box.left <= one.box.left && two.box.right >= one.box.right && two.box.top <= one.box.top && two.box.bottom >= one.box.bottom) continue;
          const over = Math.min(one.box.right, two.box.right) - Math.max(one.box.left, two.box.left) > 0.5 && Math.min(one.box.bottom, two.box.bottom) - Math.max(one.box.top, two.box.top) > 0.5;
          if (over) wrong.push(`${one.said} lies over ${two.said}`);
        }
      }
      return { count: boxes.length, wrong, sideways: document.documentElement.scrollWidth - window.innerWidth, within: frame.scrollWidth - frame.clientWidth };
    }, selector);
    expect(`${what}: something to be there`, found.count > 1);
    expect(`${what}: nothing over anything else or outside its place, got ${found.wrong.join('; ')}`, found.wrong.length === 0);
    expect(`${what}: nothing to scroll sideways, got ${found.sideways}px of the page and ${found.within}px of itself`, found.sideways <= 0 && found.within <= 0);
  };
  const PAGE = '.inbox-page-title, .inbox-state, .appearance-button, .inbox-page-said, .inbox-page-when, .inbox-page-words .prose-heading, .inbox-page-words .prose-item, .inbox-page-words .code-box, .inbox-asks, .inbox-asks-answer, .inbox-card-open, .inbox-card-field, .inbox-card-say textarea, .inbox-card-say button, .inbox-page-acts button';

  const page = await signedIn();
  // ── Told: one line in the box, its words short and without their marks ──
  await cli('apply', 'blocks-shop-1', '--project', 'shop');
  await page.getByRole('button', { name: 'Inbox, 1 unread', exact: true }).first().click();
  const box = page.getByRole('navigation', { name: 'Inbox' });
  const line = box.locator('.inbox-line[data-kind="told"]');
  await line.waitFor();
  const short = await line.locator('.inbox-words').innerText();
  expect(`the box to say the words without their marks, got "${short}"`, short.startsWith('shop-1: its agent could not do what it needed') && short.includes('Why it came back The check needs the network') && !/\*\*|`|^- |\n/.test(short));
  expect('the box to keep the words to two lines', await line.locator('.inbox-words').evaluate((words) => getComputedStyle(words).webkitLineClamp === '2' && words.scrollHeight > words.clientHeight));
  await page.screenshot({ path: `${out}/toldreport-1-box.png` });

  // ── Its page: headed by the card and its state, once ──
  await line.locator('.inbox-press').click({ position: { x: 24, y: 10 } });
  const shown = page.locator('.inbox-page');
  const head = shown.locator('.view-head');
  await head.locator('.inbox-card-title', { hasText: TITLE }).waitFor();
  expect(`the card's id at the head, got "${await head.locator('.inbox-card-id').innerText()}"`, (await head.locator('.inbox-card-id').innerText()) === 'shop-1');
  const state = head.locator('.inbox-state');
  expect(`its state a badge, got "${await state.innerText()}"`, (await state.innerText()) === 'Blocked' && (await state.getAttribute('data-state')) === 'blocked' && (await state.evaluate((one) => one.classList.contains('badge'))));
  const headed = await head.innerText();
  expect(`the head to say the card once and the state once, got "${headed}"`, headed.split('shop-1').length === 2 && headed.split(TITLE).length === 2 && headed.toLowerCase().split('blocked').length === 2);
  await page.locator('.tab[aria-selected="true"]', { hasText: `${TITLE} · Blocked` }).waitFor();
  expect(`the bot to be who told it, telling what the agent said, got "${await shown.locator('.inbox-page-said').innerText()}"`, (await shown.locator('.inbox-page-from').innerText()) === "conductor · the factory's bot" && (await shown.locator('.inbox-page-said').innerText()) === `conductor · the factory's bot, telling what ${worker} said`);

  // ── Its words drawn as a message's, none of their marks left, and the card and its state not said again ──
  const words = shown.locator('.inbox-page-words');
  const said = await words.innerText();
  expect(`the words to begin with what the fleet said, got "${said.slice(0, 80)}"`, said.startsWith('Its agent could not do what it needed, and it is left for a person:'));
  expect(`none of the marks shown as written, got "${said}"`, !said.includes('**') && !said.includes('`') && !said.includes('## ') && !/^- /m.test(said) && !said.includes('```'));
  expect(`the card and its word not said again in the words, got "${said}"`, !said.includes('shop-1') && !/\bblocked\b/i.test(said));
  expect('bold drawn as bold', (await words.locator('strong', { hasText: 'Why it came back' }).count()) === 1);
  expect('a heading drawn as a heading', (await words.locator('.prose-heading[role="heading"]', { hasText: 'What I tried' }).count()) === 1);
  expect(`the list drawn as items, got ${await words.locator('.prose-list[role="list"] > .prose-item').count()}`, (await words.locator('.prose-list[role="list"] > .prose-item').count()) === 4);
  expect('inline code drawn as code', (await words.locator('code', { hasText: 'cargo xtask check' }).count()) >= 2 && (await words.locator('code', { hasText: 'offline' }).count()) === 1);
  expect('the block of code drawn as one, with its Copy', (await words.locator('.code-block .code-block-text', { hasText: 'cargo xtask check --fast' }).count()) === 1 && (await words.getByRole('button', { name: 'Copy code' }).count()) === 1);
  // ── What it needs, apart, its heading kept ──
  const asks = words.locator('.inbox-asks');
  expect('one box of what it needs', (await asks.count()) === 1);
  expect('the box to keep its heading', (await asks.locator('strong', { hasText: 'What I need' }).count()) === 1);
  expect(`the box to hold the two things it needs, got ${await asks.locator('.prose-item').count()}`, (await asks.locator('.prose-item').count()) === 2 && (await asks.locator('.prose-mark').first().innerText()) === '1.');
  expect('what comes after the box out of it', (await asks.innerText()).includes('Nothing was changed') === false && said.includes('Nothing was changed in the cart.'));

  // ── As wide as a document is read ──
  const column = () =>
    shown.evaluate((tab) => {
      const words = tab.querySelector('.inbox-page-words').getBoundingClientRect().width;
      const ruler = document.createElement('div');
      ruler.style.width = 'var(--column)';
      tab.querySelector('.inbox-page-message').append(ruler);
      const wide = ruler.getBoundingClientRect().width;
      ruler.remove();
      return { words, wide, tab: tab.clientWidth };
    });
  const standard = await column();
  expect(`the words a document's reading width, got ${JSON.stringify(standard)}`, Math.abs(standard.words - standard.wide) <= 1 && standard.wide === 720);
  for (const width of [1280, 1000, 820]) {
    await page.setViewportSize({ width, height: 860 });
    await apart(shown, PAGE, `the page at ${width} wide`);
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.screenshot({ path: `${out}/toldreport-2-page.png` });
  await page.screenshot({ path: `${out}/toldreport-2-page-whole.png`, fullPage: true });
  await asks.screenshot({ path: `${out}/toldreport-3-asks.png` });
  // Wide, as a document is read wide: wider than half the window, and standard again after.
  await page.setViewportSize({ width: 1820, height: 900 });
  await head.getByRole('button', { name: 'Appearance', exact: true }).click();
  await page.getByRole('menuitemradio', { name: 'Wide', exact: true }).click();
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => document.querySelector('.inbox-page-words').getBoundingClientRect().width > 800);
  const wide = await column();
  expect(`the words as wide as Wide reads, got ${JSON.stringify(wide)}`, wide.words > standard.words && Math.abs(wide.words - Math.min(wide.wide, wide.tab - 78)) <= 2);
  await apart(shown, PAGE, 'the page read wide');
  await page.screenshot({ path: `${out}/toldreport-4-wide.png` });
  await head.getByRole('button', { name: 'Appearance', exact: true }).click();
  await page.getByRole('menuitemradio', { name: 'Standard', exact: true }).click();
  await page.keyboard.press('Escape');
  await page.setViewportSize({ width: 1280, height: 860 });

  // ── The card's acts: moved, given, answered on, opened ──
  const acts = shown.locator('.inbox-card-acts');
  const card = async () => JSON.parse((await cli('record', 'show', 'shop-1', '--json')).stdout);
  const columns = JSON.parse((await cli('board', 'shop', '--json')).stdout).columns;
  const moving = acts.getByLabel('Column');
  const offered = await moving.locator('option').allInnerTexts();
  expect(`the columns its board has offered, got ${offered.join(', ')}`, offered.join(',') === columns.join(','));
  const to = columns.at(-2);
  // Each is made as it is chosen: what the card holds once the daemon has answered it.
  const changed = async (choose) => {
    const answered = page.waitForResponse((response) => response.request().method() === 'PATCH' && response.url().endsWith('/api/board/items/shop-1'));
    await choose();
    expect('the change to be answered well', (await answered).ok());
    const now = await card();
    return now.data ?? now;
  };
  expect(`the card moved to ${to}`, (await changed(() => moving.selectOption(to))).status === to);
  const giving = acts.getByLabel('Assigned to');
  expect('the card given to nobody', !(await changed(() => giving.selectOption(''))).assignee);
  // Given to another agent, the line still says whose words it hands on: the agent's that said them.
  expect(`the card given to ${architect}`, (await changed(() => giving.selectOption(`agent:${architect}`))).assignee === `agent:${architect}`);
  // Read again from nothing, as a page opened later reads it.
  await page.reload();
  await shown.locator('.inbox-card-acts').getByLabel('Assigned to').and(page.locator(`select:has(option[value="agent:${architect}"]:checked)`)).waitFor();
  const saidBy = await shown.locator('.inbox-page-said').innerText();
  expect(`the line to say ${worker}'s words once the card is ${architect}'s, got "${saidBy}"`, saidBy === `conductor · the factory's bot, telling what ${worker} said`);
  expect(`the card given back to ${worker}`, (await changed(() => giving.selectOption(`agent:${worker}`))).assignee === `agent:${worker}`);
  // From what it needs, the box that answers on the card has the keyboard.
  await asks.getByRole('button', { name: 'Answer on the card', exact: true }).click();
  expect('the answer box to have the keyboard', await page.evaluate(() => document.activeElement?.matches('.inbox-answer textarea') === true));
  const ANSWER = 'Run it once with the network; I let it through.';
  await page.keyboard.type(ANSWER);
  await acts.getByRole('button', { name: 'Answer', exact: true }).click();
  await acts.locator('.inbox-card-said', { hasText: 'Said on the card.' }).waitFor();
  const history = JSON.parse((await cli('board', 'history', 'shop-1', '--json')).stdout);
  const lines = history.history ?? history.lines ?? history;
  expect(`the answer a comment on the card, got ${JSON.stringify(lines).slice(0, 400)}`, JSON.stringify(lines).includes(ANSWER) && JSON.stringify(lines).includes('record.commented'));
  await page.screenshot({ path: `${out}/toldreport-5-acts.png` });
  await acts.getByRole('button', { name: 'Open the card', exact: true }).click();
  const drawer = drawerAtRest(page);
  await drawer.getByLabel('Title').waitFor();
  expect('the card opened in its drawer', (await drawer.getByLabel('Title').inputValue()) === TITLE);
  await drawer.getByRole('tab', { name: 'Comments', exact: true }).click();
  await drawer.locator('.journey-words', { hasText: ANSWER }).waitFor();
  await page.screenshot({ path: `${out}/toldreport-6-card.png` });
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });

  // ── A phone's width: the same, over nothing, what is pressed a finger's size ──
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  // Moved to review, the card was told again as waiting for one: the line of it left blocked is the one opened.
  const lineId = JSON.parse((await cli('inbox', '--json')).stdout).lines.find((one) => one.why === 'blocked').id;
  await phone.evaluate((to) => (location.hash = to), `/inbox/${lineId}`);
  const small = phone.locator('.inbox-page');
  await small.locator('.inbox-asks').waitFor();
  await small.locator('.inbox-card-say textarea').waitFor();
  await apart(small, PAGE, 'the page on a phone');
  const touched = await small.locator('.inbox-card-acts button, .inbox-card-acts select, .inbox-asks-answer').evaluateAll((all) => all.map((one) => one.getBoundingClientRect().height));
  expect(`what is pressed a finger's size on a phone, got ${touched}`, touched.length >= 4 && touched.every((tall) => tall >= 40));
  await phone.screenshot({ path: `${out}/toldreport-7-phone.png`, fullPage: true });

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
