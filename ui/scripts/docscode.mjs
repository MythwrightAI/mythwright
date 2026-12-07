// A file of code read in the Docs tab of the Tools panel beside a channel
// (card 1066): drawn by the editor the file's own tab draws it with, read
// only, its keywords, strings and comments each in the theme's colour for
// it, with line numbers, and a long file drawn a window at a time and
// never all at once. A JavaScript file and a Rust file, at a window's
// usual width and a phone's, in the dark and in the light; a plain text
// file stays plain; and the page's keys stay the page's while one is read.
//
//   DAEMON=../target/debug/factory node scripts/docscode.mjs [out-dir]
//
// The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { sideSettled, toolsAtRest } from './drawer.mjs';
import { pageCrowded } from './crowded.mjs';
import { endsWithThis } from './ends.mjs';
import { unfoldChannels } from './folded.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const data = join(out, 'docscode-data');
const home = join(out, 'docscode-home');

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
// The daemon and the command line are given a home of their own, so that
// nothing here reads or writes what a factory already on this machine keeps.
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
const daemon = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], {
  cwd: repo,
  env,
  stdio: ['ignore', 'pipe', 'inherit'],
});
endsWithThis(daemon);
const url = await saysWhere(daemon);
const cli = (...args) => run(binary, [...args, '--url', url], { cwd: repo, env });

/** A blueprint as LifeOS keeps one, and so many lines more that it is long. */
const JS = [
  '// The daily note: one page a day, made as the day begins.',
  'var meta = { name: "daily-note", does: ["text.put"] };',
  '',
  'function next(view) {',
  '  const day = view.today; // the day it is for',
  '  return { do: [{ key: "note", do: "text.put", with: { path: `notes/${day}.md`, text: "# " + day } }] };',
  '}',
  ...Array.from({ length: 4000 }, (_, at) => `const line${at} = "line ${at}"; // kept`),
].join('\n');
const RS = [
  '//! What a day is, as a note names it.',
  '',
  '/// The note for `day`.',
  'pub fn note(day: &str) -> String {',
  '    let title = format!("# {day}");',
  '    if day.is_empty() { return String::new(); }',
  '    title',
  '}',
].join('\n');

let failed = null;
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');
  await cli('project', 'create', 'Shop', '--without', 'fleet');
  for (const [name, text] of [
    ['daily-note.js', JS],
    ['note.rs', RS],
    ['words.txt', 'if this were code, return "nothing" // of it\n'],
  ]) {
    const file = join(home, name);
    await writeFile(file, text);
    await cli('file', 'write', 'shop', name, '--from', file);
  }
  await cli('channel', 'create', 'pantry', '--project', 'shop');
  for (const name of ['daily-note.js', 'note.rs', 'words.txt']) await cli('channel', 'docs', 'pantry', 'add', `shop/${name}`);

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

  /** Ada's page, signed in, `width` wide, in `scheme`. */
  const opened = async (width, height, scheme) => {
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme });
    const page = await context.newPage();
    page.setDefaultTimeout(20_000);
    page.on('pageerror', (err) => problems.push(err.message));
    await page.goto(url);
    await page.getByLabel('Email').fill('ada@example.com');
    await page.getByLabel('Password').fill('correct horse');
    await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
    await page.locator('.rail').waitFor();
    return page;
  };

  /** The channel opened, and the Tools panel beside it on its Docs tab. */
  const docsOf = async (page) => {
    const button = page.getByRole('button', { name: 'Channels', exact: true });
    if ((await button.getAttribute('aria-pressed')) !== 'true') await button.click();
    await unfoldChannels(page);
    await page.getByRole('navigation', { name: 'Channels' }).getByText('pantry', { exact: true }).click();
    await page.getByRole('heading', { name: '# pantry' }).waitFor();
    const panel = page.getByRole('complementary', { name: 'Tools' });
    if ((await panel.count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
    await toolsAtRest(page).waitFor();
    await panel.waitFor();
    await panel.getByRole('tab', { name: 'Docs' }).click();
    await panel.locator('.channel-docs').waitFor();
    return panel;
  };

  /**
   * The file `name` read in the panel: drawn by the editor, read only, with
   * line numbers; each of `words` (a word and what it is: keyword, string or
   * comment) in the colour the theme gives that, and no two of those colours
   * the same, nor the text's own; and how many lines are drawn of how many.
   */
  const reads = async (page, panel, name, words, shot) => {
    await panel.locator('.channel-doc').filter({ hasText: name }).getByRole('button').first().click();
    const code = panel.locator('.channel-doc-code .cm-editor');
    await code.waitFor();
    await panel.getByRole('button', { name: 'Open as a tab' }).waitFor();
    // Coloured once its language is fetched: each word's colour is asked of what the page shows, word by word.
    const drawn = () =>
      code.evaluate((editor, words) => {
        const colourOf = (value) => {
          const probe = document.createElement('span');
          probe.style.color = value;
          editor.appendChild(probe);
          const said = getComputedStyle(probe).color;
          probe.remove();
          return said;
        };
        const theme = { keyword: colourOf('var(--agent)'), string: colourOf('var(--ok)'), comment: colourOf('var(--faint)'), text: getComputedStyle(editor.querySelector('.cm-content')).color };
        const spans = [...editor.querySelectorAll('.cm-line span')];
        const found = words.map(([word, kind]) => {
          const span = spans.find((one) => one.textContent === word || (kind !== 'keyword' && one.textContent.startsWith(word)));
          return { word, kind, colour: span ? getComputedStyle(span).color : null, wanted: theme[kind] };
        });
        const content = editor.querySelector('.cm-content');
        return {
          found,
          theme,
          readOnly: content.getAttribute('contenteditable') === 'false',
          numbers: editor.querySelectorAll('.cm-lineNumbers .cm-gutterElement').length,
          lines: editor.querySelectorAll('.cm-line').length,
        };
      }, words);
    let now = await drawn();
    for (let tries = 0; tries < 100 && now.found.some((one) => one.colour !== one.wanted); tries += 1) {
      await page.waitForFunction(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done(true)))));
      now = await drawn();
    }
    for (const one of now.found) expect(`\`${one.word}\` of ${name} drawn as a ${one.kind}, in ${one.wanted}, and it is in ${one.colour}`, one.colour === one.wanted);
    const colours = new Set([now.theme.keyword, now.theme.string, now.theme.comment, now.theme.text]);
    expect(`a keyword, a string, a comment and the text each in a colour of its own, got ${JSON.stringify(now.theme)}`, colours.size === 4);
    expect(`${name} read only`, now.readOnly);
    expect(`${name} with its line numbers`, now.numbers > 0);
    const wrong = await pageCrowded(page, 'aside.context');
    expect(`nothing of the panel over anything else or outside the window: ${wrong.join('; ')}`, wrong.length === 0);
    await sideSettled(page);
    const past = await panel.evaluate((aside) => {
      const rim = aside.getBoundingClientRect();
      const code = aside.querySelector('.channel-doc-code');
      const box = code.getBoundingClientRect();
      // Nothing lies over it: what is drawn at each corner of its text and at its middle is of it.
      const inset = 12;
      const points = [
        [box.left + inset, box.top + inset],
        [box.right - inset, box.top + inset],
        [box.left + inset, box.bottom - inset],
        [box.right - inset, box.bottom - inset],
        [(box.left + box.right) / 2, (box.top + box.bottom) / 2],
      ];
      const covered = points.filter(([x, y]) => !code.contains(document.elementFromPoint(x, y)));
      return { inside: box.left >= rim.left - 0.5 && box.right <= rim.right + 0.5 && box.height > 120, covered: covered.length, page: document.documentElement.scrollWidth - window.innerWidth };
    });
    expect(`the code inside the panel, tall enough to read in and with nothing over it, got ${JSON.stringify(past)}`, past.inside && past.covered === 0 && past.page <= 0);
    await page.screenshot({ path: `${out}/${shot}.png` });
    await panel.getByRole('button', { name: 'Back to the documents' }).click();
    await panel.locator('.channel-docs').waitFor();
    return now;
  };

  const JS_WORDS = [
    ['function', 'keyword'],
    ['"daily-note"', 'string'],
    ['// The daily note', 'comment'],
  ];
  const RS_WORDS = [
    ['fn', 'keyword'],
    ['"# {day}"', 'string'],
    ['//! What a day is', 'comment'],
  ];
  /** Both files read at `width`, the long one drawn a window at a time. */
  const both = async (page, panel, width, scheme) => {
    const js = await reads(page, panel, 'daily-note.js', JS_WORDS, `docscode-js-${width}-${scheme}`);
    expect(`the long file drawn a window at a time at ${width}, and ${js.lines} of its 4007 lines are drawn`, js.lines > 0 && js.lines < 400);
    await reads(page, panel, 'note.rs', RS_WORDS, `docscode-rs-${width}-${scheme}`);
  };
  for (const scheme of ['dark', 'light']) {
    const page = await opened(1280, 860, scheme);
    const panel = await docsOf(page);
    await both(page, panel, 1280, scheme);
    if (scheme === 'dark') {
      // A text in no language the editor knows is drawn by it all the same, and stays plain: nothing coloured.
      await panel.locator('.channel-doc').filter({ hasText: 'words.txt' }).getByRole('button').first().click();
      const plain = panel.locator('.channel-doc-code .cm-content');
      await plain.waitFor();
      const coloured = await plain.evaluate((content) => {
        const text = getComputedStyle(content).color;
        return [...content.querySelectorAll('.cm-line span')].filter((span) => getComputedStyle(span).color !== text).map((span) => span.textContent);
      });
      expect(`a plain text with nothing coloured, got ${coloured.join(', ')}`, coloured.length === 0);
      // The page's keys stay the page's: the key that finds, pressed on the channel, opens no bar over the text read in the panel.
      await page.getByRole('heading', { name: '# pantry' }).click();
      await page.keyboard.press('Control+f');
      expect('no bar that finds opened over the text read in the panel', (await panel.locator('.cm-panels').count()) === 0);
      await panel.getByRole('button', { name: 'Back to the documents' }).click();
    }
    // A phone's width: the panel over the channel, as it is opened there.
    await page.setViewportSize({ width: 390, height: 844 });
    if ((await panel.count()) === 0) await page.getByRole('button', { name: 'Expand the tools panel' }).click();
    await toolsAtRest(page).waitFor();
    await panel.locator('.channel-docs').waitFor();
    await both(page, panel, 390, scheme);
    await page.context().close();
  }

  await browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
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
