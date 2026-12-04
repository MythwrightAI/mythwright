// No two headings of the Channels panel read the same, and a project's new
// channel goes where its other channels are kept (card 769).
//
//   DAEMON=../target/debug/factory node scripts/samename.mjs [out-dir]
//
// A project Orchard has two channels, under its own heading. A group of
// one's own is refused the project's name, whatever its capitals, in the
// dialog, which stays with the sentence inside it; called Work it is made,
// and both channels go in it. The project's next channel, made from the
// command line, is drawn in Work beside them on the page already open, as
// the daemon put it there, and the project's heading is gone, since it has
// nothing in no group. Taken out of the group, the channel is under the
// project's heading again. A second project named as the group, work, has
// no heading of its own: its channel is in Work, after the group's own, and
// the panel never draws two headings that read the same.
//
// And from both sides of what is private: a project Vault has one channel,
// private. To Ada, who is in it, the project heads it and its name is
// refused to a group. Nell is not: her panel is the same to the letter as
// before it was made, its search finds nothing of it, and a group she calls
// Vault is made as any is. Let in, she has both, her group as she named it
// and the project's beside it with the lock, read out as private; and no
// longer in it, her panel is what it was. The environment variables are
// those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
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
const repo = resolve('..');
const data = join(out, 'samename-data');
const home = join(out, 'samename-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config') };
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
const hers = join(out, 'samename-nell');
await rm(hers, { recursive: true, force: true });
await mkdir(hers, { recursive: true });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: { ...process.env, HOME: hers, XDG_CONFIG_HOME: join(hers, 'config') } });

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Orchard');
  await cli('channel', 'create', 'orchard', '--project', 'orchard');
  await cli('channel', 'create', 'project-updates', '--project', 'orchard');
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const problems = [];
  page.on('pageerror', (err) => problems.push(err.message));
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  await page.goto(url);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const panel = page.getByRole('navigation', { name: 'Channels' });
  await panel.waitFor();

  // What the list says, from the top: the channels in no group, each project's heading with what is under it, then
  // each group with what is under it.
  const listedIn = (nav) =>
    nav.evaluate((nav) => {
      const name = (row) => row.querySelector('.nav-item .truncate')?.textContent;
      const parts = [];
      const loose = nav.querySelector('.grouped-loose');
      const own = [...(loose?.querySelectorAll(':scope > .grouped-channel') ?? [])].map(name);
      if (own.length) parts.push(own.join(' '));
      for (const branch of loose?.querySelectorAll(':scope > .spaced') ?? []) {
        parts.push(`${branch.querySelector('.space-name .truncate').textContent}[${[...branch.querySelectorAll(':scope > .tree > .grouped-channel')].map(name).join(' ')}]`);
      }
      for (const group of nav.querySelectorAll('.grouped')) {
        parts.push(`${group.querySelector('.group-name .truncate').textContent}[${[...group.querySelectorAll(':scope > .tree > .grouped-channel')].map(name).join(' ')}]`);
      }
      return parts.join(' | ');
    });
  const listed = () => listedIn(panel);
  // Every heading the panel draws, as it reads, whatever its capitals.
  const headings = () => panel.locator('.space-name .truncate, .group-name .truncate').evaluateAll((all) => all.map((one) => one.textContent.trim().toLowerCase()));
  const noTwoAlike = async (where) => {
    const all = await headings();
    expect(`no two headings to read the same ${where}, got ${all.join(', ')}`, new Set(all).size === all.length);
  };
  // Waits for the list to say `want`, as the page follows what the daemon says.
  const until = async (want, what, nav = panel) => {
    for (let tries = 0; ; tries++) {
      const now = await listedIn(nav);
      if (now === want) return;
      expect(`${what}: the list to say "${want}", and it says "${now}"`, tries < 100);
      await page.waitForTimeout(100);
    }
  };
  const row = (name) => panel.locator('.grouped-channel', { has: page.getByRole('button', { name: `# ${name}`, exact: true }) });
  const choose = async (label) => {
    const menu = page.getByRole('menu');
    await menu.waitFor();
    await menu.getByText(label, { exact: true }).click();
    await menu.waitFor({ state: 'detached' });
  };

  await unfoldChannels(page);
  await until('Orchard[orchard project-updates]', 'the project heading its two channels');

  // A group is refused the project's name, whatever its capitals: the dialog stays, saying why inside it.
  await row('orchard').click({ button: 'right' });
  await choose('New group…');
  const dialog = page.getByRole('dialog');
  await dialog.getByLabel('Name').fill(' orchard ');
  await dialog.getByRole('button', { name: 'Create', exact: true }).click();
  const refused = dialog.getByRole('alert');
  await refused.waitFor();
  const says = (await refused.innerText()).trim();
  expect(`it to say which has the name and what to do, got "${says}"`, says.includes('the channels of the resource group Orchard are listed under that name already') && says.includes('Call the group something else'));
  const [inBox, box] = [await refused.boundingBox(), await dialog.boundingBox()];
  expect(`the sentence inside the dialog, at ${JSON.stringify(inBox)} in ${JSON.stringify(box)}`, inBox.x >= box.x && inBox.y >= box.y && inBox.x + inBox.width <= box.x + box.width + 0.5 && inBox.y + inBox.height <= box.y + box.height + 0.5);
  expect('the name it was given to be marked as refused', (await dialog.getByLabel('Name').getAttribute('aria-invalid')) === 'true');
  await page.screenshot({ path: `${out}/samename-1-refused.png` });
  await dialog.getByLabel('Name').fill('Work');
  expect('the sentence to go once the name is changed', (await refused.count()) === 0);
  await dialog.getByRole('button', { name: 'Create', exact: true }).click();
  await dialog.waitFor({ state: 'detached' });
  await row('project-updates').click({ button: 'right' });
  await choose('Work');
  await until('Work[orchard project-updates]', "both of the project's channels in Work, and no heading of the project's left");

  // The project's next channel, made from another door, is where its others are, on the page already open.
  await cli('channel', 'create', 'orchard-review', '--project', 'orchard');
  await until('Work[orchard orchard-review project-updates]', "the project's new channel in Work beside them");
  await noTwoAlike('with the new channel in Work');
  await page.screenshot({ path: `${out}/samename-2-followed.png` });

  // Taken out of the group, it is under the project's heading again.
  await row('orchard-review').click({ button: 'right' });
  await choose('No group');
  await until('Orchard[orchard-review] | Work[orchard project-updates]', 'the channel taken out under its project again');

  // A project named as the group is that group: its channel is in Work after the group's own, under one heading.
  await cli('project', 'create', '--bare', 'work');
  await cli('channel', 'create', 'work-talk', '--project', 'work');
  await until('Orchard[orchard-review] | Work[orchard project-updates work-talk]', "the project work's channel in the group Work");
  await noTwoAlike('with a project named as a group');
  const tip = await panel.locator('.group-name', { hasText: 'Work' }).getAttribute('title');
  expect(`the group's heading to say it holds the project's channels, got "${tip}"`, tip === 'Work: a group of your own, with the channels of the resource group work');
  await page.screenshot({ path: `${out}/samename-3-one-heading.png` });

  // ── What is private, from both sides ─────────────────────────────────
  await cli('tier', 'premium');
  const code = (await cli('invite', 'nell@example.com')).stdout.split('\n')[0].replace('invitation code: ', '').trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await cli('project', 'create', '--bare', 'Vault');
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const other = await context.newPage();
  other.on('pageerror', (err) => problems.push(err.message));
  await other.goto(url);
  await other.getByLabel('Email').fill('nell@example.com');
  await other.getByLabel('Password').fill('correct horse');
  await other.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const theirs = other.getByRole('navigation', { name: 'Channels' });
  await theirs.waitFor();
  await unfoldChannels(other);
  const start = 'Orchard[orchard orchard-review project-updates] | work[work-talk]';
  await until(start, "Nell's panel of what is open", theirs);
  await other.mouse.move(800, 600);
  // An open channel made and gone again is what says that everything said before it was heard.
  const marked = async () => {
    await cli('channel', 'create', 'zz-marker');
    await theirs.getByRole('button', { name: '# zz-marker', exact: true }).waitFor();
    await cli('channel', 'remove', 'zz-marker', '--force');
    await theirs.getByRole('button', { name: '# zz-marker', exact: true }).waitFor({ state: 'detached' });
  };
  const drawn = () => theirs.evaluate((nav) => nav.innerHTML);
  await marked();
  const before = await drawn();
  await cli('channel', 'create', 'pact', '--project', 'vault', '--kept');
  await panel.locator('.space-name', { hasText: 'Vault' }).waitFor();
  await unfoldChannels(page);
  await until('Orchard[orchard-review] | Vault[pact] | Work[orchard project-updates work-talk]', "the private channel under its project for Ada, who is in it");
  await marked();
  expect("Nell's panel to be the same to the letter once it is made", (await drawn()) === before);
  // The panel's search finds nothing of it, by its name or by its project's.
  const search = theirs.getByPlaceholder('Search these channels');
  for (const word of ['pact', 'vault']) {
    await search.fill(word);
    await theirs.locator('.grouped-channel').first().waitFor({ state: 'detached' });
    expect(`nothing to be found by ${word}, got ${await listedIn(theirs)}`, (await theirs.locator('.grouped-channel, .space-name').count()) === 0);
  }
  await search.fill('');
  await until(start, "Nell's panel after looking", theirs);

  // Ada, who sees it, is refused the name; Nell calls a group so, and it is made as any is.
  await row('orchard-review').click({ button: 'right' });
  await choose('New group…');
  await dialog.getByLabel('Name').fill('vault');
  await dialog.getByRole('button', { name: 'Create', exact: true }).click();
  await refused.waitFor();
  await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
  await dialog.waitFor({ state: 'detached' });
  await theirs.locator('.grouped-channel', { has: other.getByRole('button', { name: '# work-talk', exact: true }) }).click({ button: 'right' });
  await other.getByRole('menu').getByText('New group…', { exact: true }).click();
  await other.getByLabel('Name').fill('Vault');
  await other.getByRole('button', { name: 'Create', exact: true }).click();
  await other.getByRole('dialog').waitFor({ state: 'detached' });
  const own = 'Orchard[orchard orchard-review project-updates] | Vault[work-talk]';
  await until(own, "Nell's own group by the name", theirs);
  expect('nothing of it to be marked private before she is let in', (await theirs.getByRole('img', { name: 'Private' }).count()) === 0);

  // Let in, she has both, each called what it was, the private one with the lock and read out as private.
  await unfoldChannels(other);
  await other.mouse.move(800, 600);
  await marked();
  // An empty style left on the search box draws nothing, and is left out of this comparison alone.
  const bare = async () => (await drawn()).replaceAll(' style=""', '');
  const alone = await bare();
  await cli('channel', 'add', 'pact', 'nell');
  const locked = theirs.locator('.space-row', { has: other.getByRole('button', { name: /^(Fold|Unfold) Vault, private$/ }) });
  await locked.waitFor();
  expect('the heading of the private one to have the lock', (await locked.getByRole('img', { name: 'Private' }).count()) === 1);
  await unfoldChannels(other);
  await until('Orchard[orchard orchard-review project-updates] | Vault[pact] | Vault[work-talk]', 'both, the private one its own', theirs);
  expect('her group to have no lock', (await theirs.locator('.group-row').getByRole('img', { name: 'Private' }).count()) === 0);
  const [lock, words] = [await locked.locator('.kept-lock').boundingBox(), await locked.locator('.truncate').boundingBox()];
  expect(`the lock before the name and clear of it, at ${JSON.stringify(lock)} and ${JSON.stringify(words)}`, lock.width > 0 && lock.x + lock.width <= words.x + 0.5);
  await other.screenshot({ path: `${out}/samename-4-both.png` });

  // No longer in it, her panel is what it was, to the letter.
  await nell('channel', 'leave', 'pact');
  await locked.waitFor({ state: 'detached' });
  await other.mouse.move(800, 600);
  await marked();
  const since = await bare();
  const at = [...alone].findIndex((letter, n) => letter !== since[n]);
  expect(`her panel to be what it was before she was let in: "${alone.slice(at - 120, at + 120)}" became "${since.slice(at - 120, at + 120)}"`, since === alone);

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
}
daemon.kill('SIGTERM');
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('no two headings read the same, and a new channel goes where its project is kept');
