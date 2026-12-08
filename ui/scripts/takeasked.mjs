// A take an agent asks for, decided on the page of the line that tells the
// person who applied what it moves (`views/takepart.tsx`, over
// `ui/src/takeasked.ts`; `told::taken`).
//
//   DAEMON=../target/debug/factory node scripts/takeasked.mjs [out-dir]
//
// Ada owns the factory and applies, from a terminal, shop's own `tally`,
// which stands. An agent she invited (`helper`, which may load and apply
// blueprints) loads another version and asks for the take: nothing moves,
// and Ada is told by a line of her inbox. The line's page says who asks to
// move what onto which version, that it runs as Ada before and after and
// what the version may use, that it waits for her, and Approve and Decline.
// She approves it there: the page says so, the instance runs the agent's
// version, and its latest version was applied by Ada and not the agent.
// Then on a phone, a later version asked for and declined with why: nothing
// moves, and the agent is shown why. The part by its boxes at three widths
// and a phone's, nothing of it over anything else or past the page, the
// buttons a finger's size on the phone. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { blueprint, loaded } from './behaved.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'takeasked-data');
const home = join(out, 'takeasked-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const helper = (...args) => cli('--as', 'helper', ...args);

// Shop's own `tally`, which stands and says which version counted.
const tally = (mark) =>
  blueprint({
    name: 'tally',
    on: { added: { hears: { on: 'tally.add' }, steps: [{ key: 'said', do: 'emit', with: { topic: 'tally.counted', mark } }] } },
  });
const json = async (...args) => JSON.parse((await cli(...args, '--json')).stdout);
// What `tally` runs now, and who applied its latest version.
const runs = async () => {
  const listed = (await json('processes', '--project', 'shop')).instances.find((one) => one.key === 'tally');
  const versions = JSON.parse((await cli('api', 'GET', `/api/processes/${listed.id}/versions`)).stdout).versions;
  return { blueprint: listed.blueprint, by: versions[0].by };
};

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(cli, join(home, 'ada'), tally('one'), '--project', 'shop');
  await cli('apply', 'tally', '--project', 'shop');
  const before = await runs();
  const invited = (await cli('agent', 'invite', 'helper', '--project', 'shop', '--scope', 'blueprints:run', '--scope', 'blueprints:read', '--scope', 'projects', '--scope', 'emit', '--scope', 'inbox')).stdout;
  await cli('agent', 'join', invited.split('\n')[1].trim());
  // The agent loads a version of its own and asks for the take: what it was told.
  const asks = async (mark) => {
    await loaded(helper, join(home, 'helper'), tally(mark), '--project', 'shop');
    const said = (await helper('blueprint', 'take', 'tally', '--project', 'shop')).stdout;
    const ask = /(ask_\w+) asked of/.exec(said)?.[1];
    if (!ask) throw new Error(`expected the take to be asked, got ${said}`);
    return ask;
  };
  const first = await asks('two');
  const waiting = await runs();
  if (waiting.blueprint !== before.blueprint) throw new Error(`expected nothing to move before it is approved, got ${JSON.stringify(waiting)}`);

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
  const signedIn = async (how = { viewport: { width: 1280, height: 860 } }) => {
    const context = await browser.newContext({ ...how, colorScheme: process.env.SCHEME ?? 'dark' });
    const page = await context.newPage();
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.panes').waitFor();
    return page;
  };
  // The page of the line that tells of the ask `ask`, opened from the box.
  const opened = async (page, ask, how = 'click') => {
    if (how === 'tap') {
      await page.getByRole('button', { name: 'Expand the side panel', exact: true }).tap();
      await page.locator('.rail .rail-inbox').first().tap();
    } else if (!(await page.getByRole('navigation', { name: 'Inbox' }).isVisible())) await page.locator('.rail .rail-inbox').first().click();
    const box = page.getByRole('navigation', { name: 'Inbox' });
    if (how === 'click') await page.mouse.move(900, 700);
    const line = box.locator('.inbox-line', { hasText: 'helper asks to move tally of tally in shop' }).first();
    await line.locator('.inbox-press')[how]({ position: { x: 24, y: 10 } });
    const shown = page.locator('.inbox-page');
    const part = shown.locator(`.told-take[data-ask="${ask}"]`);
    await part.waitFor();
    return part;
  };
  // Nothing of the part over anything else or past the page, and nothing to scroll sideways.
  const apart = async (page, what) => {
    const found = await page.evaluate(() => {
      const edge = (document.querySelector('.inbox-page-message') ?? document.querySelector('.inbox-page')).getBoundingClientRect();
      const picked = '.told-take > .inbox-page-label, .told-take .told-go-says, .told-take .told-go-standing, .told-take .told-go-whynot, .told-take .told-go-acts button, .told-take .told-fail-label, .told-take .told-fail-acts button';
      const boxes = [...document.querySelectorAll(picked)].map((one) => ({ said: one.textContent.trim().slice(0, 30) || one.className, box: one.getBoundingClientRect() })).filter((one) => one.box.width > 0);
      const wrong = [];
      for (const [index, one] of boxes.entries()) {
        if (one.box.left < edge.left - 0.5 || one.box.right > edge.right + 0.5) wrong.push(`${one.said} leaves the page`);
        for (const two of boxes.slice(index + 1)) {
          const over = Math.min(one.box.right, two.box.right) - Math.max(one.box.left, two.box.left) > 0.5 && Math.min(one.box.bottom, two.box.bottom) - Math.max(one.box.top, two.box.top) > 0.5;
          if (over) wrong.push(`${one.said} lies over ${two.said}`);
        }
      }
      const page = document.querySelector('.inbox-page');
      return { count: boxes.length, wrong, sideways: document.documentElement.scrollWidth - window.innerWidth, within: page.scrollWidth - page.clientWidth };
    });
    expect(`the take ${what}: something to be there`, found.count >= 4);
    expect(`the take ${what}: nothing over anything else or outside the page, got ${found.wrong.join('; ')}`, found.wrong.length === 0);
    expect(`the take ${what}: nothing to scroll sideways, got ${found.sideways}px and ${found.within}px`, found.sideways <= 0 && found.within <= 0);
  };

  // ── Ada's page: who asks to move what onto which version, whom it runs as, and what she may do ──
  const page = await signedIn();
  let loads = 0;
  page.on('load', () => (loads += 1));
  const one = await opened(page, first);
  await one.locator('.inbox-page-label', { hasText: /^helper asks to move tally of tally onto version \w+$/ }).waitFor();
  expect('whom it runs as, and what the version may use', /^It runs as Ada before and after, and may use .*blueprints:run/.test(await one.locator('.told-go-says').textContent()));
  expect('it to wait for Ada', (await one.locator('.told-go-standing').textContent()) === 'It waits for Ada to approve it, and nothing moves until then.');
  for (const width of [1280, 900, 640]) {
    await page.setViewportSize({ width, height: 860 });
    await apart(page, `at ${width} wide`);
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.screenshot({ path: `${out}/takeasked-1-told.png` });
  await one.screenshot({ path: `${out}/takeasked-1-part.png` });
  // What the line is about is what the take moves: pressed, its latest run opens.
  expect('the line about the instance it moves', (await page.locator('.inbox-page-about').textContent()).includes('its latest run'));

  // ── Ada approves it: the page says so, and the instance runs the agent's version as Ada ──
  await one.getByRole('button', { name: 'Approve', exact: true }).click();
  await one.locator('.told-done', { hasText: /^Approved: tally of tally take version \w+\.$/ }).waitFor();
  await one.locator('.told-go-standing', { hasText: /^Ada approved it: it takes version \w+ and runs as Ada still\.$/ }).waitFor();
  expect('nothing more to press once it is decided', (await one.getByRole('button', { name: /^(Approve|Decline)$/ }).count()) === 0);
  const after = await runs();
  expect(`the instance to run the agent's version, applied by Ada, got ${JSON.stringify(after)} from ${JSON.stringify(before)}`, after.blueprint !== before.blueprint && after.by === before.by && after.by.startsWith('user:'));
  expect(`Ada's page never to have been read again, was ${loads} times`, loads === 0);
  await page.screenshot({ path: `${out}/takeasked-2-approved.png` });
  await page.close();

  // ── A phone: a later version asked for and declined with why; nothing moves, and the agent is shown why ──
  const second = await asks('three');
  const phone = await signedIn({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 });
  const two = await opened(phone, second, 'tap');
  await two.getByRole('button', { name: 'Approve', exact: true }).waitFor();
  await apart(phone, 'on a phone');
  const fingers = await two.locator('.told-go-acts button').evaluateAll((all) => all.map((button) => button.getBoundingClientRect().height));
  expect(`the buttons a finger's size on a phone, got ${fingers}`, fingers.every((tall) => tall >= 40));
  await two.getByRole('button', { name: 'Decline', exact: true }).tap();
  await two.locator('textarea').fill('not before the sale');
  await apart(phone, 'with Decline open on a phone');
  await phone.screenshot({ path: `${out}/takeasked-3-phone-declining.png` });
  await two.getByRole('button', { name: 'Decline it', exact: true }).tap();
  await two.locator('.told-go-standing', { hasText: 'Ada declined it: not before the sale, and nothing moved.' }).waitFor();
  const still = await runs();
  expect(`nothing to move once declined, got ${JSON.stringify(still)}`, still.blueprint === after.blueprint);
  const theirs = JSON.parse((await helper('asked', second, '--json')).stdout);
  expect(`the agent shown it declined with why, got ${JSON.stringify(theirs)}`, theirs.status === 'declined' && theirs.decided?.why === 'not before the sale');
  await phone.screenshot({ path: `${out}/takeasked-4-phone-declined.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  console.error(await cli('asked').then((said) => said.stdout, (why) => String(why)));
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
