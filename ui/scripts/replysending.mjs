// A reply on its way (card 1243): pressed, Post draws the reply at once
// where it will land, faint and saying Sending… where its time will be,
// empties the box and says Posting… on itself until the daemon answers;
// then the reply read back takes its place, never two of it and never none.
// Refused, it is taken back out, its words back in the box and what the
// daemon said under it.
//
//   DAEMON=../target/debug/factory node scripts/replysending.mjs [out-dir]
//
// The daemon's answer is held by the check's own interception of the request
// until the reply on its way has been seen, and let go; a refusal is answered
// there too. Each step waits on what the page shows. At 1280 and 390, to the
// page as a whole and under a reply. The environment variables are those of
// walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { openPane } from './topicdrawer.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'replysending-data');
const home = join(out, 'replysending-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;
const shot = (name) => `${out}/replysending-${name}${looked}.png`;

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** What the daemon is made to say where the check refuses a reply. */
const REFUSED = 'The page could not keep it just now; post it again.';

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('page', 'make', 'Handbook', '--body', 'Where everything is.');
  // Its post says something, so it is an article: its replies are in its drawer's Comments.
  const made = (await cli('page', 'make', 'Which store', '--discussion', '--body', 'The quiet one or the loud one.')).stdout;
  const id = made.match(/@-topics-[0-9]+/)?.[0];
  if (!id) throw new Error(`expected the page made, got ${made}`);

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
  const signedIn = async (width) => {
    const context = await browser.newContext({ viewport: { width, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor({ state: 'attached' });
    await page.goto(`${url}/topic/${encodeURIComponent(id)}`);
    await page.locator(`.topic-page[data-topic="${id}"]`).waitFor();
    return page;
  };
  const still = (page) =>
    page.waitForFunction(
      () => !document.querySelector('.pane-leaving, .drawer-leaving') && [...document.querySelectorAll('.drawer, .drawer *')].every((one) => one.getAnimations().length === 0),
      null,
      { timeout: 10000 },
    );
  const crowded = async (page, what) => {
    await still(page);
    const wrong = await pageCrowded(page, '.drawer');
    expect(`nothing of the drawer over anything else ${what}: ${wrong.join('; ')}`, wrong.length === 0);
  };
  /**
   * Holds every reply posted until `release` is called: the request waits in the check, and goes on to the daemon
   * as it was once let go. With `refuse`, it is answered there with a refusal instead.
   */
  const hold = async (page, refuse = false) => {
    let release;
    const held = new Promise((done) => (release = done));
    const seen = new Promise((asked) =>
      page.route('**/api/pages/*/replies', async (route) => {
        if (route.request().method() !== 'POST') return route.continue();
        asked();
        await held;
        if (refuse) return route.fulfill({ status: 409, json: { error: { kind: 'refused', message: REFUSED } } });
        return route.continue();
      }),
    );
    return { seen, release: () => release(), done: () => page.unroute('**/api/pages/*/replies') };
  };
  /**
   * Counts, from now, the copies of the reply that says `words` each time the drawer changes: the fewest and the most
   * seen. A reply that leaves the page for a moment counts none; one drawn twice, two.
   */
  const watch = (page, words) =>
    page.evaluate((words) => {
      const count = () => [...document.querySelectorAll('.drawer .topic-reply')].filter((one) => one.querySelector('.topic-reply-words')?.textContent?.includes(words)).length;
      const seen = { fewest: count(), most: count() };
      window.__replySeen = seen;
      new MutationObserver(() => {
        const now = count();
        seen.fewest = Math.min(seen.fewest, now);
        seen.most = Math.max(seen.most, now);
      }).observe(document.querySelector('.drawer'), { subtree: true, childList: true, characterData: true });
    }, words);
  const seen = (page) => page.evaluate(() => window.__replySeen);

  /** Posts `words` from `box` with `press` while the answer is held: what is seen then, and once it is let go. */
  const posted = async (page, words, box, press, where, picture) => {
    const answer = await hold(page);
    await box.fill(words);
    await press.click();
    await answer.seen;
    const sending = page.locator('.drawer .topic-reply.sending', { hasText: words });
    await shown(sending, `the reply drawn at once, on its way, ${where}`);
    expect(`it to say Sending… where its time will be ${where}`, (await sending.locator('.topic-reply-sending').innerText()).trim() === 'Sending…');
    // The page's own box stays, emptied, its button busy; one under a reply is put away, the reply drawn where it was.
    const away = (await box.count()) === 0;
    expect(`the box under a reply put away while it is sent`, away === (where === 'under a reply'));
    if (!away) {
      expect(`the box emptied ${where}`, (await box.inputValue()) === '');
      expect(`the button to say it is posting ${where}, got ${await press.innerText()}`, /…$/.test((await press.innerText()).trim()) && (await press.isDisabled()));
    }
    const faint = await sending.evaluate((one) => Number(getComputedStyle(one).opacity));
    expect(`the reply on its way drawn faint ${where}, got opacity ${faint}`, faint < 1);
    const before = (await sending.locator('.topic-reply-words').boundingBox()).y;
    await watch(page, words);
    if (picture) {
      await crowded(page, `with a reply on its way ${where}`);
      await page.screenshot({ path: shot(picture) });
    }
    answer.release();
    // By its own words: a reply holds those answering it, so a reply found by what it holds may be the one above.
    const landedWords = page.locator('.drawer .topic-reply:not(.sending) .topic-reply-words', { hasText: words });
    await shown(landedWords, `the reply as the daemon keeps it ${where}`);
    await shown(sending, `the one on its way gone once it is read back ${where}`, 'detached');
    const after = (await landedWords.boundingBox()).y;
    const landed = landedWords.locator('xpath=ancestor::li[contains(@class, "topic-reply")][1]');
    const counted = await seen(page);
    expect(`the reply never gone from the page nor drawn twice ${where}, got ${JSON.stringify(counted)}`, counted.fewest === 1 && counted.most === 1);
    expect(`the reply read back where the one on its way was ${where}, from ${before} to ${after}`, Math.abs(after - before) <= 1);
    // A box under a reply is put away once its reply is kept; the page's own stays, its button back as it was.
  if ((await press.count()) > 0) expect(`the button back as it was ${where}`, !/…$/.test((await press.innerText()).trim()));
    await answer.done();
    return landed;
  };

  // ── To the page as a whole, at 1280 ─────────────────────────────────────
  const page = await signedIn(1280);
  let comments = await openPane(page, 'comments', 'its Comments');
  const box = comments.getByRole('textbox', { name: 'Reply to the page', exact: true });
  const post = comments.locator('.topic-reply-box').first().getByRole('button', { name: /^Post/ });
  await shown(box, 'the box to reply to the page');
  const first = await posted(page, 'The quiet one, by the river.', box, post, 'at 1280', '01-sending');
  await crowded(page, 'with the reply kept');
  await page.screenshot({ path: shot('02-kept') });

  // ── Under a reply ───────────────────────────────────────────────────────
  await first.getByRole('button', { name: 'Reply', exact: true }).click();
  const under = comments.getByRole('textbox', { name: 'Reply to Ada', exact: true });
  await shown(under, 'the box under the reply');
  const replyButton = comments.locator('.topic-replies .topic-reply-box').getByRole('button', { name: /^Repl/ });
  await posted(page, 'Agreed: the river one.', under, replyButton, 'under a reply', '06-under-sending');
  expect('the box under the reply put away once its reply is kept', (await under.count()) === 0);
  expect('it under the reply it answers', (await first.locator('.topic-replies-under .topic-reply', { hasText: 'Agreed: the river one.' }).count()) === 1);

  // ── Refused: taken back out, the words back in the box ──────────────────
  const refusing = await hold(page, true);
  await box.fill('Second thoughts: the loud one.');
  await post.click();
  await refusing.seen;
  await shown(page.locator('.drawer .topic-reply.sending', { hasText: 'Second thoughts' }), 'the refused one drawn on its way first');
  refusing.release();
  const said = comments.locator('.topic-reply-failed');
  await shown(said, 'what the daemon said under the box');
  expect(`the daemon's sentence under the box, got ${await said.innerText()}`, (await said.innerText()).trim() === REFUSED);
  expect('its words back in the box', (await box.inputValue()) === 'Second thoughts: the loud one.');
  await shown(page.locator('.drawer .topic-reply', { hasText: 'Second thoughts' }), 'the refused one taken back out', 'detached');
  await refusing.done();
  await crowded(page, 'with a reply refused');
  await page.screenshot({ path: shot('03-refused') });
  // Posted again, it is kept, and what was said of the refusal goes.
  await posted(page, 'Second thoughts: the loud one.', box, post, 'posted again');
  await shown(said, 'the refusal gone once it is posted again', 'detached');
  await page.context().close();

  // ── At a phone's width ──────────────────────────────────────────────────
  const phone = await signedIn(390);
  comments = await openPane(phone, 'comments', "Comments at a phone's width");
  const phoneBox = comments.getByRole('textbox', { name: 'Reply to the page', exact: true });
  await posted(phone, 'And from the phone.', phoneBox, comments.locator('.topic-reply-box').first().getByRole('button', { name: /^Post/ }), 'at 390', '04-phone-sending');
  await crowded(phone, "at a phone's width");
  await phone.screenshot({ path: shot('05-phone-kept') });
  await phone.context().close();

  const kept = JSON.parse((await cli('page', 'show', id, '--json')).stdout);
  const bodies = (kept.replies ?? []).map((one) => one.body);
  expect(`the daemon to keep each once, got ${JSON.stringify(bodies)}`, bodies.filter((one) => one === 'Second thoughts: the loud one.').length === 1 && bodies.length === 4);
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  if (shownLast) await shownLast.screenshot({ path: `${out}/replysending-failed${looked}.png` }).catch(() => {});
} finally {
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`replysending: all good; pictures in ${out}`);
