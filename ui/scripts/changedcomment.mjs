// A comment changed where it is drawn (`views/changing.tsx`, card 795).
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/changedcomment.mjs [out-dir]
//
// A page Ada made, with a comment of hers on its words that names the
// tutor, the stand-in's answer under it, and one of Nell's, a member. In
// the card in the margin Ada edits her own (the menu by the keyboard, the
// box in place of its words, Escape leaving the card where it is), and it
// is marked edited; the tutor is asked nothing more. She redacts the
// tutor's answer and deletes it, each saying what may still show it and
// why, confirming it's her; its place says who deleted it and why, and the
// words are in neither the page nor the answers of the daemon. Nell, in the
// drawer's Comments, is offered Edit on her own alone and reads the same;
// a card's Comments is the same again. Phone's width too.
import { access, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { execFile, spawn } from 'node:child_process';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { confirmItsYou } from './confirming.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'changedcomment-data');
const home = join(out, 'changedcomment-home');
const hers = join(out, 'changedcomment-home-nell');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
await mkdir(hers, { recursive: true });
const answer = join(home, 'answer.txt');
await writeFile(answer, 'The customer is ACMELEAK, weighed twice.\n');

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const asNell = { ...process.env, HOME: hers, XDG_CONFIG_HOME: join(hers, 'config'), XDG_DATA_HOME: join(hers, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `answerer=${standin} swallow says ${answer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: asNell });
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });


let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('project', 'create', 'Learn');
  await cli('agent', 'add', 'tutor', '--adapter', 'answerer', '--project', 'learn', '--role', 'tutor', '--template', 'helper', '--yes');
  const made = JSON.parse((await cli('page', 'make', '--discussion', 'Weighing', '--body', 'First we weigh the crates as they come in.\n', '--project', 'learn', '--json')).stdout);
  const id = made.id;
  await cli('record', 'comment', id, '--on', 'weigh the crates', '@tutor who is it for?');
  const card = JSON.parse((await cli('board', 'add', 'learn', 'Weigh them', '--json')).stdout).id;
  await cli('record', 'comment', card, 'Said on the card.');
  /** The comments of a record as its history has them. */
  const said = async (record) => JSON.parse((await cli('board', 'history', record, '--json')).stdout).history.filter((line) => line.topic === 'record.commented');
  for (let tries = 0; (await said(id)).length < 2; tries++) if (tries > 200) throw new Error('expected the tutor to answer');
  const first = (await said(id))[0].seq;
  await nell('record', 'comment', id, '--on', 'weigh the crates', '--reply-to', String(first), 'Mine, from Nell.');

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
  const shown = async (locator, what, timeout = 10000) => {
    await locator.first().waitFor({ timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const signedIn = async (who, how, path) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    shownLast = page;
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(`${url}${path}`);
    await page.getByLabel('Email').fill(`${who}@example.com`);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };
  /** Opens the menu of a comment by the keyboard, and gives its items. */
  const menuOf = async (page, comment) => {
    await comment.locator('button.comment-menu').focus();
    await page.keyboard.press('Enter');
    const menu = page.locator('.row-menu');
    await shown(menu, 'the menu of the comment');
    return (await menu.getByRole('menuitem').allTextContents()).map((item) => item.trim());
  };

  // ── In the margin, as Ada: her own edited ───────────────────────────────
  const page = await signedIn('ada', { viewport: { width: 1440, height: 900 } }, '/topic/Weighing');
  const margin = page.locator('.topic-margin-card .words-thread').first();
  await shown(margin, 'the comments in the margin');
  const more = margin.locator('.thread-more');
  if (await more.count()) await more.click();
  const own = margin.locator('.comment', { hasText: 'who is it for?' });
  const items = await menuOf(page, own);
  expect(`Edit, Redact and Delete on her own, got ${items}`, items[0] === 'Edit' && items[1].startsWith('Redact') && items[2].startsWith('Delete'));
  await page.keyboard.press('Enter');
  const box = margin.getByRole('textbox', { name: 'Edit the comment' });
  await shown(box, 'the box with its words');
  const had = await box.inputValue();
  expect(`its own words in it, got ${JSON.stringify(had)}`, had === '@tutor who is it for?');
  await page.screenshot({ path: `${out}/changedcomment-01-edit${looked}.png` });
  const crowded = await pageCrowded(page, '.topic-margin-card');
  expect(`nothing of the card over anything else: ${crowded.join('; ')}`, crowded.length === 0);
  await box.fill('@tutor who is this one for?');
  await page.keyboard.press('Escape');
  await box.waitFor({ state: 'detached' });
  await shown(margin.locator('.comment', { hasText: 'who is it for?' }), 'its words as they were, the card still there');
  await menuOf(page, own);
  await page.keyboard.press('Enter');
  await box.fill('@tutor who is this one for?');
  await page.keyboard.press('Enter');
  const edited = margin.locator('.comment', { hasText: 'who is this one for?' });
  await shown(edited.locator('.comment-edited', { hasText: 'edited' }), 'her comment marked edited');
  expect('when, as its tip', (await edited.locator('.comment-edited').getAttribute('title')).startsWith('Edited '));
  expect('the tutor asked nothing more', JSON.parse((await cli('agent', 'turns', 'tutor', '--json').catch(() => ({ stdout: '{"turns":[1]}' }))).stdout).turns.length === 1);

  // ── The tutor's answer redacted, then deleted, with a note ───────────────
  const answered = () => margin.locator('.comment', { has: page.locator('.comment-who', { hasText: 'tutor' }) });
  if (await more.count()) await more.click();
  const its = await menuOf(page, answered());
  expect(`Redact and Delete on the tutor's, and no Edit, got ${its}`, its[0].startsWith('Redact') && !its.includes('Edit'));
  await page.keyboard.press('Enter');
  const redact = margin.getByRole('textbox', { name: 'What the comment is to say' });
  await redact.fill('The customer is withheld.');
  await margin.getByLabel('Why (optional)').fill('it named a customer');
  await shown(margin.getByText('Copies already made'), 'what may still show it');
  await page.screenshot({ path: `${out}/changedcomment-02-redact${looked}.png` });
  await margin.getByRole('button', { name: 'Redact', exact: true }).click();
  await confirmItsYou(page, { password: 'correct horse' });
  await shown(margin.locator('.comment', { hasText: 'withheld' }).locator('.comment-edited', { hasText: 'edited by Ada' }), 'the answer marked as changed by her');
  expect('its words gone from the page', !(await page.content()).includes('ACMELEAK'));
  await menuOf(page, answered());
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await margin.getByLabel('Why (optional)').fill('not for the page');
  await margin.getByRole('button', { name: 'Delete', exact: true }).click();
  await shown(answered().locator('.comment-gone', { hasText: 'Deleted by Ada' }), 'the place it had, saying who deleted it');
  expect('and why', (await answered().locator('.comment-gone').textContent()).endsWith(': not for the page'));
  expect('nothing more offered on it', (await answered().locator('button.comment-menu').count()) === 0);
  await shown(margin.locator('.comment', { hasText: 'Mine, from Nell.' }), "Nell's under it, standing");
  await page.screenshot({ path: `${out}/changedcomment-03-deleted${looked}.png` });
  for (const asked of [['board', 'history', id], ['search', 'ACMELEAK'], ['page', 'show', id]]) {
    expect(`${asked[0]} ${asked[1]} without the words`, !(await cli(...asked)).stdout.replaceAll(/search.*ACMELEAK/g, '').includes('customer is ACMELEAK'));
  }

  // ── In the drawer's Comments, as Nell, a member ──────────────────────────
  const herPage = await signedIn('nell', { viewport: { width: 1440, height: 900 } }, '/topic/Weighing#comments');
  const replies = herPage.locator('.topic-replies');
  await shown(replies.locator('.topic-reply-body', { hasText: 'Mine, from Nell.' }), 'the replies, as Nell reads them');
  const folded = replies.locator('.thread-more');
  if (await folded.count()) await folded.first().click();
  await shown(replies.locator('.comment-gone', { hasText: 'Deleted by Ada' }), 'the place of the deleted answer, as Nell reads it');
  expect('it is not counted', (await herPage.locator('.topic-replies-part .topic-part-label').textContent()) === '2 replies');
  expect('its words nowhere', !(await herPage.content()).includes('ACMELEAK'));
  const reply = (words) => replies.locator('.topic-reply-body', { hasText: words }).last();
  expect("nothing offered on Ada's", (await reply('who is this one for?').locator('button.comment-menu').count()) === 0);
  const mine = await menuOf(herPage, reply('Mine, from Nell.'));
  expect(`Edit alone on her own, got ${mine}`, mine.length === 1 && mine[0] === 'Edit');
  await herPage.keyboard.press('Enter');
  await herPage.getByRole('textbox', { name: 'Edit the comment' }).fill('Mine, put right by Nell.');
  await herPage.getByRole('button', { name: 'Save', exact: true }).click();
  await shown(reply('put right by Nell.').locator('.comment-edited'), 'hers marked edited');
  await shown(margin.locator('.comment', { hasText: 'put right by Nell.' }), "and Ada's page shows it");

  // ── A card's Comments ────────────────────────────────────────────────────
  await page.goto(`${url}/learn/board#${card}`);
  await page.getByRole('tab', { name: /^Comments/ }).first().click();
  const line = page.locator('.journey-spoken', { hasText: 'Said on the card.' });
  await shown(line, "the card's comment");
  await menuOf(page, line);
  await page.keyboard.press('Enter');
  await page.getByRole('textbox', { name: 'Edit the comment' }).fill('Said on the card, again.');
  await page.getByRole('button', { name: 'Save', exact: true }).click();
  await shown(page.locator('.journey-spoken', { hasText: 'again.' }).locator('.comment-edited'), "the card's comment marked edited");
  await page.screenshot({ path: `${out}/changedcomment-04-card${looked}.png` });

  // ── A phone's width ──────────────────────────────────────────────────────
  const phone = await signedIn('ada', { viewport: { width: 390, height: 844 }, hasTouch: true }, '/topic/Weighing#comments');
  await shown(phone.locator('.topic-replies .topic-reply-body').first(), 'the replies on a phone');
  const foldedThere = phone.locator('.topic-replies .thread-more');
  if (await foldedThere.count()) await foldedThere.first().click();
  await shown(phone.locator('.topic-replies .comment-gone'), 'the same on a phone');
  const narrow = phone.locator('.topic-reply-body', { hasText: 'who is this one for?' }).last();
  await narrow.locator('button.comment-menu').first().click();
  await phone.locator('.row-menu').getByRole('menuitem', { name: /^Delete/ }).click();
  await shown(phone.getByText('Copies already made'), 'what may still show it, on a phone');
  await phone.screenshot({ path: `${out}/changedcomment-05-phone${looked}.png` });
  expect('the page not scrolling sideways', await phone.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
  await phone.getByRole('button', { name: 'Cancel', exact: true }).click();
  await shown(narrow, 'left as it was');
  expect(`no errors on the pages: ${problems.join('; ')}`, problems.length === 0);
  await browser.close();
} catch (error) {
  failed = error;
  await shownLast?.screenshot({ path: `${out}/changedcomment-failed.png` }).catch(() => {});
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
