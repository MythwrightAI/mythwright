// The project's designer (D6, `std/design`): asked from the canvas for
// screens and for a change to what is selected, its frames marked as being
// made, and its work reviewed on a card and accepted.
//
//   DAEMON=../target/debug/factory STANDIN=../target/debug/cli-standin node scripts/designagent.mjs [out-dir]
//
// Ada owns the factory and a project (Shop) with the design library that
// ships, whose designer is the stand-in (`cli-standin`): each turn it reads
// what it is asked, waits until the check lets it go (`held`), and answers
// with what the check last wrote for it. From the palette, Ask the designer
// asks for a welcome screen: a frame of its own says who is making it while
// the turn is held; the card in review draws the new screen; Accept puts it
// on the canvas. With the sign-in heading selected, Change selection with
// the designer (Alt+Shift+C) asks for new words: the sign-in frame is marked
// as being made; the card draws the screen before and after with the heading
// outlined; Accept redraws the frame with the heading still selected. An
// answer naming a token there is not is refused, the sentence shown on the
// canvas while the designer is asked again, and on the card once it has
// failed. Then light at 390 px: asked from the command line, the card's
// before and after side by side, rejected with nothing written. No agent's
// real program is run.
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// the project's designer (`docs/working/design.md`, *Agents*), the stand-in (`cli-standin`) as the designer,
// each turn held until the check lets it go and answered with what the check last wrote: Ask the designer run
// from the palette, a frame of its own saying who is making it and where it stands while the turn is held;
// the card in review drawing the new screen, saying the canvas places it, and Accept putting it on the
// canvas. The sign-in heading selected, Alt+Shift+C changing it by request: the sign-in frame marked while it
// is made, the card drawing the screen before and after with the heading outlined and nothing else, Accept
// redrawing the frame with the heading still selected; Changes on the card draws the screen's file line by
// line, the heading's new words a line put in, inside its box, and Side by side the pictures again (card
// 1281), on a desk and on the phone. An answer naming a token there is not refused, the sentence on the
// canvas while the designer is asked again, and on the card once it has failed after three turns, nothing
// written. Dark at 1440 wide, then light at 390, nothing wider than the phone and nothing crowded. Needs
// `STANDIN` (`cargo test -p cli --no-run` builds it). The designer's cards are a pill in the canvas's bar
// (card 811): Designing while one is made, to review, Not made, its panel opening each card by Open card, a
// refusal it failed over alone in red, and the panel wholly in a phone.
import { execFile, spawn } from 'node:child_process';
import { access, mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:net';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const standin = resolve(process.env.STANDIN ?? '../target/debug/cli-standin');
const repo = resolve('..');
const data = join(out, 'designagent-data');
const home = join(out, 'designagent-home');

await access(standin).catch(() => {
  throw new Error(`there is no stand-in at ${standin}: build it with \`cargo test -p cli --no-run\`, or say where it is in STANDIN`);
});
await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });

// Where each turn of the stand-in waits to be let go, and what it answers.
const waiting = [];
const server = createServer((socket) => waiting.push(socket));
await new Promise((ready) => server.listen(0, '127.0.0.1', ready));
const holds = join(home, 'held.txt');
await writeFile(holds, `127.0.0.1:${server.address().port}`);
const answer = join(home, 'answer.txt');
const answers = (said, files) => writeFile(answer, `${said}\n\n${files.map(([path, value]) => `\`\`\`json ${path}\n${JSON.stringify(value)}\n\`\`\``).join('\n\n')}\n`);

const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(
  binary,
  ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin', '--walls', 'off', '--command', `drawer=${standin} read held ${holds} designer says ${answer}`],
  { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] },
);
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const record = async (id) => JSON.parse((await cli('record', 'show', id, '--json')).stdout).data;
const fileNow = async (path) => (await cli('file', 'read', 'shop', path)).stdout;

const WELCOME = {
  name: 'welcome', title: 'Welcome', device: 'phone',
  root: { id: 'root', kind: 'frame', style: { display: 'flex', 'flex-direction': 'column', gap: '{space.4}', padding: '{space.7} {space.5}', background: '{color.surface}', color: '{color.text}', 'min-height': '100%' }, children: [
    { id: 'hello', kind: 'text', name: 'Hello', props: { tag: 'h1', text: 'Welcome, Ada' }, style: { typography: '{type.heading}' } },
    { id: 'orders', kind: 'instance', name: 'Orders', props: { component: 'button', props: { label: 'See your orders' } } },
  ] },
};
const BROKEN = { name: 'broken', title: 'Broken', device: 'phone', root: { id: 'root', kind: 'frame', style: { background: '{color.nope}' } } };

let failed = null;
let shownLast = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  await cli('design', 'init', 'shop');
  await cli('agent', 'add', 'designer', '--adapter', 'drawer', '--project', 'shop', '--role', 'designer', '--template', 'helper', '--yes');
  const canvasBefore = JSON.parse(await fileNow('design/canvas.json'));
  const signIn = JSON.parse(await fileNow('design/screens/sign-in.json'));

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
  const shown = async (locator, what, timeout = 15000) => {
    await locator.first().waitFor({ timeout }).catch(() => {
      throw new Error(`expected ${what}`);
    });
  };
  const until = async (what, ok) => {
    for (let tries = 0; tries < 150; tries++) {
      if (await ok()) return;
      await new Promise((then) => setTimeout(then, 100));
    }
    throw new Error(`expected ${what}`);
  };
  /** Lets the turn the stand-in is waiting in go, once it is waiting. */
  const letGo = async (what) => {
    await until(`the designer's turn ${what}`, async () => waiting.length > 0);
    const socket = waiting.shift();
    socket.end('go\n');
  };

  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: 'dark' });
  const page = await context.newPage();
  shownLast = page;
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor({ state: 'attached' });
  await page.goto(`${url}/shop/design`);
  await page.getByRole('heading', { name: 'Shop design', level: 1 }).waitFor();
  await page.locator('iframe[title="Sign in frame"]').waitFor();
  // The designer's cards are a pill in the canvas's bar, opening a small panel of them (card 811).
  const strip = page.locator('.design-asks .canvas-asks');
  const cardsShown = async (on) => {
    if (!(await on.locator('.design-asks').isVisible().catch(() => false))) await on.locator('.design-asks-pill').click();
  };
  /**
   * Changes in the designer's card: the screen's file line by line as a code review draws a change (card 1281), what was
   * put in saying `words`, inside its box and the window; and Side by side the pictures again.
   */
  const reviewedAsLines = async (on, where, words, picture) => {
    const review = on.locator('.design-review[data-status="review"]');
    await review.locator('.diff-view').getByRole('tab', { name: 'Changes', exact: true }).click();
    const lines = review.locator('[data-file="design/screens/sign-in.json"] .line-diff');
    await shown(lines, `the designer's change drawn line by line ${where}`);
    const drawn = await lines.evaluate((one) => {
      const box = one.getBoundingClientRect();
      const all = [...one.querySelectorAll('.line-diff-line')];
      return {
        added: all.filter((line) => line.dataset.kind === 'added').map((line) => line.textContent),
        removed: all.filter((line) => line.dataset.kind === 'removed').length,
        outside: all.filter((line) => line.getBoundingClientRect().right > box.right + 0.5).length,
        within: one.scrollWidth - one.clientWidth,
        right: box.right,
        window: window.innerWidth,
      };
    });
    expect(`${where}, what the designer put in drawn as lines put in, inside the box, got ${JSON.stringify(drawn)}`, drawn.added.some((line) => line.includes(words)) && drawn.outside === 0 && drawn.within <= 0 && drawn.right <= drawn.window + 0.5);
    if (picture) await on.screenshot({ path: `${out}/${picture}` });
    await review.locator('.diff-view').getByRole('tab', { name: 'Side by side', exact: true }).click();
    await shown(review.locator('[data-file="design/screens/sign-in.json"] [data-side="after"] iframe'), `the pictures again ${where}`);
  };
  const drawer = page.locator('.design-review');

  // ── From the palette: Ask the designer, and a frame of its own while it is made ──
  await page.locator('[data-frame="sign-in"] [data-frame-label]').click();
  await page.keyboard.press('Control+Shift+P');
  const palette = page.locator('.commands-dialog');
  await palette.waitFor();
  await page.keyboard.type('Ask the designer');
  await until('Ask the designer first in the palette', async () => (await palette.locator('.command-line[aria-selected="true"]').getAttribute('data-command').catch(() => null)) === 'design.ask');
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Ask the designer' });
  await shown(dialog, 'the dialog to ask the designer');
  await dialog.getByRole('textbox', { name: 'What to make' }).fill('A welcome screen after signing in');
  await answers('Here is a welcome screen.', [['design/screens/welcome.json', WELCOME], ['design/canvas.json', { pages: [{ ...canvasBefore.pages[0], frames: [...canvasBefore.pages[0].frames, { screen: 'welcome', x: 480, y: 0 }] }] }]]);
  await dialog.getByRole('button', { name: 'Ask', exact: true }).click();
  const making = page.locator('.canvas-making-new');
  await shown(making, 'a frame of its own for the screens being made');
  await until('the designer asked, its turn waiting', async () => waiting.length > 0);
  await until('who is making it and where it stands', async () => /designer is making it: Asking the designer/.test(await making.first().innerText()));
  await page.screenshot({ path: `${out}/designagent-01-making.png` });
  await letGo('for the welcome screen');

  // ── The card in review: the new screen drawn; Accept puts it on the canvas ──
  const welcomeCard = strip.locator('li[data-status="review"]', { hasText: 'A welcome screen after signing in' });
  await shown(page.locator('.design-asks-pill', { hasText: '1 to review' }), 'the pill saying a card waits for review', 30000);
  await cardsShown(page);
  await shown(welcomeCard, 'the card in review in the bar', 30000);
  expect('the frame being made gone once it is made', (await making.count()) === 0);
  await welcomeCard.getByRole('button', { name: 'Open card: A welcome screen after signing in', exact: true }).click();
  await shown(drawer.locator('[data-status="review"]').or(page.locator('.design-review[data-status="review"]')), 'the card open in the drawer, in review');
  await shown(drawer.locator('[data-file="design/screens/welcome.json"] [data-side="after"] iframe'), 'the new screen drawn after');
  await page.waitForFunction(() => document.querySelector('[data-file="design/screens/welcome.json"] [data-side="after"] iframe')?.contentDocument?.querySelector('[data-node="hello"]'));
  expect('the screen said to be new', (await drawer.locator('[data-file="design/screens/welcome.json"] .design-file-head').innerText()).includes('new'));
  expect('the canvas said to place it', (await drawer.locator('[data-file="design/canvas.json"]').innerText()).includes('places welcome'));
  expect('what the designer said', (await drawer.locator('.design-said').innerText()).includes('Here is a welcome screen.'));
  await page.screenshot({ path: `${out}/designagent-02-review-new.png` });
  await drawer.getByRole('button', { name: 'Accept', exact: true }).click();
  await shown(page.locator('.design-review[data-status="accepted"]'), 'the card accepted', 30000);
  await shown(page.locator('iframe[title="Welcome frame"]'), 'the welcome screen on the canvas');
  await page.keyboard.press('Escape');

  // ── Change selection with the designer: the frame marked, before and after, Accept keeps the selection ──
  await page.locator('.canvas-layers button', { hasText: 'Heading' }).first().click();
  await shown(page.locator('.edit-selected[data-selected-node="heading"]'), 'the heading selected');
  await page.getByRole('application', { name: 'Canvas' }).focus();
  await page.keyboard.press('Alt+Shift+C');
  const changing = page.getByRole('dialog', { name: 'Change selection with the designer' });
  await shown(changing, 'the dialog to change the selection');
  const warmer = structuredClone(signIn);
  warmer.root.children[0].children[0].props.text = 'Welcome back';
  await answers('Warmer words for the heading.', [['design/screens/sign-in.json', warmer]]);
  await changing.getByRole('textbox', { name: 'What to change' }).fill('Say welcome back');
  await changing.getByRole('button', { name: 'Ask', exact: true }).click();
  const marked = page.locator('.canvas-making[data-making="sign-in"]');
  await shown(marked, 'the sign-in frame marked as being made');
  await until('the designer asked for the change', async () => waiting.length > 0);
  await page.screenshot({ path: `${out}/designagent-03-changing.png` });
  await letGo('for the change');
  const changeCard = strip.locator('li[data-status="review"]', { hasText: 'Say welcome back' });
  await shown(page.locator('.design-asks-pill', { hasText: 'to review' }), 'the pill saying the change waits for review', 30000);
  await cardsShown(page);
  await shown(changeCard, 'the change in review', 30000);
  await changeCard.getByRole('button', { name: 'Open card: Say welcome back', exact: true }).click();
  const sides = page.locator('.design-review[data-status="review"] [data-file="design/screens/sign-in.json"]');
  await shown(sides.locator('[data-side="before"] iframe'), 'the screen before');
  await shown(sides.locator('[data-side="after"] iframe'), 'the screen after');
  const outline = await page.waitForFunction(() => {
    const doc = document.querySelector('.design-review [data-file="design/screens/sign-in.json"] [data-side="after"] iframe')?.contentDocument;
    const heading = doc?.querySelector('[data-node="heading"]');
    return heading && doc.defaultView.getComputedStyle(heading).outlineStyle === 'solid' && heading.textContent.includes('Welcome back') ? heading.textContent : null;
  });
  expect('the heading outlined after, with its new words', (await outline.jsonValue()).includes('Welcome back'));
  const lead = await page.evaluate(() => {
    const doc = document.querySelector('.design-review [data-file="design/screens/sign-in.json"] [data-side="after"] iframe').contentDocument;
    return doc.defaultView.getComputedStyle(doc.querySelector('[data-node="lead"]')).outlineStyle;
  });
  expect(`what was not changed not outlined, got ${lead}`, lead === 'none');
  await page.screenshot({ path: `${out}/designagent-04-review-change.png` });
  await reviewedAsLines(page, 'on a desk', 'Welcome back');
  await page.locator('.design-review').getByRole('button', { name: 'Accept', exact: true }).click();
  await shown(page.locator('.design-review[data-status="accepted"]'), 'the change accepted', 30000);
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => document.querySelector('iframe[title="Sign in frame"]')?.contentDocument?.querySelector('[data-node="heading"]')?.textContent.includes('Welcome back'));
  await shown(page.locator('.edit-selected[data-selected-node="heading"]'), 'the heading still selected once the canvas is drawn again');
  expect('the file landed', JSON.parse(await fileNow('design/screens/sign-in.json')).root.children[0].children[0].props.text === 'Welcome back');
  await page.screenshot({ path: `${out}/designagent-05-landed.png` });

  // ── A refusal: the sentence on the canvas as it is asked again, and on the card once it fails ──
  // With the heading still selected, Ask designer asks which: something new, or a change to what is selected.
  await page.locator('.design-bar').getByRole('button', { name: 'Ask the designer…', exact: true }).click();
  await page.getByRole('menuitem', { name: /^Something new/ }).click();
  const again = page.getByRole('dialog', { name: 'Ask the designer' });
  await shown(again, 'the dialog from the button');
  await answers('Here.', [['design/screens/broken.json', BROKEN]]);
  await again.getByRole('textbox', { name: 'What to make' }).fill('A broken screen');
  await again.getByRole('button', { name: 'Ask', exact: true }).click();
  await letGo('for the broken screen');
  const refusing = strip.locator('li', { hasText: 'A broken screen' });
  await shown(page.locator('.design-asks-pill[data-making="true"]'), 'the pill saying the designer is at work');
  await cardsShown(page);
  await until('the refusal said on the canvas as the designer is asked again', async () => /was refused/.test(await refusing.innerText().catch(() => '')) && /color\.nope/.test(await refusing.innerText().catch(() => '')));
  await page.screenshot({ path: `${out}/designagent-06-refused.png` });
  await letGo('asked again');
  await letGo('asked a third time');
  const failedCard = strip.locator('li[data-status="failed"]', { hasText: 'A broken screen' });
  await shown(page.locator('.design-asks-pill', { hasText: 'Not made' }), 'the pill saying the card was not made', 30000);
  await cardsShown(page);
  await shown(failedCard, 'the card failed', 30000);
  expect('a refusal it failed over said in red, and only then', (await failedCard.locator('.design-why').count()) === 1);
  await failedCard.getByRole('button', { name: 'Open card: A broken screen', exact: true }).click();
  const why = page.locator('.design-review[data-status="failed"] .design-why');
  await shown(why, 'why it failed on the card');
  expect(`the sentence that refused it, got ${await why.innerText()}`, /design\/screens\/broken\.json.*refused.*color\.nope/s.test(await why.innerText()));
  expect('nothing of it written', !(await cli('project', 'tree', 'shop')).stdout.includes('broken.json'));
  const card = await record('shop-designs-3');
  expect(`three turns, got ${card.turns}`, card.turns === 3);
  await page.screenshot({ path: `${out}/designagent-07-failed.png` });

  // ── Light, at a phone's width: asked from the command line, the card's before and after side by side, and the canvas, fit ──
  const phoneContext = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, colorScheme: 'light' });
  const phone = await phoneContext.newPage();
  shownLast = phone;
  phone.on('pageerror', (err) => problems.push(err.message));
  await phone.goto(url);
  await phone.getByLabel('Email').fill('ada@example.com');
  await phone.getByLabel('Password').fill('correct horse');
  await phone.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await phone.locator('.rail').waitFor({ state: 'attached' });
  await phone.goto(`${url}/shop/design`);
  await phone.locator('iframe[title="Sign in frame"]').waitFor();
  const line = structuredClone(warmer);
  line.root.children[0].children[1].props.text = 'Your orders are waiting.';
  await answers('A warmer line.', [['design/screens/sign-in.json', line]]);
  const asked = cli('design', 'ask', 'shop', 'A warmer line under the heading', '--select', 'design/screens/sign-in.json#lead');
  await letGo('asked from the command line');
  expect(`the command line saying it waits for review, got ${(await asked).stdout}`, (await asked).stdout.includes('shop-designs-4 is waiting for review'));
  const phoneCard = phone.locator('.design-asks .canvas-asks li[data-status="review"]', { hasText: 'A warmer line under the heading' });
  await shown(phone.locator('.design-asks-pill', { hasText: 'to review' }), "the pill at a phone's width", 30000);
  for (const at of [0, 400]) {
    await phone.locator('.design-page .design-scroll').evaluate((body, at) => body.scrollTo(0, at), at);
    const wrong = await pageCrowded(phone, '.design-page');
    expect(`nothing crowded at 390 wide, scrolled ${at} (${wrong.join('; ')})`, wrong.length === 0);
  }
  await phone.locator('.design-page .design-scroll').evaluate((body) => body.scrollTo(0, 0));
  await phone.screenshot({ path: `${out}/designagent-08-phone-light.png` });
  await cardsShown(phone);
  await shown(phoneCard, "the card in review at a phone's width");
  const panel = await phone.locator('.design-asks').boundingBox();
  expect(`the designer's cards wholly in the phone, got ${JSON.stringify(panel)}`, panel.x >= 0 && panel.x + panel.width <= 390);
  await phoneCard.getByRole('button', { name: 'Open card: A warmer line under the heading', exact: true }).click();
  const phoneSides = phone.locator('.design-review[data-status="review"] [data-file="design/screens/sign-in.json"]');
  await shown(phoneSides.locator('[data-side="after"] iframe'), 'the screen after at a phone\'s width');
  // Measured once the drawer has come in, as it slides.
  await phone.waitForFunction(() => document.querySelector('.drawer')?.getAnimations({ subtree: true }).every((one) => one.playState !== 'running'));
  const [before, after] = await Promise.all(['before', 'after'].map((side) => phoneSides.locator(`[data-side="${side}"] .design-side-frame`).boundingBox()));
  expect(`before and after side by side inside the phone, got ${JSON.stringify([before, after])}`, Math.abs(before.y - after.y) < 2 && before.x + before.width <= after.x && after.x + after.width <= 390);
  const wide = await phone.evaluate(() => document.scrollingElement.scrollWidth);
  expect(`nothing wider than the phone, got ${wide}`, wide <= 390);
  await phone.screenshot({ path: `${out}/designagent-09-review-phone-light.png` });
  await reviewedAsLines(phone, "at a phone's width", 'Your orders are waiting.', 'designagent-09-review-phone-changes.png');
  await phone.locator('.design-review').getByRole('button', { name: 'Reject', exact: true }).click();
  await shown(phone.locator('.design-review[data-status="rejected"]'), 'the card rejected');
  expect('nothing of it written', !(await fileNow('design/screens/sign-in.json')).includes('Your orders are waiting.'));

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  await shownLast?.screenshot({ path: `${out}/designagent-failed.png` }).catch(() => undefined);
} finally {
  for (const socket of waiting) socket.destroy();
  server.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
