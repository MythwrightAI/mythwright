// A channel's message, a thread's and what is said on a card on its way
// (card 1247, as card 1243 did for a page's replies): sent, each is drawn at
// once where it will land, faint and saying Sending…, the box emptied and its
// button busy until the daemon answers; then the one read back takes its
// place, never two of it and never none, its words where they were. Refused,
// it is taken back out, its words back in the box and what the daemon said
// under it.
//
//   DAEMON=../target/debug/factory node scripts/messagesending.mjs [out-dir]
//
// The daemon's answer is held by the check's own interception of the request
// until the one on its way has been seen, and let go; a refusal is answered
// there too. Each step waits on what the page shows. At 1280 and 390: a
// message in a channel and another carrying on from it, a reply in its
// thread, a comment on a card and a reply under it, each also refused. The
// environment variables are those of walkthrough.mjs (`SCHEME`, `LOOK` among
// them); `UI=<folder>` serves another build of the client, and `WIDTHS=390` looks at one width alone.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { drawerAtRest, toolsAtRest } from './drawer.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'messagesending-data');
const home = join(out, 'messagesending-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;
/** The widths it is looked at, `WIDTHS=390` for one alone. */
const widths = (process.env.WIDTHS ?? '1280,390').split(',').map(Number);
const shot = (name) => `${out}/messagesending-${name}${looked}.png`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', ...(process.env.UI ? ['--ui', resolve(process.env.UI)] : [])], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** What the daemon is made to say where the check refuses one. */
const REFUSED = 'It could not be kept just now; send it again.';
const MESSAGES = '**/api/channels/*/messages';
const COMMENTS = '**/api/records/*/comments';

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('channel', 'create', 'general');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('apply', 'std/board', '--project', 'shop');
  await cli('board', 'add', 'shop', 'Sell mugs', '--body', 'Mugs with the shop on them.');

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
  const shown = async (locator, what, state = 'visible') => {
    await locator.waitFor({ state, timeout: 10000 }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  /** Signed in as Ada at a desk's width, then drawn at `width`: at a phone's the side panel is put away. */
  const signedIn = async (width) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.locator('.sidebar .nav-item', { hasText: 'general' }).first().click();
    await page.getByRole('heading', { name: '# general' }).waitFor();
    if (width !== 1280) await page.setViewportSize({ width, height: 800 });
    return page;
  };
  /**
   * Holds every `route` POST until `release` is called: the request waits in the check, and goes on to the daemon as
   * it was once let go. With `refuse`, it is answered there with a refusal instead.
   */
  const hold = async (page, route, refuse = false) => {
    let release;
    const held = new Promise((done) => (release = done));
    const seen = new Promise((asked) =>
      page.route(route, async (one) => {
        if (one.request().method() !== 'POST') return one.continue();
        asked();
        await held;
        if (refuse) return one.fulfill({ status: 409, json: { error: { kind: 'refused', message: REFUSED } } });
        return one.continue();
      }),
    );
    // Sent within ten seconds, or the check says it was not.
    const asked = Promise.race([seen, new Promise((_, late) => setTimeout(() => late(new Error(`expected ${route} to be sent`)), 10000).unref())]);
    return { seen: asked, release: () => release(), done: () => page.unroute(route) };
  };
  /**
   * Counts, from now, the copies of what says `words` among `items` in `within` each time anything there changes: the
   * fewest and the most seen. One that leaves the page for a moment counts none; one drawn twice, two.
   */
  const watch = (page, within, items, wordsIn, words) =>
    page.evaluate(
      ([within, items, wordsIn, words]) => {
        const count = () => [...document.querySelectorAll(`${within} ${items}`)].filter((one) => one.querySelector(wordsIn)?.textContent?.includes(words)).length;
        const seen = { fewest: count(), most: count() };
        window.__sentSeen = seen;
        new MutationObserver(() => {
          const now = count();
          seen.fewest = Math.min(seen.fewest, now);
          seen.most = Math.max(seen.most, now);
        }).observe(document.querySelector(within), { subtree: true, childList: true, characterData: true, attributes: true });
      },
      [within, items, wordsIn, words],
    );
  const crowded = async (page, within, what) => {
    const wrong = await pageCrowded(page, within);
    expect(`nothing over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
  };

  /**
   * Where each kind lands: what it is drawn in (`within`), each one of it (`items`), its words (`wordsIn`), what says
   * it is on its way (`saying`), and the request that sends it.
   */
  const MESSAGE = { items: '.message', wordsIn: '.body', saying: '.sending-said', route: MESSAGES };
  const COMMENT = { items: 'li.journey-spoken', wordsIn: '.journey-words', saying: '.journey-sending', route: COMMENTS };

  /** Sends `words` from `box` by `press` while the answer is held: what is seen then, and once it is let go. */
  const sent = async (page, kind, within, words, box, press, where, picture) => {
    const answer = await hold(page, kind.route);
    await box.fill(words);
    await press();
    await answer.seen;
    const sending = page.locator(`${within} ${kind.items}.sending`, { hasText: words });
    await shown(sending, `it drawn at once, on its way, ${where}`);
    const says = (await sending.locator(kind.saying).innerText()).trim();
    expect(`it to say Sending… ${where}, got ${says}`, says === 'Sending…');
    expect(`the box emptied ${where}`, (await box.inputValue()) === '');
    const faint = await sending.evaluate((one) => Number(getComputedStyle(one).opacity));
    expect(`the one on its way drawn faint ${where}, got opacity ${faint}`, faint < 1);
    const before = (await sending.locator(kind.wordsIn).boundingBox()).y;
    await watch(page, within, kind.items, kind.wordsIn, words);
    if (picture) {
      await crowded(page, within, `with one on its way ${where}`);
      await page.screenshot({ path: shot(picture) });
    }
    return {
      /** Lets the answer go: the one kept, by its own words, where the one on its way was, and never two nor none. */
      landed: async () => {
        answer.release();
        const landedWords = page.locator(`${within} ${kind.items}:not(.sending) ${kind.wordsIn}`, { hasText: words });
        await shown(landedWords, `it as the daemon keeps it ${where}`);
        await shown(sending, `the one on its way gone once it is read back ${where}`, 'detached');
        const after = (await landedWords.boundingBox()).y;
        const counted = await page.evaluate(() => window.__sentSeen);
        expect(`it never gone nor drawn twice ${where}, got ${JSON.stringify(counted)}`, counted.fewest === 1 && counted.most === 1);
        expect(`it kept where the one on its way was ${where}, from ${before} to ${after}`, Math.abs(after - before) <= 1);
        await answer.done();
        return landedWords.locator(`xpath=ancestor::*[contains(concat(" ", normalize-space(@class), " "), " ${kind.items.split('.').at(-1)} ")][1]`);
      },
    };
  };
  /** Sends `words` and has it refused: drawn on its way first, then taken back out, its words back and the daemon's sentence under the box. */
  const refused = async (page, kind, within, words, box, press, said, where, picture) => {
    const refusing = await hold(page, kind.route, true);
    await box.fill(words);
    await press();
    await refusing.seen;
    await shown(page.locator(`${within} ${kind.items}.sending`, { hasText: words }), `the refused one drawn on its way first ${where}`);
    refusing.release();
    await shown(said, `what the daemon said under the box ${where}`);
    expect(`the daemon's sentence under the box ${where}, got ${await said.innerText()}`, (await said.innerText()).trim() === REFUSED);
    expect(`its words back in the box ${where}, got ${await box.inputValue()}`, (await box.inputValue()) === words);
    await shown(page.locator(`${within} ${kind.items}`, { hasText: words }), `the refused one taken back out ${where}`, 'detached');
    await refusing.done();
    if (picture) await page.screenshot({ path: shot(picture) });
    await box.fill('');
  };

  for (const width of widths) {
    const at = `at ${width}`;
    const page = await signedIn(width);

    // ── A message in the channel, and another carrying on from it ─────────
    const composer = page.locator('.channel > .split .composer');
    const box = composer.getByLabel('Message');
    await shown(box, `the channel's box ${at}`);
    const send = composer.getByRole('button', { name: 'Send', exact: true });
    const list = '.channel > .split .messages';
    const first = await sent(page, MESSAGE, list, `The mugs are in, ${width}.`, box, () => box.press('Enter'), `in the channel ${at}`, `${width}-01-channel-sending`);
    expect(`Send busy while it is on its way ${at}`, (await send.getAttribute('aria-busy')) === 'true' && (await send.isDisabled()));
    const message = await first.landed();
    expect(`Send no longer busy ${at}`, (await send.getAttribute('aria-busy')) === null);
    const next = await sent(page, MESSAGE, list, `And the lids, ${width}.`, box, () => send.click(), `carrying on from the last ${at}`, `${width}-02-channel-carried-on`);
    await next.landed();
    await crowded(page, list, `with the messages kept ${at}`);
    await page.screenshot({ path: shot(`${width}-03-channel-kept`) });
    await refused(page, MESSAGE, list, `Refused, ${width}.`, box, () => box.press('Enter'), composer.locator('.sent-refused'), `in the channel ${at}`, `${width}-04-channel-refused`);

    // ── A reply in its thread ──────────────────────────────────────────────
    await message.hover();
    await message.getByRole('button', { name: 'Reply in thread' }).click();
    // The panel the thread is read in slides in: looked at once it is where it will be.
    await toolsAtRest(page).waitFor();
    const thread = '.thread .messages';
    const threadComposer = page.locator('.thread .composer');
    const threadBox = threadComposer.locator('textarea').first();
    await shown(threadBox, `the thread's box ${at}`);
    const reply = await sent(page, MESSAGE, thread, `Under it, ${width}.`, threadBox, () => threadBox.press('Enter'), `in the thread ${at}`, `${width}-05-thread-sending`);
    await reply.landed();
    await refused(page, MESSAGE, thread, `Refused in the thread, ${width}.`, threadBox, () => threadBox.press('Enter'), threadComposer.locator('.sent-refused'), `in the thread ${at}`);
    await page.locator('.thread').getByRole('button', { name: /^Close/ }).first().click().catch(() => {});

    // ── A comment on a card, and a reply under it ──────────────────────────
    await page.setViewportSize({ width: 1280, height: 860 });
    await page.evaluate(() => (location.hash = '#/board/shop'));
    await page.locator('.board .card', { hasText: 'Sell mugs' }).click();
    const drawer = drawerAtRest(page);
    await drawer.getByRole('tab', { name: /^Comments/ }).click();
    if (width !== 1280) await page.setViewportSize({ width, height: 800 });
    const sayBox = drawer.getByLabel('Say something on this card');
    await shown(sayBox, `the card's box ${at}`);
    await page.waitForFunction(() => [...document.querySelectorAll('.drawer, .drawer *')].every((one) => one.getAnimations().length === 0), null, { timeout: 10000 });
    const say = drawer.locator('.card-say').getByRole('button', { name: /^Say/ });
    const panel = '.drawer[data-rest] .talked-panel';
    const comment = await sent(page, COMMENT, panel, `Ship them Friday, ${width}.`, sayBox, () => say.click(), `on the card ${at}`, `${width}-06-card-sending`);
    expect(`Say busy while it is on its way ${at}, got ${await say.innerText()}`, (await say.getAttribute('aria-busy')) === 'true' && (await say.innerText()).trim() === 'Saying…');
    await comment.landed();
    expect(`Say as it was ${at}`, (await say.innerText()).trim() === 'Say');
    const commented = drawer.locator('.comment-thread', { hasText: `Ship them Friday, ${width}.` });
    await commented.getByRole('button', { name: 'Reply to Ada' }).click();
    const replyBox = commented.locator('textarea');
    await shown(replyBox, `the box under the comment ${at}`);
    const under = await sent(page, COMMENT, panel, `Friday it is, ${width}.`, replyBox, () => commented.locator('.reply-send').click(), `under the comment ${at}`);
    await under.landed();
    expect(`the reply under the comment it answers ${at}`, (await drawer.locator('.comment-replies li.journey-spoken', { hasText: `Friday it is, ${width}.` }).count()) === 1);
    await crowded(page, '.drawer', `with the comments kept ${at}`);
    await page.screenshot({ path: shot(`${width}-07-card-kept`) });
    await refused(page, COMMENT, panel, `Refused on the card, ${width}.`, sayBox, () => say.click(), drawer.locator('.card-say .sent-refused'), `on the card ${at}`, `${width}-08-card-refused`);
    await page.context().close();
  }

  // The daemon kept each once, and nothing refused.
  const said = (await cli('read', 'general', '--limit', '50')).stdout;
  const times = (words) => said.split(words).length - 1;
  for (const width of widths)
    for (const words of [`The mugs are in, ${width}.`, `And the lids, ${width}.`]) expect(`the channel to keep "${words}" once, got ${said}`, times(words) === 1);
  expect(`nothing refused kept, got ${said}`, times('Refused') === 0);
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/messagesending-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`messagesending: all good; pictures in ${out}`);
