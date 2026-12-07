// Who opens what (decision 0012) on the Members page's People tab, as
// whoever manages the factory changes it, and what the person let in then
// reaches.
//
//   DAEMON=../target/debug/factory node scripts/membersaccess.mjs [out-dir]
//
// Ada owns the factory: her usual workspace has `shop`, and Front has
// `depot` and `books`. On People she folds open where an invitation lets
// its person in, chooses Front and `depot` alone, is told "Front: only
// depot." before it is made, and makes it; Nell registers with it and
// opens `depot` and nothing else, by the API as by her own page's side
// panel, and her People has no Access and no Who opens what. On Ada's page
// Nell's line says she opens 1 of 3 projects and Ada's that she opens
// everything, an admin being no boundary, which the panel under the list
// says too. Ada opens Nell's Access and names her on `books`: 2 of 3, and
// Nell opens it. She makes Nell a member of her own workspace, every
// project open to it: 3 of 3. She closes `shop` to its workspace with its
// Everyone in the workspace: 2 of 3 again, and Nell no longer opens it. In
// the dark and the light the admins' note is in the page's ordinary
// colour, never the accent; nothing lies over anything else or scrolls
// sideways, at a desk's width with Access open and at a phone's. The
// environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { litAs } from './lit.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'membersaccess-data');
const home = join(out, 'membersaccess-home');
const hers = join(out, 'membersaccess-home-nell');

await mkdir(out, { recursive: true });
for (const dir of [data, home, hers]) await rm(dir, { recursive: true, force: true });
for (const dir of [home, hers]) await mkdir(dir, { recursive: true });
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const as = (dir) => ({ ...process.env, HOME: dir, XDG_CONFIG_HOME: join(dir, 'config') });
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(home) });
const nell = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env: as(hers) });
const asked = async (who, path) => JSON.parse((await who('api', 'GET', path)).stdout);

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await cli('workspace', 'create', 'Front');
  await cli('project', 'create', 'shop', '--bare');
  await cli('project', 'create', 'depot', '--bare', '--workspace', 'front');
  await cli('project', 'create', 'books', '--bare', '--workspace', 'front');
  const usual = (await asked(cli, '/api/workspaces')).workspaces.find((one) => one.projects.includes('shop'));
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
  const signedIn = async (email, how = { viewport: { width: 1280, height: 860 } }) => {
    const context = await browser.newContext({ ...how, colorScheme: 'dark' });
    const page = await context.newPage();
    page.on('pageerror', (err) => problems.push(`${email}: ${err.message}`));
    await page.goto(url);
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    // Signed in once the rail is drawn: hidden at a phone's width, where the panel is put away.
    await page.locator('.rail').waitFor({ state: 'attached' });
    return page;
  };
  // The Members page at People, by its address.
  const people = async (on) => {
    await on.goto(`${url}/#/members`);
    await on.getByRole('heading', { name: 'Members', level: 1 }).waitFor();
    await on.locator('.people-listed .person-line').first().waitFor();
  };
  const said = (on, name) => on.locator('.person-line', { has: on.locator('.person-name', { hasText: new RegExp(`^${name}$`) }) }).locator('.person-access');
  const says = async (on, name, wanted) => {
    await said(on, name)
      .filter({ hasText: new RegExp(`^${wanted}$`) })
      .waitFor({ timeout: 8000 })
      .catch(async () => {
        throw new Error(`expected ${name}'s line to say "${wanted}", got "${await said(on, name).textContent().catch(() => 'nothing')}"`);
      });
  };
  const opens = async (wanted, why) => {
    const ids = (await asked(nell, '/api/projects')).projects.map((one) => one.id).sort();
    expect(`Nell to open ${wanted.join(', ') || 'nothing'} ${why}, got ${ids.join(', ') || 'nothing'}`, ids.join() === [...wanted].sort().join());
  };
  const crowded = async (on, why) => {
    const wrong = await pageCrowded(on, '.members-page');
    expect(`nothing of People over anything else ${why}: ${wrong.join('; ')}`, wrong.length === 0);
    const wide = await on.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    expect(`nothing of People to scroll sideways ${why}, got ${wide}px`, wide <= 0);
  };

  // ---- where an invitation lets its person in, said before it is made
  const page = await signedIn('ada@example.com');
  await people(page);
  const where = page.locator('.people-listed .invite-where');
  expect(`the invitation to let in to every workspace while nothing is said, got "${await where.locator('summary').textContent()}"`, (await where.locator('summary').textContent()).startsWith('Let in to: Every workspace'));
  await where.locator('summary').click();
  await where.getByLabel('Workspace they are let in to').selectOption('front');
  await where.locator('.invite-project[data-project="depot"] input').check();
  await where.locator('summary', { hasText: 'Let in to: Front: only depot.' }).waitFor();
  await page.screenshot({ path: `${out}/membersaccess-1-inviting.png` });
  await page.locator('.people-listed').getByRole('button', { name: 'Invite someone', exact: true }).click();
  const code = (await page.locator('.people-listed .code-box').textContent()).trim();
  await nell('register', '--email', 'nell@example.com', '--name', 'Nell', '--password', 'correct horse', '--invite', code);
  await opens(['depot'], 'once let in to Front with depot alone');

  // ---- what each opens, said on their lines, and the admins' note
  await people(page);
  await says(page, 'Nell', 'Opens 1 of 3 projects');
  await says(page, 'Ada', 'Opens everything: an admin is no boundary');
  const note = page.locator('.members-access .members-admins');
  expect('the panel of who opens what to say admins are no boundary', (await note.textContent()).includes('an admin is no boundary'));
  for (const project of ['shop', 'depot', 'books']) {
    expect(`${project} to be open to everyone in its workspace as it was made`, await page.locator(`.members-project[data-project="${project}"] input`).isChecked());
  }

  // ---- named on a project, a member of a workspace, a project closed to it
  const nellLine = page.locator('.person-line', { has: page.locator('.person-name', { hasText: /^Nell$/ }) });
  await nellLine.getByRole('button', { name: 'What Nell opens', exact: true }).click();
  const editing = page.getByRole('group', { name: 'What Nell opens' });
  await editing.waitFor();
  expect('Nell to be named on depot, as the invitation said', await editing.locator('.person-project[data-project="depot"] input').isChecked());
  await editing.locator('.person-project[data-project="books"] input').check();
  await says(page, 'Nell', 'Opens 2 of 3 projects');
  await opens(['depot', 'books'], 'once named on books');
  await editing.getByLabel(`Nell in ${usual.name}`).selectOption('whole');
  await says(page, 'Nell', 'Opens every project');
  await opens(['shop', 'depot', 'books'], `once a member of ${usual.name} with every project open to her`);
  await page.locator('.members-project[data-project="shop"] input').uncheck();
  await says(page, 'Nell', 'Opens 2 of 3 projects');
  await opens(['depot', 'books'], 'once shop is closed to its workspace');
  expect('Ada still to open everything', (await said(page, 'Ada').textContent()) === 'Opens everything: an admin is no boundary');

  // ---- in the dark and the light: the note plain, nothing crowded, nothing sideways
  for (const light of [false, true]) {
    await litAs(page, light ? 'light' : 'dark');
    const colours = await page.evaluate(() => {
      const of = (selector) => getComputedStyle(document.querySelector(selector)).color;
      const probe = document.createElement('span');
      probe.style.color = 'var(--accent)';
      document.body.append(probe);
      const accent = getComputedStyle(probe).color;
      probe.remove();
      return { note: of('.members-access .members-admins'), text: of('.people-listed .person-name'), accent };
    });
    const lit = light ? 'light' : 'dark';
    expect(`the admins' note in the ordinary colour (${colours.text}) in the ${lit}, got ${colours.note}`, colours.note === colours.text);
    expect(`the admins' note never in the accent in the ${lit}`, colours.note !== colours.accent);
    await crowded(page, `with Nell's Access open in the ${lit}`);
    await page.screenshot({ path: `${out}/membersaccess-2-access-${lit}.png`, fullPage: true });
  }
  await litAs(page, 'dark');

  // ---- Nell's own page: what she opens, and nothing of who opens what
  const hersPage = await signedIn('nell@example.com');
  await people(hersPage);
  expect('no Access on Nell\'s People', (await hersPage.getByRole('button', { name: /^What .* opens$/ }).count()) === 0);
  expect('no Who opens what on Nell\'s People', (await hersPage.locator('.members-access').count()) === 0);
  expect('no invitation offered to Nell', (await hersPage.locator('.invite-where').count()) === 0);
  await hersPage.screenshot({ path: `${out}/membersaccess-3-nell.png` });

  // ---- at a phone's width, Access open
  const phone = await signedIn('ada@example.com', { viewport: { width: 390, height: 800 }, hasTouch: true, isMobile: true });
  await people(phone);
  const nellOnPhone = phone.locator('.person-line', { has: phone.locator('.person-name', { hasText: /^Nell$/ }) });
  await nellOnPhone.getByRole('button', { name: 'What Nell opens', exact: true }).tap();
  await phone.getByRole('group', { name: 'What Nell opens' }).waitFor();
  await crowded(phone, "at a phone's width with Access open");
  await phone.screenshot({ path: `${out}/membersaccess-4-phone.png`, fullPage: true });

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
