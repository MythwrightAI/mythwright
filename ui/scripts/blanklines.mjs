// The empty lines a writer leaves between a page's paragraphs (card 927): kept as lines of `&nbsp;`
// (`BLANK` in `write/markdown.ts`) and read back as empty paragraphs, as many as there were.
//
//   DAEMON=../target/debug/factory node scripts/blanklines.mjs [out-dir]
//
// Ada's page Notes says "Plan.". At its end she presses Enter three times and types "After.": the page is kept as
// "Plan.", two lines of `&nbsp;` and "After.", the empty line under "After." not kept. Reloaded, the editor shows the
// two empty lines between them. Read by whoever may not change it, the empty lines are there and no `&nbsp;` is shown.
// Pictures are `blanklines-*.png`. The environment variables are those of walkthrough.mjs; several may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `blanklines-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

let failure = null;
let browser = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  const id = JSON.parse((await cli('page', 'make', '--discussion', 'Notes', '--body', 'Plan.\n', '--json')).stdout).id;
  const bodyNow = async () => JSON.parse((await cli('page', 'show', id, '--json')).stdout).page?.data?.body ?? '';
  /** The page's body as the daemon keeps it, once it holds what `holds` asks: asked again as each answer comes. */
  const kept = async (holds, what) => {
    let body = '';
    for (let asked = 0; asked < 150; asked += 1) {
      body = await bodyNow();
      if (holds(body)) return body;
    }
    throw new Error(`expected the daemon to keep ${what}, got ${JSON.stringify(body)}`);
  };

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
  /** A page signed in as Ada; one that `reads` is told she holds no `records:write`, as one who may only read. */
  const signedIn = async (reads = false) => {
    const page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' })).newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    if (reads) {
      await page.route('**/api/me', async (route) => {
        const answer = await route.fetch();
        const me = await answer.json();
        if (!me.principal) return route.fulfill({ response: answer });
        me.principal.scopes = me.principal.scopes.filter((scope) => !['*', 'records', 'records:write'].includes(scope)).concat(['records:read', 'channels:read', 'inbox:read', 'themes:read']);
        await route.fulfill({ response: answer, json: me });
      });
    }
    await page.goto(`${url}/topic/Notes`);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    return page;
  };

  const page = await signedIn();
  const writer = page.locator(`.topic-page[data-topic="${id}"] .topic-post .ProseMirror`);
  await writer.locator('p', { hasText: 'Plan.' }).waitFor();
  // Every document of the page has joined its room: none still drawn while it joins.
  await page.waitForFunction(() => document.querySelector('.topic-doc-joining') === null);
  /** The words of each paragraph of the editor, in order: an empty line as ''. */
  const lines = () => writer.evaluate((root) => [...root.querySelectorAll(':scope > p')].map((one) => one.textContent));

  // ---- Enter three times at the end, and a paragraph under: two empty lines between, kept as `&nbsp;`
  await writer.locator('p', { hasText: 'Plan.' }).click();
  await page.keyboard.press('End');
  for (let n = 0; n < 3; n += 1) await page.keyboard.press('Enter');
  await page.keyboard.type('After.');
  await writer.locator(':scope > p', { hasText: 'After.' }).waitFor();
  // And one more under it, which keeps nothing apart and is not kept.
  await page.keyboard.press('Enter');
  expect(`the editor to show two empty lines between, got ${JSON.stringify(await lines())}`, JSON.stringify(await lines()) === JSON.stringify(['Plan.', '', '', 'After.', '']));
  const body = await kept((text) => text.includes('After.'), 'the paragraph under the empty lines');
  expect(`the page kept with two lines of &nbsp;, got ${JSON.stringify(body)}`, body === 'Plan.\n\n&nbsp;\n\n&nbsp;\n\nAfter.\n');
  await page.screenshot({ path: `${out}/blanklines-1-typed.png` });

  // ---- reloaded: the two empty lines are there
  await page.reload();
  await writer.locator(':scope > p', { hasText: 'After.' }).waitFor();
  expect(`the two empty lines back once reloaded, got ${JSON.stringify(await lines())}`, JSON.stringify(await lines()) === JSON.stringify(['Plan.', '', '', 'After.']));
  const gap = await writer.evaluate((root) => {
    const all = [...root.querySelectorAll(':scope > p')];
    return all[3].getBoundingClientRect().top - all[0].getBoundingClientRect().bottom;
  });
  const height = await writer.locator(':scope > p').first().evaluate((one) => one.getBoundingClientRect().height);
  expect(`the empty lines taking room, got ${gap}px between for lines ${height}px high`, gap > height * 2);
  await page.screenshot({ path: `${out}/blanklines-2-reloaded.png` });

  // ---- read by whoever may not change it: the empty lines there, no `&nbsp;` shown
  const reader = await signedIn(true);
  const read = reader.locator('.topic-post .topic-doc-read');
  await read.getByText('After.').first().waitFor();
  const said = await read.evaluate((one) => one.innerText);
  expect(`no &nbsp; shown to a reader, got ${JSON.stringify(said)}`, !said.includes('&nbsp;') && said.includes('Plan.') && said.includes('After.'));
  await reader.screenshot({ path: `${out}/blanklines-3-reader.png` });
  expect('the page as Ada left it', (await bodyNow()) === body);

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failure = err;
} finally {
  await browser?.close().catch(() => {});
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failure) {
  console.error(failure);
  process.exit(1);
}
console.log(`empty lines left between paragraphs kept as &nbsp; and read back as many as there were; pictures are in ${out}`);
