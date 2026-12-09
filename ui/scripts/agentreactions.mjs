// An agent's own reactions on what it was asked (card 1177): in place of a
// line saying it is on it, the agent's 👍 as it takes a message and its ⏳
// while it is at work, taken off when it has answered, live, with nothing
// reloaded.
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/agentreactions.mjs [out-dir]
//
// Ada's project (Shop) has one stand-in agent, `maker` (`cli-standin`); no
// agent's real program is started. It answers only when this check lets it
// go (it waits at an address the check listens at). Ada asks it in the
// shop's channel with the channel open: under her message come maker's 👍
// and ⏳, and no line saying maker is on it (picture 1, the before of the
// card's spec being that line). Let go, maker's answer comes and the ⏳
// goes, the 👍 staying (picture 2). The environment variables are those of
// walkthrough.mjs (`SCHEME`, `LOOK` among them).
import { access, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { execFile, spawn } from 'node:child_process';
import { createServer } from 'node:net';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'agentreactions-data');
const home = join(out, 'agentreactions-home');
const looked = `${process.env.LOOK ? '-looked' : ''}${process.env.SCHEME === 'light' ? '-light' : ''}`;

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const answer = join(home, 'answer.txt');
await writeFile(answer, 'Twelve mugs, glazed.\n');

// Where maker waits to be let go: each of its turns connects, says who it is, and waits for a line.
const waiting = [];
const holder = createServer((socket) => waiting.push(socket));
await new Promise((up) => holder.listen(0, '127.0.0.1', up));
const at = `127.0.0.1:${holder.address().port}`;
const letGo = () => {
  for (const socket of waiting.splice(0)) socket.end('go\n');
};

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `slowpoke=${standin} swallow held ${at} maker says ${answer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('channel', 'create', 'shop', '--project', 'shop');
  await cli('api', 'POST', '/api/agents', '--body', JSON.stringify({ name: 'maker', adapter: 'slowpoke', project: 'shop', channel: 'shop' }));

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
  const until = async (what, got, wanted) => {
    const ends = Date.now() + 20_000;
    let now = await got();
    while (now !== wanted && Date.now() < ends) {
      await new Promise((later) => setTimeout(later, 50));
      now = await got();
    }
    expect(`${what} to be "${wanted}", got "${now}"`, now === wanted);
  };
  const message = (one, words) => one.locator('.split > .messages > .message', { hasText: words });
  /** Each reaction under `where` as `<emoji> <count>`, in the order they are drawn. */
  const chips = (where) =>
    where.locator('.reaction').evaluateAll((all) => all.map((one) => `${one.querySelector('.reaction-emoji').textContent} ${one.querySelector('.reaction-count').textContent}`).join(' '));

  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const ada = await context.newPage();
  shownLast = ada;
  ada.setDefaultTimeout(20_000);
  ada.on('pageerror', (err) => problems.push(err.message));
  await ada.goto(url);
  await ada.getByLabel('Email').fill('ada@example.com');
  await ada.getByLabel('Password').fill('correct horse');
  await ada.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await ada.locator('.rail').waitFor();
  const rail = ada.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
  if ((await rail.getAttribute('aria-pressed')) !== 'true') await rail.click();
  await unfoldChannels(ada);
  await ada
    .getByRole('navigation', { name: 'Channels' })
    .locator('.grouped-channel', { has: ada.locator('.nav-item .truncate', { hasText: /^shop$/ }) })
    .locator('.nav-item')
    .first()
    .click();

  // ── Asked with the channel open: maker's 👍 and ⏳, and no line saying it is on it ──
  const box = ada.getByRole('textbox', { name: 'Message' });
  await box.fill('@maker how many mugs are glazed?');
  await box.press('Enter');
  const asked = message(ada, 'how many mugs are glazed?');
  await asked.waitFor();
  await until("maker's 👍 and ⏳ under Ada's message", async () => (await chips(asked)).split(' ').filter((_, at) => at % 2 === 0).sort().join(' '), ['👍', '⏳'].sort().join(' '));
  const label = await asked.locator('.reaction', { has: ada.locator('.reaction-emoji', { hasText: '⏳' }) }).getAttribute('aria-label');
  expect(`the ⏳ said to be maker's, got "${label}"`, label?.includes('maker'));
  expect('no line saying maker is on it', (await ada.getByText('maker is on it').count()) === 0);
  await ada.screenshot({ path: `${out}/agentreactions-1-at-work${looked}.png` });

  // ── Let go: its answer, and the ⏳ gone, the 👍 kept ──
  letGo();
  await message(ada, 'Twelve mugs, glazed.').waitFor({ timeout: 60_000 });
  await until("only maker's 👍 under Ada's message once it has answered", () => chips(asked), '👍 1');
  await ada.screenshot({ path: `${out}/agentreactions-2-answered${looked}.png` });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/agentreactions-failed${looked}.png` }).catch(() => undefined);
} finally {
  letGo();
  holder.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
