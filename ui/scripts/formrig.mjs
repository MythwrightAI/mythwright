// What the form checks share (card 926: `formmake.mjs`, `formsend.mjs`, `formblock.mjs`): a factory of their own with
// Ada, its owner, and Theo and Uma, members; a project Shop with a table of leads (a name it needs, an email, a budget and a
// status to choose) and a private table of salaries (a name and a figure) Theo may not read; and a signed-in browser.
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

const TABLES = blueprint({
  name: 'leads',
  holds: ['projects', 'records', 'private'],
  steps: [
    {
      key: 'leads',
      do: 'collection.ensure',
      with: { project: 'shop', name: 'leads', fields: { name: { type: 'text', required: true }, email: { type: 'text' }, budget: { type: 'number' }, status: { type: 'choice', of: ['new', 'called', 'won'] } } },
    },
    {
      key: 'salaries',
      do: 'collection.ensure',
      with: { project: 'shop', name: 'salaries', reads: 'private:hr', fields: { name: { type: 'text', required: true }, figure: { type: 'number' } } },
    },
  ],
});

/** A factory for the check `name`: its address, a command line, a way to ask its API as Ada, and a way to stop it. */
export async function factory(name, out) {
  const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
  const repo = resolve('..');
  const data = join(out, `${name}-data`);
  const home = join(out, `${name}-home`);
  await mkdir(out, { recursive: true });
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
  await mkdir(home, { recursive: true });
  const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
  const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
  endsWithThis(daemon);
  const url = await saysWhere(daemon);
  const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('tier', 'premium');
  await cli('project', 'create', 'Shop', '--bare');
  await loaded(cli, home, TABLES);
  await cli('apply', 'leads', '--project', 'shop');
  // Ada's session, not a key: a form's senders are said by a person in a session alone.
  const signedIn = await fetch(`${url}/api/auth/login`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ email: 'ada@example.com', password: 'correct horse' }) });
  const token = (await signedIn.json()).token;
  const asked = async (method, path, body, as = token) => {
    const answer = await fetch(`${url}/api${path}`, {
      method,
      headers: { authorization: `Bearer ${as}`, ...(body === undefined ? {} : { 'content-type': 'application/json' }) },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    return { status: answer.status, body: await answer.json().catch(() => null) };
  };
  // Theo and Uma, members, who may read and change the leads and not the salaries.
  const member = async (name) => {
    const code = JSON.parse((await cli('invite', '--json')).stdout).code;
    const joined = await fetch(`${url}/api/auth/register`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ email: `${name.toLowerCase()}@example.com`, name, password: 'correct horse', invite: code }),
    });
    if (!joined.ok) throw new Error(`expected ${name} to have registered, got ${joined.status}`);
    return (await joined.json()).token;
  };
  const tokens = { theo: await member('Theo'), uma: await member('Uma') };
  const theo = (await asked('GET', '/people')).body.people.find((one) => one.name === 'Theo').actor;
  const stop = async () => {
    daemon.kill('SIGTERM');
    await new Promise((gone) => daemon.on('exit', gone));
    for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
  };
  return { url, cli, asked, theo, tokens, stop };
}

/** A form `name` of `table` with `form`, saved by Ada and shared: its id. */
export async function shared(asked, table, name, form) {
  const saved = await asked('POST', `/collections/shop/${table}/views`, { name, kind: 'form', form });
  if (saved.status !== 200) throw new Error(`expected the form saved, got ${saved.status} ${JSON.stringify(saved.body)}`);
  const done = await asked('POST', `/collections/shop/${table}/views/${encodeURIComponent(name)}/share`);
  return done.body.views.find((view) => view.name === name).form.id;
}

/** A browser, and a page of it signed in as `email`, in the scheme `SCHEME` says (dark unless it says light). */
export async function browsing(url, email, problems) {
  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  const browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: process.env.SCHEME ?? 'dark' });
  const page = await context.newPage();
  page.setDefaultTimeout(20_000);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(url);
  await page.getByLabel('Email').fill(email);
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  return { browser, page };
}

export function expect(what, ok) {
  if (!ok) throw new Error(`expected ${what}`);
}
