// The inbox: the box of things addressed to whoever is signed in.
//
//   DAEMON=../target/debug/factory node scripts/inbox.mjs [out-dir]
//
// Two people: Ada, who owns the factory and says things from a terminal,
// and Nell, on a page that is never read again. The inbox is everything
// she is told: what waits on her, and news such as a message that names
// her, one box and one count (card 1307; the bell's notifications apart
// until then).
// The inbox is a place of the rail, directly below
// Resources, by the boxes, with nothing of it left at the head of any
// side panel. With nothing addressed to her it has no dot and the box
// says that it is empty. Written to in conversations, one raised in a
// thread, she is told on the rail that something waits (a grey dot, no
// number, its name saying how many), whichever panel shows, with nothing
// on the rail moved by the dot. Pressed, the side panel is the
// box, as the rail's other places make it theirs, and another place
// pressed makes it that place's; pressed again it puts the panel away, as
// they do; and a page read again shows the box where it was left
// showing. The box lists each with who said it, what it is about and its
// words, the latest first, nothing over anything else at three widths.
// The list holds still while it is pointed at, with what came counted at
// its head. A line pressed shows its conversation at the message and is
// read by its coming into view; one raised in a thread opens the thread
// beside it. A line is put away, and all of them read at once; named in a
// channel then, the line is in the box, counted and listed first, and read
// with the rest. On a phone the rail comes with the side panel, as
// it does for Resources and Channels, the inbox is pressed there and the
// box has the screen as the side panel does. The owner's own page shows
// nothing of any of it. The environment variables are those
// of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { boxCounted, inboxSaid } from './notified.mjs';
import { saysWhere } from './where.ts';
import { sideSettled } from './drawer.mjs';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'inbox-data');
const home = join(out, 'inbox-home');
const hers = join(out, 'inbox-home-nell');

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config') });
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('channel', 'create', 'general');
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
  // Somebody's page, signed in: each in a browser of their own, so that each has their own session.
  const signedIn = async (email, how = { viewport: { width: 1280, height: 860 } }) => {
    const context = await browser.newContext({ ...how, colorScheme: scheme });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  // Nell's page is opened once, and is never read again from here to the end.
  const page = await signedIn('nell@example.com');
  const owners = await signedIn('ada@example.com');
  const channels = page.getByRole('navigation', { name: 'Channels' });
  await channels.waitFor();
  await owners.getByRole('navigation', { name: 'Channels' }).waitFor();
  let loads = 0;
  page.on('load', () => (loads += 1));

  // The inbox's place on the rail says how many wait: it is called by that, for whoever hears it read out.
  const tray = (on, unread) => on.locator('.rail .rail-inbox').and(on.getByRole('button', { name: boxCounted(unread) }));
  const waits = async (on, unread, why) => {
    await tray(on, unread)
      .waitFor({ timeout: 8000 })
      .catch(async () => {
        throw new Error(`expected the rail's inbox to say ${unread} unread ${why}, got "${await on.locator('.rail .rail-inbox').getAttribute('aria-label')}"`);
      });
    // No number on the rail: a grey dot while anything waits (its name says how many), never the accent, and never
    // orange (`--unread`, cards 1293 and 1307): one count of the box, notices with the rest.
    expect(`the rail's inbox to say one count ${why}, got "${await inboxSaid(on)}"`, !/notification/i.test(await inboxSaid(on)));
    const dot = await on.locator('.rail .rail-inbox .inbox-dot').evaluateAll((all) => {
      const colour = (said) => {
        const probe = document.createElement('span');
        probe.style.color = said;
        document.body.append(probe);
        const drawn = getComputedStyle(probe).color;
        probe.remove();
        return drawn;
      };
      const [accent, unread] = [colour('var(--accent)'), colour('var(--unread)')];
      return all.map((one) => ({ ground: getComputedStyle(one).backgroundColor, accent, unread, words: one.textContent }));
    });
    expect(
      `the rail's dot ${unread ? 'there' : 'not there'}, grey, ${why}, got ${JSON.stringify(dot)}`,
      dot.length === (unread ? 1 : 0) && dot.every((one) => one.ground !== one.accent && one.ground !== one.unread && one.words === ''),
    );
    expect('no count on the rail', (await on.locator('.rail .rail-inbox .inbox-count').count()) === 0);
    expect('nothing of the inbox at the head of a side panel', (await on.locator('.sidebar .brand .rail-inbox, .sidebar .brand .inbox-count, .sidebar .brand .inbox-tray').count()) === 0);
  };
  const rail = (on, name) => on.locator('.rail').getByRole('button', { name, exact: true });
  // The rail's places by their boxes, in their order: the inbox directly below Resources and over Search, as big as the others,
  // in the rail, and its count over its own corner and no other place.
  const railed = async (on, what) => {
    const found = await on.evaluate(() => {
      const strip = document.querySelector('.rail').getBoundingClientRect();
      const places = [...document.querySelectorAll('.rail > .rail-button')].map((one) => ({ name: one.getAttribute('aria-label'), box: one.getBoundingClientRect() }));
      const count = document.querySelector('.rail .rail-inbox .inbox-dot');
      const counted = count ? count.getBoundingClientRect() : null;
      return { strip: { left: strip.left, right: strip.right }, places, counted };
    });
    const names = found.places.map((one) => (one.name.startsWith('Inbox') ? 'Inbox' : one.name));
    const at = (name) => found.places[names.indexOf(name)];
    expect(`${what}: the inbox to be directly below Resources and over Search, got ${JSON.stringify(names)}`, names.indexOf('Inbox') === names.indexOf('Resources') + 1 && names.indexOf('Search') === names.indexOf('Inbox') + 1);
    // The places of the side panel in their order (Topics just after the channels), each as big as the others, one under the next,
    // beginning the rail. The program's mark, which opens the page about it, is its last item (card 1295; over them from 1255).
    const order = ['Channels', 'Pages', 'Resources', 'Inbox', 'Search', 'Extensions'];
    expect(`${what}: the rail's places to be ${order.join(', ')} and the mark last, got ${JSON.stringify(names)}`, names.at(-1).startsWith('About ') && JSON.stringify(names.slice(0, order.length)) === JSON.stringify(order));
    order.slice(1).forEach((name, nth) => {
      const [up, down] = [at(order[nth]).box, at(name).box];
      expect(`${what}: ${name} to stand under ${order[nth]}, as big as it is and inside the rail, got ${JSON.stringify({ up, down })}`, down.top >= up.bottom - 0.5 && Math.abs(down.left - up.left) < 0.5 && Math.abs(down.width - up.width) < 0.5 && Math.abs(down.height - up.height) < 0.5 && down.left >= found.strip.left - 0.5 && down.right <= found.strip.right + 0.5);
    });
    const [over, inbox, under] = [at('Resources').box, at('Inbox').box, at('Search').box];
    expect(`${what}: the inbox to stand under Resources and over Search, as big as they are, got ${JSON.stringify({ over, inbox, under })}`, inbox.top >= over.bottom - 0.5 && under.top >= inbox.bottom - 0.5 && Math.abs(inbox.left - over.left) < 0.5 && Math.abs(inbox.width - over.width) < 0.5 && Math.abs(inbox.height - over.height) < 0.5);
    expect(`${what}: the inbox to be inside the rail`, inbox.left >= found.strip.left - 0.5 && inbox.right <= found.strip.right + 0.5);
    if (found.counted) {
      const c = found.counted;
      expect(`${what}: the dot to be inside the rail, got ${JSON.stringify(c)}`, c.left >= found.strip.left - 0.5 && c.right <= found.strip.right + 0.5);
      for (const other of found.places.filter((one) => !one.name.startsWith('Inbox'))) {
        const crosses = Math.min(c.right, other.box.right) - Math.max(c.left, other.box.left) > 0.5 && Math.min(c.bottom, other.box.bottom) - Math.max(c.top, other.box.top) > 0.5;
        expect(`${what}: the dot not to lie over ${other.name}`, !crosses);
      }
      expect(`${what}: the dot to be over the inbox's own corner`, c.left >= inbox.left - 0.5 && c.top >= inbox.top - 0.5 && c.top < inbox.top + inbox.height / 2);
    }
    return found.places.map((one) => one.box);
  };
  const box = page.getByRole('navigation', { name: 'Inbox' });
  // What the box lists, as it is read: each line by its words, one that waits after `*`.
  const READ = `[...document.querySelectorAll('nav[aria-label="Inbox"] .inbox-line')]
    .map((line) => (line.classList.contains('unread') ? '*' : '') + line.querySelector('.inbox-words').textContent)
    .join(' | ')`;
  const lists = async (on, wanted, why) => {
    const there = on.waitForFunction(`(${READ}) === ${JSON.stringify(wanted)}`, null, { timeout: 8000 });
    await there.catch(async () => {
      throw new Error(`expected the box to list "${wanted}" ${why}, got "${await on.evaluate(READ)}"`);
    });
  };
  const line = (within, words) => within.locator('.inbox-line', { hasText: words });
  // The boxes of what `selector` picks inside `within`: none lies over another, and each is inside `within`.
  const apart = async (within, selector, what) => {
    const found = await within.evaluate((frame, picked) => {
      const edge = frame.getBoundingClientRect();
      const boxes = [...frame.querySelectorAll(picked)].map((one) => ({ said: one.textContent.trim().slice(0, 30) || one.className, box: one.getBoundingClientRect() })).filter((one) => one.box.width > 0);
      const wrong = [];
      for (const [index, one] of boxes.entries()) {
        if (one.box.left < edge.left - 0.5 || one.box.right > edge.right + 0.5) wrong.push(`${one.said} leaves it`);
        for (const two of boxes.slice(index + 1)) {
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
  const HEAD = '.brand > span:first-child, .brand button, .inbox-says, .inbox-all';
  // Its × is not among them: pointed at, it lies over the end of the line's first row on a fade, as every row's buttons do
  // (`rowacts.css`, checked by rowacts.mjs); under a finger it is in its own room, and is among them there.
  const LINE = '.inbox-from, .inbox-when, .inbox-where, .inbox-words';
  const laidOut = async (on, what) => {
    const side = on.getByRole('navigation', { name: 'Inbox' });
    await apart(side, HEAD, `the head of the box ${what}`);
    for (const one of await side.locator('.inbox-line').all()) await apart(one, LINE, `a line of the box ${what}`);
    await apart(side.locator('.inbox-lines'), '.inbox-line', `the lines of the box ${what}`);
  };
  // The id of the message that says `words`, as a terminal reads the channel.
  const said = async (channel, words) => {
    const read = JSON.parse((await cli('read', channel, '--json')).stdout);
    return read.messages.find((message) => message.body.includes(words)).id;
  };

  // ── Nothing addressed to her ────────────────────────────────────────────
  await waits(page, 0, 'with nothing addressed to her');
  const without = await railed(page, 'with nothing waiting');
  await page.screenshot({ path: `${out}/inbox-1-empty.png` });
  await tray(page, 0).click();
  await box.waitFor();
  expect('the panel to be the box', (await channels.count()) === 0 && (await page.locator('nav.sidebar').count()) === 1);
  expect('the inbox to be the place of the rail that is pressed', (await tray(page, 0).getAttribute('aria-pressed')) === 'true' && (await rail(page, 'Channels').getAttribute('aria-pressed')) === 'false');
  expect(`an empty box to say so, got "${await box.locator('.inbox-lines').innerText()}"`, (await box.locator('.inbox-none').innerText()).startsWith('Nothing is here.'));
  expect(`its head to say nothing waits, got "${await box.locator('.inbox-says').innerText()}"`, (await box.locator('.inbox-says').innerText()) === 'Nothing unread');
  expect('nothing to read while nothing waits', await box.getByRole('button', { name: 'Mark all as read' }).isDisabled());
  expect('no way back of its own: the rail is that', (await box.getByRole('button', { name: /^Back to/ }).count()) === 0);
  // Pressed again, the panel is put away, as it is by any place of the rail; pressed once more, it is the box again.
  await tray(page, 0).click();
  await page.locator('.shell.side-closed').waitFor();
  expect('the box to be put away with the panel', (await box.count()) === 0);
  await tray(page, 0).click();
  await box.waitFor();
  // Another place pressed, the panel is that place's.
  await rail(page, 'Channels').click();
  await channels.waitFor();
  expect('Channels pressed to put the box away', (await box.count()) === 0);

  // ── Written to: told on the rail, whichever panel shows ─────────────────
  // A conversation written to her waits on her, one line a conversation, raised by each thing Ada says there.
  const written = async (subject, ...words) => JSON.parse((await cli('to', 'nell', '--subject', subject, ...words, '--json')).stdout).channel.id;
  const quince = await written('Quince', 'the', 'quince', 'is', 'in');
  await waits(page, 1, 'once something is written to her');
  const withOne = await railed(page, 'with one waiting');
  expect(`nothing on the rail to move as the dot comes, got ${JSON.stringify({ without, withOne })}`, JSON.stringify(without) === JSON.stringify(withOne));
  await page.mouse.move(900, 500);
  await page.screenshot({ path: `${out}/inbox-2-rail.png` });
  await cli('post', quince, '--thread', await said(quince, 'quince'), 'and', 'the', 'greengage');
  await written('Damson', 'a', 'damson', 'with a good many words after it, so that what a line says of it is more than a line of the panel is wide and has to give way');
  await written('Sloe', 'the', 'sloe');
  // What names nobody puts nothing anywhere.
  await cli('post', 'general', 'nobody', 'is', 'named');
  await waits(page, 3, 'once three conversations wait');
  await rail(page, 'Resources').click();
  await page.getByRole('navigation', { name: 'Resources' }).waitFor();
  await waits(page, 3, 'with Resources showing as with Channels');
  await rail(page, 'Extensions').click();
  await page.getByRole('navigation', { name: 'Extensions' }).waitFor();
  await waits(page, 3, 'with Extensions showing');
  await rail(page, 'Channels').click();
  await channels.waitFor();
  // The side panel folded away, the rail stays, and says it still.
  await page.getByRole('button', { name: 'Collapse the side panel', exact: true }).click();
  await sideSettled(page);
  await page.locator('.shell.side-closed').waitFor();
  await waits(page, 3, 'with the side panel folded away');
  await railed(page, 'with the side panel folded away');
  await page.screenshot({ path: `${out}/inbox-2-rail-folded.png` });
  await page.getByRole('button', { name: 'Expand the side panel', exact: true }).first().click();
  await sideSettled(page);
  await channels.waitFor();

  // ── The box in the panel ────────────────────────────────────────────────
  await tray(page, 3).click();
  const all = '*the sloe | *a damson with a good many words after it, so that what a line says of it is more than a line of the panel is wide and has to give way | *and the greengage';
  await lists(page, all, 'the latest first');
  const where = await box.locator('.inbox-where').allInnerTexts();
  expect(`each line to say what it is about and who else is in it, got ${JSON.stringify(where)}`, JSON.stringify(where) === JSON.stringify(['Sloe · with Ada', 'Damson · with Ada', 'Quince · with Ada']));
  const from = await box.locator('.inbox-from').allInnerTexts();
  expect(`each line to say who said it, got ${JSON.stringify(from)}`, from.every((name) => name === 'Ada'));
  expect(`its head to say how many wait, got "${await box.locator('.inbox-says').innerText()}"`, (await box.locator('.inbox-says').innerText()) === '3 unread');
  for (const width of [1280, 1000, 800]) {
    await page.setViewportSize({ width, height: 860 });
    await laidOut(page, `at ${width} wide`);
    await railed(page, `at ${width} wide`);
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  // Words longer than a line of the panel run to a second, and no further.
  const tall = await line(box, 'a damson').locator('.inbox-words').evaluate((words) => ({ lines: Math.round(words.clientHeight / parseFloat(getComputedStyle(words).lineHeight)), more: words.scrollHeight > words.clientHeight + 1 }));
  expect(`a long message to be read on two lines of its line and cut there, got ${JSON.stringify(tall)}`, tall.lines === 2 && tall.more);
  await page.mouse.move(900, 500);
  await page.screenshot({ path: `${out}/inbox-3-list.png` });

  // ── Held still while it is pointed at ───────────────────────────────────
  const first = line(box, 'the sloe');
  const before = await first.boundingBox();
  await first.hover();
  const rowan = await written('Rowan', 'the', 'rowan');
  await waits(page, 4, 'while the list is pointed at');
  await box.locator('.inbox-says', { hasText: '4 unread · 1 new' }).waitFor();
  const cut = await box.locator('.inbox-says').evaluate((says) => says.scrollWidth - says.clientWidth);
  expect(`what the head says of what came to be read whole, ${cut}px of it is cut off`, cut <= 0);
  const held = await first.boundingBox();
  expect(`nothing to move under the pointer as something comes, the first line was at ${before.y} and is at ${held.y}`, before.y === held.y && before.height === held.height);
  await lists(page, all, 'while it is pointed at');
  await page.screenshot({ path: `${out}/inbox-4-held.png` });
  await page.mouse.move(900, 500);
  await lists(page, `*the rowan | ${all}`, 'once the pointer has left it');
  expect(`its head to say what waits and no more, got "${await box.locator('.inbox-says').innerText()}"`, (await box.locator('.inbox-says').innerText()) === '4 unread');

  // ── A line opened ───────────────────────────────────────────────────────
  const shown = await page.locator('.space-said').first().innerText();
  await line(box, 'the sloe').locator('.inbox-open').click();
  const view = page.locator('.view[data-focused="true"]');
  await view.locator('.channel .message', { hasText: 'the sloe' }).waitFor();
  // The line that opens the conversation is read by its coming into view.
  await waits(page, 3, 'once a conversation came into view');
  await lists(page, '*the rowan | the sloe | *a damson with a good many words after it, so that what a line says of it is more than a line of the panel is wide and has to give way | *and the greengage', 'with the one read where it stood');
  expect('the panel to go on showing the box', (await box.count()) === 1);
  expect(`the panel to stay of ${shown}`, (await page.locator('.space-said').first().innerText()) === shown);
  await page.mouse.move(900, 500);
  await page.screenshot({ path: `${out}/inbox-5-opened.png` });
  // One last raised in a thread: the thread is open beside its conversation.
  await line(box, 'and the greengage').locator('.inbox-open').click();
  const thread = page.locator('.context-thread .thread');
  await thread.locator('.message', { hasText: 'and the greengage' }).waitFor();
  await waits(page, 2, 'once the conversation of the thread came into view');
  await page.screenshot({ path: `${out}/inbox-6-thread.png` });

  // ── Put away, and all read ──────────────────────────────────────────────
  await line(box, 'a damson').getByRole('button', { name: /^Put away/ }).click();
  await waits(page, 1, 'once one that waited was put away');
  await lists(page, '*the rowan | the sloe | and the greengage', 'with the one put away gone');
  const kept = (await nell('inbox', '--all')).stdout;
  expect(`what was put away to be hers still, got ${kept}`, /away\s+conversation `Damson`.*\[Ada\] a damson/.test(kept));
  await box.getByRole('button', { name: 'Mark all as read' }).click();
  await waits(page, 0, 'once all of it was read');
  await lists(page, 'the rowan | the sloe | and the greengage', 'with nothing waiting');
  expect('nothing to read once nothing waits', await box.getByRole('button', { name: 'Mark all as read' }).isDisabled());
  // What names her in a channel is a line of the box with the rest (card 1307): counted, listed first, read with them.
  await cli('post', 'general', '@nell', 'the', 'bullace', 'is', 'news');
  await waits(page, 1, 'once a message names her');
  await lists(page, '*@nell the bullace is news | the rowan | the sloe | and the greengage', 'with what named her first');
  await box.getByRole('button', { name: 'Mark all as read' }).click();
  await waits(page, 0, 'once what named her was read with the rest');
  expect(`the inbox's place to say nothing waits, got "${await inboxSaid(page)}"`, (await inboxSaid(page)) === 'Inbox' && (await page.locator('.rail .rail-inbox .inbox-dot').count()) === 0);
  await laidOut(page, 'with everything read');
  expect(`Nell's page never to have been read again, was ${loads} times`, loads === 0);

  // The owner's page shows nothing of it: the box there is the owner's own, which nothing was put in.
  await waits(owners, 0, "on the owner's page, of what was addressed to somebody else");
  await tray(owners, 0).click();
  await owners.getByRole('navigation', { name: 'Inbox' }).locator('.inbox-none').waitFor();
  // Which place of the rail was showing is kept as the others are: read again, the panel is the box still.
  await owners.reload();
  await owners.getByRole('navigation', { name: 'Inbox' }).locator('.inbox-none').waitFor();
  expect('the inbox to be the place pressed once the page was read again', (await tray(owners, 0).getAttribute('aria-pressed')) === 'true');
  await cli('post', rowan, 'and', 'the', 'medlar');

  // ── A phone's width ─────────────────────────────────────────────────────
  const phone = await signedIn('nell@example.com', { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  // The side panel starts put away there, and the rail with it: that something waits is a dot on what brings them back.
  await phone.locator('.tabs-side-waiting').waitFor();
  expect('no rail while the panel is away on a phone', !(await phone.locator('.rail').isVisible()));
  await phone.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
  await sideSettled(phone);
  await phone.getByRole('navigation', { name: 'Channels' }).waitFor();
  await waits(phone, 1, 'on a phone');
  await railed(phone, 'on a phone');
  await phone.screenshot({ path: `${out}/inbox-7-phone-rail.png` });
  await tray(phone, 1).tap();
  const small = phone.getByRole('navigation', { name: 'Inbox' });
  await small.waitFor();
  await lists(phone, '*and the medlar | @nell the bullace is news | the sloe | and the greengage', 'on a phone');
  await laidOut(phone, 'on a phone');
  const edges = await small.evaluate((side) => {
    const [panel, lines] = [side.getBoundingClientRect(), side.querySelector('.inbox-lines').getBoundingClientRect()];
    return { top: panel.top, bottom: window.innerHeight - panel.bottom, right: window.innerWidth - panel.right, inside: lines.right <= panel.right + 0.5 };
  });
  expect(`the box to have the screen as the side panel does, got ${JSON.stringify(edges)}`, edges.top <= 0.5 && edges.bottom <= 0.5 && edges.right >= 0 && edges.inside);
  await phone.screenshot({ path: `${out}/inbox-8-phone-list.png` });
  await line(small, 'the medlar').locator('.inbox-open').tap();
  await phone.locator('.channel .message', { hasText: 'and the medlar' }).waitFor();
  expect('the panel to be put away from over the page it opened', (await small.count()) === 0);
  await phone.screenshot({ path: `${out}/inbox-9-phone-opened.png` });
  // Read there, it waits nowhere: the page at the usual width says so with nothing read again.
  await waits(page, 0, 'once it was read on the phone');
  await lists(page, 'and the medlar | @nell the bullace is news | the sloe | and the greengage', 'once it was read on the phone');
  expect(`Nell's page never to have been read again, was ${loads} times`, loads === 0);

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
