// A council added to a channel and asked there: the fourth kind of member.
//
//   DAEMON=../target/debug/factory node scripts/council.mjs [out-dir]
//
// Ada owns the factory. Shop has a channel, #shop, with two of its agents
// in it, ann and bo, on the built-in assistant. From who is in #shop, Add
// … opens Add or invite channel member, which offers A council beside an
// agent, a person and a bot; chosen, it asks a name (review), who sits on
// it (the channel's agents, ann and bo, checked) and how they answer and
// what it comes to, Add council staying unpressable until somebody is
// seated, and New agent from a template… offered, which shows the form of a
// new agent in its place and comes back to the council's as it was (card
// 1076). How many must approve and how long each has to answer are asked in
// words, more than half and as long as it takes said as usual; a number past
// the seats is said in the foot, and she chooses All of them and 30 minutes
// (card 1566), which its settings say in words once it is added. Added, review is among who is in the channel as a council, and
// under #shop in the side panel, in a group of its own, Councils. She writes "@review look
// at the branch shop-12": the council says in the thread under it who it
// asks, marked council, and where they answer (#shop-review-room), and in
// time what they came to, each seat's answer folded under it until asked
// for; nothing else is said in that thread. In #shop-review-room each seat
// has a ballot the bot handed it. Its face pressed
// reads about it in the Tools panel: a council, how it is asked, and its
// settings in plain words, where its seats answer, and ann and bo, in #shop
// from before, each with Remove, which takes ann out; and its Sessions open the project's table of every
// council's sessions, Council sessions, at its view, a row each time it was asked
// (what, about the branch, its first round, what it came to), with no new row
// offered; its seats' ballots are a table too, Ballots, a row each, naming the session (both kept
// to whoever holds private:councils, card 1076, P2);
// both are among the project's tables in the side panel (card 962). Nothing of the dialog or the panel lies over
// anything else at the desk's width or a phone's. The environment
// variables are those of walkthrough.mjs.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// a council added to a channel from Add or invite channel member (A council beside an agent, a person and a bot;
// a name, the project's agents as seats, how they answer and what it comes to; Add council unpressable with
// nobody seated; New agent from a template… shows a new agent's form in its place and comes back to the
// council's as it was, card 1076), then a member of its own kind, under the channel in a Councils group; asked
// there, its opening line in the thread marked council and saying its room, then what they came to with each
// seat's answer folded until asked for, and nobody else saying anything in that thread; its face pressed reads
// about it in the Tools panel with its settings in plain words, where its seats answer (`#shop-review-room`),
// and ann and bo, in `#shop` from before, each with Remove, which takes ann out; its room from the side panel
// holds a ballot for ann and one for bo; its Sessions there open the table of its sessions (card 780), the one
// asked a row about the branch, round 1, with what it came to and no new row offered, and its Ballots
// (`council-ballots`, kept to whoever holds `private:councils`, which the owner does; card 1076, P2) have ann
// and bo each naming that session; Council sessions among the project's tables in the side panel; at a desk and
// a phone.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { openAdding, pickLine } from './adding.mjs';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, sideSettled, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { resourcesOf, unfoldAll, unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'council-data');
const home = join(out, 'council-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('channel', 'create', 'shop', '--project', 'shop');
  for (const agent of ['ann', 'bo']) await cli('agent', 'add', agent, '--project', 'shop', '--channel', 'shop', '--template', 'helper', '--yes');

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
  const signedIn = async (how) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  // #shop, from the Channels panel by the rail, with what is under each branch unfolded, as a person finds it.
  const shop = async (page, tap = false) => {
    const press = (locator) => (tap ? locator.tap() : locator.click());
    if (!(await page.locator('.rail').isVisible())) await press(page.getByRole('button', { name: 'Expand the side panel', exact: true }));
    await sideSettled(page);
    const rail = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
    if ((await rail.getAttribute('aria-pressed')) !== 'true') await press(rail);
    await unfoldChannels(page);
    await press(page.locator('.nav').getByText('shop', { exact: true }).first());
    await page.locator('.channel .view-head h1', { hasText: 'shop' }).waitFor();
  };
  // Whatever of `within` is drawn, none over another and none outside it, and nothing to scroll sideways.
  const apart = async (page, within, what) => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing over anything else ${what}, got ${wrong.join('; ')}`, wrong.length === 0);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`nothing to scroll sideways ${what}, got ${sideways}px`, sideways <= 0);
  };

  // ── Added from who is in the channel ────────────────────────────────────────
  const page = await signedIn({ viewport: { width: 1280, height: 860 } });
  await shop(page);
  const dialog = await openAdding(page);
  const kinds = await dialog.locator('.pick-lines .pick-line').evaluateAll((all) => all.map((one) => one.dataset.line).join());
  expect(`an agent run here or from outside, a person, a bot and a council offered, got ${kinds}`, kinds === 'runs,outside,person,bot,council');
  await pickLine(dialog, 'A council');
  const form = dialog.locator('.add-council');
  await form.waitFor();
  const add = form.getByRole('button', { name: 'Add council', exact: true });
  expect('Add council not to be pressed with nobody seated', await add.isDisabled());
  expect(`its foot to say why, got "${await form.locator('.modal-foot .faint').innerText()}"`, (await form.locator('.modal-foot .faint').innerText()) === 'Choose who sits on it.');
  const offered = await form.locator('.council-seats label span:not(.faint)').allInnerTexts();
  expect(`the project's two agents offered as seats, got ${offered}`, offered.join() === 'ann,bo');
  // A new agent from a template is offered, never needed: its form in the council's place, and back as it was.
  await form.locator('.council-seats label', { hasText: 'ann' }).getByRole('checkbox').check();
  await form.getByRole('button', { name: 'New agent from a template…', exact: true }).click();
  const making = dialog.locator('.add-council-agent');
  await making.locator('.add-agent').waitFor();
  await making.getByRole('button', { name: 'Cancel', exact: true }).click();
  await form.waitFor();
  expect('ann still seated after the way back', await form.locator('.council-seats label', { hasText: 'ann' }).getByRole('checkbox').isChecked());
  await form.locator('.council-seats label', { hasText: 'ann' }).getByRole('checkbox').uncheck();
  for (const name of ['ann', 'bo']) await form.locator('.council-seats label', { hasText: name }).getByRole('checkbox').check();
  // This walk follows an open council, whose seats answer in its room (councils P3 asks apart where walls allow it,
  // which blind.rs and the blind simulation hold): said so in the dialog.
  await form.locator('label', { hasText: 'Where each answers' }).locator('select').selectOption('no');
  // The window's end, where what it comes to is asked and what follows it, at the desk and at a phone's width, by touch.
  const toItsEnd = (modal) =>
    modal.evaluate((one) => {
      for (const scrolls of [one, ...one.querySelectorAll('*')]) {
        if (scrolls.scrollHeight > scrolls.clientHeight + 4 && getComputedStyle(scrolls).overflowY !== 'visible') scrolls.scrollTop = scrolls.scrollHeight;
      }
    });
  await toItsEnd(page.locator('.modal'));
  await page.locator('.modal').screenshot({ path: `${out}/council-0-window-desk.png` });
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  await shop(phone, true);
  const small = await openAdding(phone, { tap: true });
  await pickLine(small, 'A council');
  await small.locator('.add-council').waitFor();
  await apart(phone, '.modal', "in the dialog at a phone's width");
  await phone.screenshot({ path: `${out}/council-4-phone.png` });
  await toItsEnd(phone.locator('.modal'));
  await phone.screenshot({ path: `${out}/council-0-window-phone.png` });
  await phone.context().close();

  // How many must approve and how long each has are asked here in words, each saying what is usual (card 1566), and not
  // only under the council's settings by their names.
  const approve = form.locator('label', { hasText: 'How many must approve' }).locator('select');
  const within = form.locator('label', { hasText: 'How long each has to answer' }).locator('select');
  const usual = [await approve.locator('option:checked').innerText(), await within.locator('option:checked').innerText()];
  expect(`more than half and as long as it takes said as usual, got ${usual}`, usual.join() === 'More than half (usual),As long as it takes (usual)');
  await approve.selectOption({ label: 'A number of them' });
  const many = form.locator('label', { hasText: 'How many' }).locator('input[type="number"]');
  await many.fill('3');
  expect(`a number past the seats said in the foot, got "${await form.locator('.modal-foot .faint').innerText()}"`, (await form.locator('.modal-foot .faint').innerText()) === 'How many must approve is a number from 1 to 2.' && (await add.isDisabled()));
  await approve.selectOption({ label: 'All of them' });
  expect('no number asked for all of them', (await many.count()) === 0);
  await within.selectOption({ label: '30 minutes' });
  await apart(page, '.modal', 'in the dialog at the desk');
  await page.screenshot({ path: `${out}/council-1-adding.png` });
  await add.click();
  await dialog.waitFor({ state: 'detached' });

  // ── A member of its own kind ───────────────────────────────────────────────
  await page.locator('.channel > .split > .view-head').getByRole('button', { name: /participants?$/ }).click();
  const who = page.getByRole('menu', { name: 'Participants' });
  await who.getByText('review', { exact: true }).waitFor();
  const listedAs = (await who.locator('[role="menuitem"], .people-line, li').filter({ hasText: 'review' }).first().innerText()).replace(/\s+/g, ' ');
  expect(`review listed as a council, got "${listedAs}"`, listedAs.includes('council'));
  await page.keyboard.press('Escape');
  // And under the channel in the side panel, a group of its own after the agents.
  const groups = await page.locator('.nav .tree .fold-label, .nav .tree [data-fold] > .nav-row .truncate').allInnerTexts().catch(() => []);
  await page.locator('.nav .nav-who.council', { hasText: 'review' }).waitFor();
  expect(`a Councils group under #shop, got ${groups}`, (await page.locator('.nav').getByText('Councils', { exact: true }).count()) === 1);

  // ── Asked in the channel: the session in the thread ─────────────────────────
  const box = page.locator('.composer textarea').first();
  await box.fill('@review look at the branch shop-12');
  await box.press('Enter');
  // Drawn at once on its way, and again as it is kept (card 1247): what is looked at is the one kept.
  await page.locator('.message.sending').waitFor({ state: 'detached', timeout: 10000 });
  const asked = page.locator('.message', { hasText: '@review look at the branch shop-12' }).first();
  await asked.waitFor();
  // The thread under it opens from what is said of its replies.
  await asked.locator('.thread-replies, .replies, button', { hasText: /repl/ }).first().click();
  const inThread = page.locator('.thread .message, .thread-view .message');
  const opening = inThread.filter({ hasText: 'Asking 2 seats: ann and bo, each for itself, for a verdict. Each answers in #shop-review-room.' }).first();
  await opening.waitFor({ timeout: 60_000 });
  expect('the council marked as one', (await opening.locator('.when', { hasText: /^council$/ }).count()) === 1);
  // What they came to, each seat's answer folded under it until asked for.
  const answer = inThread.filter({ has: page.locator('button.council-folded') }).first();
  await answer.waitFor({ timeout: 60_000 });
  const fold = answer.locator('button.council-folded');
  expect(`the seats folded, got "${await fold.innerText()}"`, (await fold.innerText()) === 'Each seat’s answer (2)' && (await answer.locator('.council-seats-said').count()) === 0);
  await fold.click();
  const seatsSaid = await answer.locator('.council-seats-said').innerText();
  expect(`each seat's word under it, got "${seatsSaid}"`, seatsSaid.includes('ann:') && seatsSaid.includes('bo:'));
  // Nobody but the council said anything in the thread: no seat answered there.
  const authors = await inThread.locator('.who').allInnerTexts();
  expect(`only Ada and the council in the asking thread, got ${authors}`, authors.every((one) => one === 'Ada' || one === 'review'));
  await page.screenshot({ path: `${out}/council-2-thread.png` });

  // ── Its Settings, from what runs in #shop: asked in the words the New council window asks them in (card 1572) ──────
  if ((await page.locator('.context').count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
  await toolsAtRest(page).waitFor();
  await page.locator('.context').getByRole('tab', { name: /^Channel\b/ }).click();
  const councilLine = page
    .locator('.context')
    .getByRole('region', { name: 'What runs in this channel' })
    .locator('.runsin-line', { has: page.locator('.runsin-name > .truncate', { hasText: /^std\/council@\d+$/ }) });
  await councilLine.getByRole('button', { name: /^Settings of std\/council@/ }).click();
  await drawerAtRest(page).waitFor();
  const settingsForm = page.locator('.drawer form.applying');
  // Pictured first, where it asks how many must approve (by its name and kind before card 1572), and then read.
  const needing = settingsForm.locator('.comparing-label', { hasText: /^(How many must approve|needed \()/ });
  await needing.scrollIntoViewIfNeeded();
  await page.locator('.drawer').screenshot({ path: `${out}/council-9-settings-desk.png` });
  // At a phone's width, with the side panel put away as a phone has it.
  await page.setViewportSize({ width: 390, height: 844 });
  const collapse = page.getByRole('button', { name: 'Collapse the side panel' });
  if (await collapse.isVisible()) await collapse.click();
  await page.locator('.shell > .sidebar').waitFor({ state: 'detached' });
  await sideSettled(page);
  await needing.scrollIntoViewIfNeeded();
  await page.locator('.drawer').screenshot({ path: `${out}/council-9-settings-phone.png` });
  await page.setViewportSize({ width: 1280, height: 860 });
  const expand = page.getByRole('button', { name: 'Expand the side panel' });
  if (await expand.isVisible()) await expand.click();
  const asks = await settingsForm.locator('.comparing-label').evaluateAll((all) => all.map((one) => one.textContent.trim()));
  for (const words of ['How many must approve', 'How long each has to answer', 'How they answer', 'What it comes to', 'Who sits on it']) {
    expect(`the council's Settings to ask "${words}", got ${JSON.stringify(asks)}`, asks.some((one) => one === words || one === `${words} (needed)`));
  }
  expect(`no setting asked by its name and kind, got ${JSON.stringify(asks)}`, !asks.some((one) => /\((number|string|list)/.test(one) || /^(needed|within|mode) /.test(one)));
  await apart(page, '.drawer', 'the council\'s Settings at the desk');
  await settingsForm.getByRole('button', { name: 'Not now', exact: true }).click();
  await page.locator('.drawer').waitFor({ state: 'detached' });
  // Back to the thread it was asked in, opened again from what is said of its replies.
  await asked.locator('.thread-replies, .replies, button', { hasText: /repl/ }).first().click();
  await opening.waitFor();

  // ── Read about from its face ────────────────────────────────────────────────
  await opening.locator('.avatar').first().click();
  const panel = toolsAtRest(page);
  const about = panel.locator('.council-seen');
  await about.waitFor();
  await about.locator('.council-settings li').first().waitFor();
  const lines = await about.locator('.council-settings li').allInnerTexts();
  expect(`its settings in plain words, got ${JSON.stringify(lines)}`, lines.join(' | ') === '2 seats: ann and bo. | Each answers for itself. | Each agent’s seat has 30 minutes to answer; past it, it has not answered. | Open: every seat answers in the council’s room, which anybody who reads channels reads. | A verdict: approved when 2 of 2 choose approve, not when one says reject.');
  expect('where its seats answer', (await about.locator('.council-room-open').innerText()) === '#shop-review-room');
  // Ann and bo were brought into #shop as they were added, from before the council: each listed with Remove.
  const before = about.locator('.council-before li');
  await before.first().waitFor();
  expect(`ann and bo in #shop from before, got ${await before.allInnerTexts()}`, (await before.count()) === 2);
  await apart(page, '.council-seen', 'in the panel at the desk');
  await page.screenshot({ path: `${out}/council-3-about.png` });
  await before.filter({ has: page.getByText('ann', { exact: true }) }).getByRole('button', { name: 'Remove from channel' }).click();
  await page.waitForFunction(() => document.querySelectorAll('.council-seen .council-before li').length === 1, null, { timeout: 10_000 });



  // ── Its sessions and its seats' answers, each a table of the project's, written by nobody by hand ─────
  /** What a table's grid shows: each row by its id, each cell by its column. */
  function cellsOf(sel) {
    const at = document.querySelector(sel);
    if (!at) return [];
    const heads = [...at.querySelectorAll('table.grid thead tr:last-child th')].map((th) => th.dataset.column ?? '');
    return [...at.querySelectorAll('tbody tr[data-row]')].map((tr) => ({ row: tr.dataset.row, ...Object.fromEntries(heads.map((column, nth) => [column, tr.children[nth]?.textContent?.trim() ?? '']).filter(([column]) => column)) }));
  }
  /** Waits for the grid to show what `holds` (the source of a function of its cells) says: what it shows then. */
  const until = async (what, selector, holds) => {
    const met = await page
      .waitForFunction(([cells, sel, test]) => new Function('cells', `return (${test})(cells)`)(new Function(`return (${cells})`)()(sel)), [cellsOf.toString(), selector, holds.toString()], { timeout: 60_000 })
      .then(() => true, () => false);
    const cells = await page.evaluate(([source, sel]) => new Function(`return (${source})`)()(sel), [cellsOf.toString(), selector]);
    if (!met) throw new Error(`expected ${what}, got ${JSON.stringify(cells)}`);
    return cells;
  };
  await about.locator('button.council-sessions').click();
  const grid = '.view:not([hidden]) .table-body';
  const sessions = await until('the session a row, about the branch, its first round, and what it came to', grid, (cells) => cells.length === 1 && cells[0].about === 'branch shop-12' && cells[0].round === '1' && cells[0].outcome !== '' && cells[0].outcome !== 'asking');
  expect(`what was asked, as its title, got ${JSON.stringify(sessions)}`, sessions[0].title.startsWith('@review look at the branch shop-12'));
  expect('no new row offered: its rows are written by its sessions', (await page.locator('.view:not([hidden])').getByRole('button', { name: /^New/ }).count()) === 0);
  await page.screenshot({ path: `${out}/council-5-sessions.png` });
  await page.evaluate(() => (location.hash = '#/table/shop/council-ballots'));
  // A seat's title cell has Open beside its words.
  const seats = await until('a row each seat answered, naming its session by what was asked', grid, (cells) => cells.length === 2 && cells.every((one) => one.session.includes('@review look at the branch shop-12')));
  expect(`ann and bo, each in the first round, got ${JSON.stringify(seats)}`, seats.map((one) => one.title.replace(/Open$/, '')).sort().join() === 'ann,bo' && seats.every((one) => one.round === '1'));
  await page.screenshot({ path: `${out}/council-6-seats.png` });
  // And among the project's tables in the side panel.
  await unfoldAll(page);
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await resourcesOf(page).getByText('Council sessions', { exact: true }).first().waitFor();
  await page.screenshot({ path: `${out}/council-7-side-panel.png` });

  // Beside its line of the Members page's Bots, the same two.
  await page.evaluate(() => (location.hash = '#/members/bots'));
  const line = page.locator('.bots-listed .bot-line[data-actor="council:review"]');
  await line.locator('button.council-sessions').waitFor();
  await apart(page, '.bots-listed', 'in the Bots at the desk');
  await page.screenshot({ path: `${out}/council-8-bots.png` });
  await line.locator('button.council-seats').click();
  await until('the seats opened from the Bots', grid, (cells) => cells.length === 2);

  // ── Its room: a ballot for each seat, each answered in its thread ───────────
  // Among the channels in the side panel, as a person finds it.
  const rail = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfoldChannels(page);
  await page.locator('.nav').getByText('shop-review-room', { exact: true }).first().click();
  await page.locator('.channel .view-head h1', { hasText: 'shop-review-room' }).waitFor();
  const ballots = page.locator('.channel .message', { hasText: /Ballot \d of 2, for / });
  await ballots.nth(1).waitFor();
  expect(`two ballots, got ${await ballots.count()}`, (await ballots.count()) === 2);
  await page.screenshot({ path: `${out}/council-3b-room.png` });
  // One for each seat, handed by the bot. (On the built-in assistant a seat cannot do the work, and its turn says so
  // only to the council, which counts it as no answer: what a seat says in its ballot's thread is the API suite's.)
  const handed = (await ballots.allInnerTexts()).join(' | ');
  expect(`a ballot for ann and one for bo, got ${handed}`, handed.includes('Ballot 1 of 2, for ann') && handed.includes('Ballot 2 of 2, for bo'));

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
