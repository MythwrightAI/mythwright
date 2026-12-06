// Add or invite channel member, picked then filled (card 829; the owner chose option C of three): what is added first, a
// line each, then the line's form in the same dialog (`src/views/picklines.tsx`), held by what the page shows and by
// element boxes.
//
//   DAEMON=../target/debug/factory node scripts/pickfill.mjs [out-dir]
//
// Ada has Shop and its channel, and an agent program offered beside the built-in one (a stand-in the page is told of,
// with models and how much it may do unasked). The dialog opens on five lines, in order (an agent run here, one from
// outside, then under a rule a person, a bot and a council), each with its mark, title, a line under it and a chevron,
// in a dialog narrower than the form's, the keyboard on the first. Nothing in it is in the accent at either step but a
// form's primary button. The figure 3 picks a person; the way back is to the lines, the keyboard on the person again; 1
// picks an agent run here, whose form is under its title: its name first, then what runs it two to a row (Runs on and
// Model side by side, Approval mode under Runs on), its standing instructions and what it may do in the channel folded
// until opened. A name typed there is kept over going back and picking a person and the agent again. Escape closes it.
// The Agents tab's Add or invite an agent lists the two ways the same, and 1 opens the form of one run here. Dark and
// light; pictures of both steps are `pickfill-*.png`. The environment variables are those of walkthrough.mjs; several
// may run at once.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { addingDialog, linesListed, openAdding } from './adding.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { sideAtRest } from './drawer.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `pickfill-${process.pid}`;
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
  await cli('project', 'create', 'Shop');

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

  for (const scheme of ['dark', 'light']) {
    const page = await (await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme })).newPage();
    page.setDefaultTimeout(30_000);
    page.on('pageerror', (err) => problems.push(err.message));
    // An agent program beside the built-in one, with models and how much it may do unasked.
    await page.route('**/api/agents', async (route) => {
      if (route.request().method() !== 'GET') return route.continue();
      const answer = await route.fetch();
      const said = await answer.json();
      said.providers = [...(said.providers ?? []), { name: 'stand-in', title: 'Stand-in', description: '', kind: 'extension', available: true, models: 'asked', permissions: ['read', 'edit'] }];
      await route.fulfill({ response: answer, json: said });
    });
    await page.route('**/api/providers/stand-in/models', (route) =>
      route.fulfill({ json: { models: [{ id: 'default', label: 'Default (recommended)', note: 'Model 5.5 · for most things', default: true }, { id: 'quick', label: 'Quick', note: 'For quick answers', default: false }] } }),
    );
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await sideAtRest(page).waitFor();
    const channels = page.locator('.rail').getByRole('button', { name: 'Channels', exact: true });
    if ((await channels.getAttribute('aria-pressed')) !== 'true') await channels.click();
    await unfoldChannels(page);
    await page.locator('.nav').getByText('shop', { exact: true }).click();
    await page.locator('.channel .view-head h1', { hasText: 'shop' }).waitFor();

    /** What of the dialog is in the accent, but a primary button, said. */
    const accented = () =>
      page.evaluate(() => {
        const probe = document.createElement('span');
        probe.style.color = 'var(--accent)';
        document.body.append(probe);
        const accent = getComputedStyle(probe).color;
        probe.style.color = 'var(--accent-soft)';
        const soft = getComputedStyle(probe).color;
        probe.remove();
        const modal = document.querySelector('.scrim > .modal');
        const found = [];
        for (const one of [modal, ...modal.querySelectorAll('*')]) {
          if (one.closest('button.primary') || one.closest('[hidden]')) continue;
          const style = getComputedStyle(one);
          for (const [what, colour] of [['ground', style.backgroundColor], ['border', style.borderTopWidth !== '0px' ? style.borderTopColor : ''], ['colour', style.color]]) {
            if (colour === accent || colour === soft) found.push(`${one.tagName.toLowerCase()}.${one.className} ${what}`);
          }
        }
        return found;
      });

    // ---- the first step: what is added, a line each ----------------------------------------------
    const dialog = await openAdding(page);
    const lines = await linesListed(dialog);
    expect(`five lines in order, got ${lines}`, lines.join() === 'An agent run here,An agent from outside,A person,A bot,A council');
    const step1 = await dialog.evaluate((modal) => {
      const box = modal.getBoundingClientRect();
      const all = [...modal.querySelectorAll('.pick-line')].map((one) => {
        const at = one.getBoundingClientRect();
        // Each part whole inside its line, and the line inside the dialog: nothing of what is said under the title cut off.
        const inside = ['.pick-mark', '.pick-words strong', '.pick-words .muted', '.pick-go'].map((part) => {
          const one2 = one.querySelector(part);
          if (!one2) return false;
          const b = one2.getBoundingClientRect();
          return b.left >= at.left - 0.5 && b.right <= at.right + 0.5 && one2.scrollWidth <= one2.clientWidth + 1;
        });
        const within = at.left >= modal.getBoundingClientRect().left - 0.5 && at.right <= modal.getBoundingClientRect().right + 0.5;
        return { key: one.dataset.line, left: at.left, right: at.right, top: at.top, bottom: at.bottom, apart: one.classList.contains('apart'), parts: [...inside, within] };
      });
      return { width: box.width, lines: all, focused: document.activeElement?.dataset.line ?? null };
    });
    expect(`a narrow dialog at the first step, got ${step1.width}`, step1.width <= 430);
    expect(`each line its mark, title, line under it and chevron, whole and inside the dialog, got ${JSON.stringify(step1.lines)}`, step1.lines.every((one) => one.parts.every(Boolean)));
    expect('each line as wide as the others, one under the next', step1.lines.every((one, at) => at === 0 || (Math.abs(one.left - step1.lines[0].left) < 0.5 && Math.abs(one.right - step1.lines[0].right) < 0.5 && one.top >= step1.lines[at - 1].bottom - 0.5)));
    expect(`a rule over the person alone, got ${step1.lines.map((one) => one.apart)}`, step1.lines.map((one) => one.apart).join() === 'false,false,true,false,false');
    expect(`the keyboard on the first line, got ${step1.focused}`, step1.focused === 'runs');
    const first = await accented();
    expect(`nothing in the accent at the first step (${scheme}), got ${first.join('; ')}`, first.length === 0);
    await page.screenshot({ path: `${out}/pickfill-1-what-${scheme}.png` });

    // ---- a figure picks; the way back is to the lines -------------------------------------------
    await page.keyboard.press('3');
    await dialog.locator('form.add-person').waitFor();
    await dialog.getByRole('heading', { name: 'A person' }).waitFor();
    await dialog.getByRole('button', { name: 'Back to what to add' }).click();
    await dialog.locator('.pick-lines').waitFor();
    await page.waitForFunction(() => document.activeElement?.dataset?.line === 'person');
    await page.keyboard.press('1');
    const form = dialog.locator('.fill-form:not([hidden]) form.add-agent');
    await form.waitFor();
    await dialog.getByRole('heading', { name: 'An agent run here' }).waitFor();
    await form.getByLabel('Runs on').selectOption('stand-in');
    await page.waitForFunction(() => [...document.querySelectorAll('.modal .program-pair select')].some((one) => [...one.options].some((option) => option.textContent === 'Quick')));
    const step2 = await dialog.evaluate((modal) => {
      const box = modal.getBoundingClientRect();
      const shown = modal.querySelector('.fill-form:not([hidden]) form.add-agent');
      const labelOf = (words) => [...shown.querySelectorAll('label')].find((one) => one.firstChild?.textContent?.trim().startsWith(words));
      const at = (one) => (one ? (({ left, top, right, bottom }) => ({ left, top, right, bottom }))(one.getBoundingClientRect()) : null);
      const fields = [...shown.querySelectorAll('input, select, textarea')].filter((one) => one.offsetParent !== null);
      const folded = [...shown.querySelectorAll('details.add-folded')].map((one) => ({ said: one.querySelector('summary').textContent, open: one.open }));
      return { width: box.width, name: at(labelOf('Name') ?? shown.querySelector('label')), first: fields[0]?.getAttribute('aria-label') ?? fields[0]?.closest('label')?.firstChild?.textContent?.trim(), runs: at(labelOf('Runs on')), model: at(labelOf('Model')), may: at(labelOf('Approval mode')), folded };
    });
    expect(`a wider dialog for the form, got ${step2.width}`, step2.width > step1.width);
    expect(`its name first, got ${step2.first}`, /Name/.test(step2.first ?? ''));
    expect(`Runs on and Model side by side, got ${JSON.stringify(step2)}`, step2.runs && step2.model && Math.abs(step2.runs.top - step2.model.top) < 1 && step2.model.left >= step2.runs.right - 0.5);
    expect(`Approval mode under Runs on, got ${JSON.stringify(step2)}`, step2.may && Math.abs(step2.may.left - step2.runs.left) < 1 && step2.may.top >= step2.runs.bottom - 0.5);
    expect(`its name over what runs it, got ${JSON.stringify(step2)}`, step2.name && step2.name.bottom <= step2.runs.top + 0.5);
    expect(`standing instructions and what it may do in the channel folded, got ${JSON.stringify(step2.folded)}`, step2.folded.map((one) => `${one.said}:${one.open}`).join() === 'Standing instructions:false,What it may do in the channel:false');
    const second = await accented();
    expect(`nothing in the accent at the second step but its primary button (${scheme}), got ${second.join('; ')}`, second.length === 0);
    await page.screenshot({ path: `${out}/pickfill-2-agent-${scheme}.png` });

    // ---- what was typed is kept over going back and picking another ------------------------------
    await form.getByLabel('Name', { exact: true }).fill('Mason');
    await page.keyboard.press('Escape');
    await page.locator('.agents-offered').waitFor({ state: 'detached' });
    await dialog.getByRole('button', { name: 'Back to what to add' }).click();
    await page.keyboard.press('3');
    await dialog.locator('.fill-form:not([hidden]) form.add-person').waitFor();
    await dialog.getByRole('button', { name: 'Back to what to add' }).click();
    await page.keyboard.press('1');
    await form.waitFor();
    expect('the name typed kept', (await form.getByLabel('Name', { exact: true }).inputValue()) === 'Mason');
    await page.keyboard.press('Escape');
    await addingDialog(page).waitFor({ state: 'detached' }).catch(async () => {
      await page.keyboard.press('Escape');
      await addingDialog(page).waitFor({ state: 'detached' });
    });

    // ---- the Agents tab's Add or invite an agent, the same -----------------------------------------
    await page.locator('.rail').getByRole('button', { name: 'Resources', exact: true }).click();
    await page.locator('.nav').getByText('Members', { exact: true }).click();
    await page.getByRole('tab', { name: /^Agents/ }).click();
    await page.getByRole('button', { name: 'Add or invite an agent', exact: true }).click();
    const agents = page.getByRole('dialog');
    expect(`the two ways listed, got ${await linesListed(agents)}`, (await linesListed(agents)).join() === 'An agent run here,An agent from outside');
    await page.keyboard.press('1');
    await agents.locator('form.add-agent').waitFor();
    await agents.getByRole('heading', { name: 'An agent run here' }).waitFor();
    const third = await accented();
    expect(`nothing in the accent on the Agents tab's dialog but its primary button (${scheme}), got ${third.join('; ')}`, third.length === 0);
    await page.keyboard.press('Escape');
    await agents.waitFor({ state: 'detached' });
    await page.context().close();
  }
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
console.log(`Add or invite channel member picks then fills: a line each, its form under its title, what was typed kept; pictures are in ${out}`);
