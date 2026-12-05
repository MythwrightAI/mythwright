// Secrets found where they are wanted (card 939; the owner, looking on a project's page for where to put an API key:
// "i dont see a place to put the key").
//
//   DAEMON=../target/debug/factory node scripts/secretsplace.mjs [out-dir]
//
// Ada owns the factory, with a project Shop that has no environment and two agents of it, each handed a secret nobody
// has set (shop-helper as STRIPE_KEY=stripe-key, shop-mailer as MAIL=mail-key). On the Agents page, shop-helper's line
// says Needs a key stripe-key with Set; set there, its value never on the page, the line says it no more. Shop's menu
// in the side panel has Secrets: with no environment it says the project keeps its secrets per environment and makes
// one, dev, in one step, opening it in the drawer at its Secrets, where a secret set is listed by its name alone. The
// Environments page says what of Shop needs a key (mail-key, named by shop-mailer) with Set. The palette's Open
// secrets opens the factory's Secrets, and Add a secret asks for one there. Settings begins with a list of its
// sections, and its Secrets brings that panel into view (`secretsplace-*-<scheme>.png`). The environment variables are
// those of walkthrough.mjs.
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
const own = `secretsplace-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';
const VALUES = ['sk_test_never_shown_4242', 'env_value_never_shown_99'];

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', '--bare', 'Shop');
  for (const [name, handed] of [['shop-helper', 'STRIPE_KEY=stripe-key'], ['shop-mailer', 'MAIL=mail-key']])
    await cli('api', 'POST', '/api/agents', '--body', JSON.stringify({ name, project: 'shop', secrets: [handed] }));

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
  const page = await browser.newPage({ viewport: { width: 1360, height: 900 }, colorScheme: scheme });
  pages.push(page);
  page.on('pageerror', (err) => problems.push(err.message));
  await page.goto(`${url}/agents`);
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  const neverShown = async (what) => {
    const text = await page.evaluate(() => document.documentElement.outerHTML);
    expect(`no value set ever on the page ${what}`, VALUES.every((one) => !text.includes(one)));
  };

  // ── An agent's line: Needs a key, with Set ─────────────────────────────
  const helper = page.locator('.agent-line[data-agent="shop-helper"]');
  const needs = helper.locator('.needs-key[data-needs-key="stripe-key"]');
  await needs.waitFor({ timeout: 15000 });
  expect('Needs a key said with the name', (await needs.innerText()).includes('Needs a key') && (await needs.innerText()).includes('stripe-key'));
  expect('shop-mailer needing its own key, and not stripe-key', (await page.locator('.agent-line[data-agent="shop-mailer"] .needs-key').getAttribute('data-needs-key')) === 'mail-key');
  await page.screenshot({ path: `${out}/secretsplace-1-agent-${scheme}.png` });
  await needs.getByRole('button', { name: 'Set', exact: true }).click();
  const asked = page.locator('.modal', { hasText: 'Set stripe-key' });
  await asked.getByLabel('Value').fill(VALUES[0]);
  await asked.locator('button[type="submit"]').click();
  await needs.waitFor({ state: 'detached', timeout: 15000 });
  await neverShown('once stripe-key is set');

  // ── A project's Secrets, with no environment: one made in one step ─────
  const resources = page.locator('.rail').getByRole('button', { name: 'Resources', exact: true });
  if ((await resources.getAttribute('aria-pressed')) !== 'true') await resources.click();
  await page.getByRole('button', { name: 'More for Shop', exact: true }).first().click();
  await page.getByRole('menuitem', { name: /^Secrets/ }).click();
  const first = page.locator('.first-environment');
  await first.waitFor();
  expect('the project said to keep its secrets per environment', (await first.innerText()).includes('keeps its secrets per environment'));
  expect('dev offered as its name', (await first.getByLabel('Its name').inputValue()) === 'dev');
  await page.screenshot({ path: `${out}/secretsplace-2-first-${scheme}.png` });
  await first.getByRole('button', { name: 'Make it and open its secrets' }).click();
  const secrets = page.locator('.drawer .envs-secrets');
  await secrets.waitFor({ timeout: 15000 });
  // Kept there as what is above it is read: looked at once the drawer has stood still for a few frames.
  await page.waitForFunction(() => {
    const now = String(Math.round(document.querySelector('.drawer .envs-secrets')?.getBoundingClientRect().top ?? -1));
    const was = window.secretsWere ?? [];
    window.secretsWere = [...was, now].slice(-10);
    return window.secretsWere.length === 10 && window.secretsWere.every((one) => one === now);
  }, null, { timeout: 15000, polling: 'raf' });
  const inView = await secrets.evaluate((one) => {
    const box = one.getBoundingClientRect();
    const body = one.closest('.drawer').getBoundingClientRect();
    // Wholly in the drawer's room, once what is above it has been read: at its top, or as high as the drawer scrolls.
    return box.top >= body.top - 1 && box.bottom <= body.bottom + 1;
  });
  expect('the drawer opened at its Secrets', inView);
  await secrets.getByRole('button', { name: 'Set a secret…' }).click();
  const setting = page.locator('.modal', { hasText: 'Set a secret' });
  await setting.getByLabel('Name').fill('stripe');
  await setting.getByLabel('Value').fill(VALUES[1]);
  await setting.locator('button[type="submit"]').click();
  await secrets.locator('text=stripe').first().waitFor({ timeout: 15000 });
  await neverShown("once dev's stripe is set");

  // ── What of the project needs a key, over its Environments page ────────
  const panel = page.locator('.envs-page [data-needs-keys]');
  await panel.locator('[data-needs-key="mail-key"]').waitFor({ timeout: 15000 });
  expect('mail-key said to be named by shop-mailer', (await panel.innerText()).includes('shop-mailer'));
  expect('stripe-key, set, needing nothing', (await panel.locator('[data-needs-key="stripe-key"]').count()) === 0);
  await page.screenshot({ path: `${out}/secretsplace-3-environment-${scheme}.png` });
  await page.keyboard.press('Escape');

  // ── The palette: Open secrets and Add a secret ─────────────────────────
  await page.goto(`${url}/settings`);
  const command = async (name) => {
    await page.keyboard.press('Control+Shift+P');
    await page.locator('.palette-input').fill(name);
    await page.locator(`.command-line[data-command="${name === 'Open secrets' ? 'secrets.open' : 'secrets.add'}"]`).click();
  };
  await page.locator('.settings-sections').waitFor();
  await command('Open secrets');
  await page.getByRole('heading', { name: 'Secrets', exact: true }).first().waitFor();
  await page.locator('.secret-kept[data-secret="stripe-key"]').waitFor();
  await command('Add a secret');
  await page.locator('.modal', { hasText: 'Add a secret' }).waitFor();
  await page.screenshot({ path: `${out}/secretsplace-4-palette-${scheme}.png` });
  await page.keyboard.press('Escape');

  // ── Settings: a list of its sections, Secrets among them ──────────────
  await page.goto(`${url}/settings`);
  const listed = page.locator('.settings-sections');
  await listed.locator('[data-section="Secrets"]').waitFor();
  const sections = await listed.locator('.settings-section-link').allInnerTexts();
  expect(`the list to begin Settings and name its parts, got ${sections}`, sections.length > 5 && sections.includes('Secrets') && sections.includes('Appearance'));
  await listed.locator('[data-section="Secrets"]').click();
  await page.waitForFunction(
    () => {
      // Wholly in view, the page scrolled to it: near the foot it stands as high as the page lets it.
      const panel = [...document.querySelectorAll('.settings-panels .panel-head > h2')].find((one) => one.textContent === 'Secrets')?.closest('.panel');
      const box = panel?.getBoundingClientRect();
      const scroller = panel?.closest('.view');
      return !!box && box.top >= 0 && box.bottom <= window.innerHeight && (scroller?.scrollTop ?? 0) > 0 && document.activeElement === panel;
    },
    null,
    { timeout: 10000 },
  );
  await page.screenshot({ path: `${out}/secretsplace-5-settings-${scheme}.png` });

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/secretsplace-failed-${nth}.png` }).catch(() => undefined);
} finally {
  await browser?.close();
  daemon.kill('SIGTERM');
  await new Promise((gone) => daemon.on('exit', gone));
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
