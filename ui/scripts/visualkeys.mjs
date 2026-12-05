// A page's visuals and simulations stepped through and played by keys
// alone (`simframes.ts`, `simcommands.ts`, the protocol in `simproto.ts`).
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/visualkeys.mjs [out-dir]
//
// Ada's project Learn has a tutor that is the stand-in (`cli-standin`,
// answering every turn with a small page that follows the protocol), and a
// page with two visuals the tutor made, each put in the page, and a sandbox
// of the project's that follows it too. Vim is on. Signed in, and from then
// on with the pointer never used (any press, movement or wheel of it fails
// the step that needed it): `] v` goes to the play mark beside the first
// passage, whose Enter opens its visual in the drawer and Escape comes back;
// `] v` to the first visual put in the page, Space plays it and `.` steps
// it, whatever is said of it drawn in its bar; `] v` by the second mark to
// the second, Enter opens it in the drawer with the keyboard on its stage, where
// Space, 2, l and h, n and r play, speed, scrub and step it and f takes it
// full screen and back; Escape gives the keyboard back to where it came
// from; `] v` to the sandbox, played by Space, n, p, 3, 1 and r without its
// frame having the keyboard; `] v` past the last stays; `[ v` goes back;
// the palette finds the command for the one before; and Enter gives the
// sandbox's frame the keyboard, which answers Space itself. Each stop wears the
// one ring. In dark and in light, and again at a phone's width. No agent's
// real program is run.
import { execFile, spawn } from 'node:child_process';
import { access, readFile, rm, writeFile, mkdir } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { endsWithThis } from './ends.mjs';
import { browser, expect, out, ringed, signedIn, step, where } from './keysrig.mjs';
import { simPage } from './simpage.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'visualkeys-data');
const home = join(out, 'visualkeys-home');
// The word the protocol's messages are known by: the product's id, which is written once (`brand.toml`).
const ID = /^id = "(.*)"$/m.exec(await readFile(join(repo, 'brand.toml'), 'utf8'))[1];

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

const answer = join(home, 'answer.txt');
await writeFile(answer, `Here is the visual.\n\n\`\`\`html\n${simPage(ID, 'A point moves', 4, [1, 2, 4], true)}\n\`\`\`\n`);
const sandbox = join(home, 'sandbox.html');
await writeFile(sandbox, simPage(ID, 'A shop on a sale day', 3, [1, 5, 20], false));

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `visualiser=${standin} swallow says ${answer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env, maxBuffer: 1 << 24 });

const ARTICLE = [
  'A matrix moves every point of the plane at once.',
  '',
  '[Visual: a point moves](/learn/repo/visuals/linear-maps-1.html)',
  '',
  'Each column says where one of the unit steps lands.',
  '',
  '[Visual: the columns](/learn/repo/visuals/linear-maps-2.html)',
  '',
  '## How the ideas connect',
  '',
  'Rotating, stretching and shearing are each one matrix.',
  '',
  '[Simulation: a sale day](/learn/repo/sandboxes/sale.html)',
  '',
].join('\n');

let failed = null;
let shownLast = null;
const problems = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('keymap', 'vim', 'on');
  await cli('project', 'create', '--bare', 'Learn');
  await cli('agent', 'add', 'tutor', '--adapter', 'visualiser', '--project', 'learn', '--role', 'tutor', '--template', 'helper', '--yes');
  await cli('file', 'write', 'learn', 'sandboxes/sale.html', '--from', sandbox);
  const topic = JSON.parse((await cli('page', 'make', '--discussion', 'Linear maps', '--body', ARTICLE, '--project', 'learn', '--json')).stdout).id;
  await cli('page', 'visualise', topic, 'moves every point');
  await cli('page', 'visualise', topic, 'Each column says');
  const visualsNow = async () => JSON.parse((await cli('page', 'show', topic, '--json')).stdout).page?.data?.visuals ?? [];
  for (let tries = 0; ; tries++) {
    const now = (await visualsNow()).map((one) => (typeof one === 'string' ? JSON.parse(one) : one));
    if (now.length === 2 && now.every((one) => one.status === 'made')) break;
    expect(`both visuals made by the stand-in tutor, got ${JSON.stringify(now)}`, tries < 150);
    await new Promise((then) => setTimeout(then, 100));
  }

  const chrome = await browser();
  for (const [scheme, width] of [
    ['dark', 1360],
    ['light', 1360],
    ['dark', 390],
  ]) {
    const page = await signedIn(chrome, url, { scheme, width, problems });
    const look = `${scheme}${width < 600 ? '-phone' : ''}`;
    const shot = (name) => page.screenshot({ path: `${out}/visualkeys-${look}-${name}.png` });
    // Opened by its address, as a reload does: the pointer is armed again once it is drawn.
    await page.goto(`${url}/topic/${encodeURIComponent('Linear maps')}`);
    await page.evaluate(() => (window.__walking = true));
    const stops = page.locator('.view .live-among');
    await page.locator('.view .live-among[data-sim="sim"]').nth(2).waitFor();
    const said = (stop) => stops.nth(stop).locator('.sim-said');
    const saysNow = async (locator, words, what) => {
      await page.waitForFunction(([el, words]) => el?.textContent?.includes(words), [await locator.elementHandle(), words], { timeout: 10000 }).catch(async () => {
        throw new Error(`expected ${what}: “${words}”, got “${await locator.textContent()}”`);
      });
    };
    // A stop by what it is: the play mark beside a passage (`v1`), or a page drawn among the words (`frame` and its number).
    const stopOf = (nth) => (typeof nth === 'string' ? `.visual-mark[data-visual="${nth}"]` : null);
    const onStop = async (nth, what) => {
      const mark = stopOf(nth);
      const page_ = mark ? null : await stops.nth(nth).getAttribute('data-page');
      await page
        .waitForFunction(([mark, page_]) => (mark ? document.activeElement?.matches(mark) : document.activeElement?.getAttribute('data-page') === page_), [mark, page_], { timeout: 5000 })
        .catch(() => {
          throw new Error(`expected the keyboard on ${what} (${mark ?? page_})`);
        });
      ringed(await where(page), what);
    };
    shownLast = { page, look };
    const press = async (...keys) => {
      for (const key of keys) await page.keyboard.press(key);
    };

    const stageHas = async (visual, what) => {
      await page.locator(`.visual-pane[data-visual="${visual}"] .visual-stage[data-sim="sim"]`).waitFor();
      await page.waitForFunction(() => document.activeElement?.classList.contains('visual-stage'), null, { timeout: 5000 }).catch(() => {
        throw new Error(`expected the keyboard on the stage, ${what}`);
      });
      ringed(await where(page), what);
    };
    await step(page, "the page given the keyboard, ] v goes to the first passage's play mark, and Enter opens its visual", async () => {
      await press('Alt+Shift+P');
      expect('the keyboard on the page', (await where(page)).pane === 'page');
      await press(']', 'v');
      await onStop('v1', 'the play mark of the first passage');
      await press('Enter');
      await stageHas('v1', 'opened from its mark');
      await press('Escape');
      await onStop('v1', 'the play mark again, back from the drawer');
    });
    await step(page, '] v goes to the first visual put in the page; Space plays it and . steps it, what it says drawn in its bar', async () => {
      await press(']', 'v');
      await onStop(0, 'the first visual');
      await press('Space');
      await saysNow(said(0), 'Playing', 'the first visual playing');
      await press('.');
      await saysNow(said(0), 'Paused · step 2 of 4', 'the first visual a step on, paused');
      await shot('first');
    });
    await step(page, '] v goes by the second mark to the second visual, and Enter opens it in the drawer with the keyboard on its stage', async () => {
      await press(']', 'v');
      await onStop('v2', 'the play mark of the second passage');
      await press(']', 'v');
      await onStop(1, 'the second visual');
      await press('Enter');
      await stageHas('v2', 'opened from the page');
    });
    const stage = page.locator('.visual-pane .visual-stage .sim-said');
    const scrub = page.locator('.visual-pane').getByRole('slider', { name: 'How far through' });
    await step(page, 'on the stage Space, 2, l and h, n and r play, speed, scrub and step it', async () => {
      await press('Space');
      await saysNow(stage, 'Playing', 'the stage playing');
      await press('2');
      await saysNow(stage, 'speed 2×', 'the middle of its speeds');
      await press('Space');
      await saysNow(stage, 'Paused', 'paused again');
      const was = Number(await scrub.inputValue());
      await press('l', 'l');
      await page.waitForFunction(([el, was]) => Number(el.value) >= was + 99, [await scrub.elementHandle(), was], { timeout: 5000 });
      await press('h');
      await page.waitForFunction(([el, was]) => Number(el.value) < was + 99, [await scrub.elementHandle(), was], { timeout: 5000 });
      await press('n');
      await saysNow(stage, 'step 2 of 4', 'the next step of its lesson');
      await press('r');
      await saysNow(stage, 'step 1 of 4', 'from its start again');
      await shot('stage');
    });
    await step(page, 'f takes the stage full screen, and f again back', async () => {
      await press('f');
      await page.waitForFunction(() => document.fullscreenElement?.classList.contains('visual-stage'), null, { timeout: 5000 });
      await press('f');
      await page.waitForFunction(() => document.fullscreenElement === null, null, { timeout: 5000 });
    });
    await step(page, 'Escape gives the keyboard back to the visual it was opened from', async () => {
      await page.waitForFunction(() => document.activeElement?.classList.contains('visual-stage'), null, { timeout: 5000 });
      await press('Escape');
      await onStop(1, 'the second visual, back from the drawer');
    });
    await step(page, '] v goes to the sandbox, played by keys without its frame having the keyboard', async () => {
      await press(']', 'v');
      await onStop(2, 'the sandbox');
      await press('Space');
      await saysNow(said(2), 'Playing · step 1 of 3', 'the sandbox playing');
      await press('n');
      await saysNow(said(2), 'step 2 of 3', 'its next step');
      await press('p');
      await saysNow(said(2), 'step 1 of 3', 'its step before');
      await press('3');
      await saysNow(said(2), 'speed 20×', 'its fastest');
      await press('1');
      await saysNow(said(2), 'speed 1×', 'its slowest');
      await press('n', 'r');
      await saysNow(said(2), 'step 1 of 3', 'from its start again');
      await shot('sandbox');
    });
    await step(page, '] v past the last stays, and [ v goes back', async () => {
      await press(']', 'v');
      await onStop(2, 'the sandbox still, the last');
      await press('[', 'v');
      await onStop(1, 'the second visual');
      await press('[', 'v');
      await onStop('v2', 'the play mark of the second passage');
      await press(']', 'v', ']', 'v');
      await onStop(2, 'the sandbox again');
    });
    await step(page, 'the palette finds the command for the one before', async () => {
      await press('Control+Shift+P');
      const box = page.getByRole('combobox').or(page.locator('.commands input'));
      await box.first().waitFor();
      await page.keyboard.type('visual or simulation on the page before');
      await press('Enter');
      await onStop(1, 'the second visual, from the palette');
      await press(']', 'v');
      await onStop(2, 'the sandbox again');
    });
    await step(page, "Enter gives the sandbox's frame the keyboard, which answers Space itself", async () => {
      await press('Space');
      await saysNow(said(2), 'Paused', 'the sandbox paused');
      await press('Enter');
      await page.waitForFunction(() => document.activeElement?.tagName === 'IFRAME' && document.activeElement.closest('.live-among'), null, { timeout: 5000 });
      await press('Space');
      await saysNow(said(2), 'Playing', 'the sandbox playing by its own key');
    });
    await page.context().close();
  }
  await chrome.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = new Error(`${shownLast?.look ?? 'before the browser'}: ${err.message}`);
  await shownLast?.page.screenshot({ path: `${out}/visualkeys-failed.png` }).catch(() => undefined);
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
