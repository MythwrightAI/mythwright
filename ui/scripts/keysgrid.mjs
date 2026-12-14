// A table by keys alone, as the WAI-ARIA grid pattern has one (`gridkeys.ts`).
//
//   DAEMON=../target/debug/factory node scripts/keysgrid.mjs [out-dir]
//
// Ada's shop keeps a table of three hundred runs, drawn a window at a time.
// With the pointer never used (any press, movement or wheel of it fails the
// step): the table is opened from the side panel's tree, Tab stops once at
// it, and the arrows and h, j, k and l go cell by cell, each wearing the
// ring; Tab and Shift and Tab go on to the next cell and back,
// round to the next row. Enter changes a cell and Escape leaves it with the
// keyboard back on it, nothing changed; F2 changes one and Enter keeps
// what was written; Tab from a cell being changed keeps it and goes on to
// the next. Ctrl and Enter opens the row, and Escape closes it with the
// keyboard back on the cell. j pressed past the rows drawn goes on row by
// row as the table draws them, and the table still draws only a window.
// With Vim on, j is the table's still. In dark and in light, and at a
// phone's width.
import { blueprint, loaded } from './behaved.mjs';
import { browser, expect, factory, frames, out, pressUntil, ringed, signedIn, step, vim, where } from './keysrig.mjs';
import { unpaged } from './unpaged.mjs';

const ROWS = 300;
const { cli, url, home, stop } = await factory('keysgrid');
let failed = null;
const problems = [];
try {
  await cli('project', 'create', '--bare', 'Shop');
  await loaded(
    cli,
    home,
    blueprint({
      name: 'runs',
      description: "A table of runs, a row for each, as a script's command keeps them.",
      holds: ['projects'],
      steps: [{ key: 'runs', do: 'collection.ensure', with: { name: 'runs', fields: { title: { type: 'text', required: true }, result: { type: 'choice', of: ['passed', 'failed'] }, seconds: { type: 'number' }, commit: { type: 'text' } } } }],
    }),
  );
  await cli('apply', 'runs', '--project', 'shop');
  await unpaged(url, cli);
  const key = JSON.parse((await cli('key', 'filler', '--json')).stdout).token;
  const pad = (n) => String(n).padStart(3, '0');
  const made = Array.from({ length: ROWS }, (_, nth) => ({ title: `Run ${pad(nth + 1)}`, result: nth % 7 === 6 ? 'failed' : 'passed', seconds: nth * 3, commit: `c${pad(nth + 1)}` }));
  let next = 0;
  await Promise.all(
    Array.from({ length: 12 }, async () => {
      while (next < made.length) {
        const fields = made[next++];
        const answer = await fetch(`${url}/api/collections/shop/runs/records`, { method: 'POST', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify({ fields }) });
        if (!answer.ok) throw new Error(`a run was not added: ${answer.status}`);
      }
    }),
  );
  const chrome = await browser();

  /** Where the keyboard is in the table: the row's id and rank, the cell's column, and whether a cell is being changed. */
  const cell = (page) =>
    page.evaluate(() => {
      const at = document.activeElement;
      const td = at?.closest('table.grid td');
      const tr = td?.closest('tr[data-row]');
      return { row: tr?.getAttribute('data-row') ?? null, rank: Number(tr?.getAttribute('data-rank') ?? -1), col: td ? [...tr.children].indexOf(td) : -1, editing: Boolean(at?.closest('td.editing')), words: td?.querySelector('.cell-words')?.textContent ?? '' };
    });
  // l on Shop unfolds it, and l again goes to its first line: each press is let be drawn before the next, since the
  // second goes nowhere while what the first unfolded has not yet come (the check went faster than the tree, now and then).
  const intoShop = async (page) => {
    for (let n = 0; n < 3 && /Shop$/.test((await where(page)).text); n += 1) {
      await page.keyboard.press('l');
      await page
        .waitForFunction(() => !/Shop$/.test(document.activeElement?.textContent?.trim() ?? '') || [...document.querySelectorAll('.shell > .sidebar .nav button.nav-item')].some((line) => /runs$/i.test(line.textContent.trim())))
        .catch(() => undefined);
    }
    expect(`l goes to a line under Shop, got ${(await where(page)).text}`, !/Shop$/.test((await where(page)).text));
  };
  const openTable = async (page) => {
    await page.keyboard.press('Alt+3');
    await page.locator('.shell > .sidebar .nav button.nav-item', { hasText: 'Shop' }).waitFor();
    await pressUntil(page, 'F6', (now) => now.pane === 'side' && /nav-item|section-fold/.test(now.what), 'a line of the tree', 8);
    await page.keyboard.press('Home');
    await page.keyboard.type('sho');
    await intoShop(page);
    await page.locator('.shell > .sidebar .nav button.nav-item', { hasText: /runs$/i }).waitFor();
    await page.keyboard.press('Home');
    await page.keyboard.type('runs');
    expect(`the line of runs, got ${(await where(page)).text}`, /runs$/i.test((await where(page)).text));
    await page.keyboard.press('Enter');
    await page.locator('table.grid tbody tr[data-row]').first().waitFor();
    await page.keyboard.press('Control+w');
    await page.keyboard.press('l');
    await pressUntil(page, 'Tab', (now) => now.what.includes('grid-scroll'), 'the table', 30);
    await page.keyboard.press('j');
  };

  for (const scheme of ['dark', 'light']) {
    const page = await signedIn(chrome, url, { scheme, problems });
    const shot = (name) => page.screenshot({ path: `${out}/keysgrid-${scheme}-${name}.png` });
    const ringedCell = async (said) => {
      ringed(await where(page), said);
      return cell(page);
    };

    await step(page, 'the table is opened from the tree, Tab stops at it once, and j goes into its first cell', async () => {
      await openTable(page);
      const first = await ringedCell('the first cell');
      expect(`the first row's first cell, got ${JSON.stringify(first)}`, first.rank === 0 && first.col === 0);
      await shot('first');
    });
    await step(page, 'the arrows and h, j, k and l go cell by cell', async () => {
      const start = await cell(page);
      await page.keyboard.press('l');
      expect('l to the cell on the right', (await ringedCell('l')).col === start.col + 1);
      await page.keyboard.press('ArrowRight');
      expect('the right arrow on', (await cell(page)).col === start.col + 2);
      await page.keyboard.press('j');
      expect('j down a row', (await ringedCell('j')).rank === start.rank + 1);
      await page.keyboard.press('ArrowDown');
      expect('the down arrow down a row', (await cell(page)).rank === start.rank + 2);
      await page.keyboard.press('k');
      await page.keyboard.press('ArrowUp');
      await page.keyboard.press('h');
      await page.keyboard.press('ArrowLeft');
      const back = await cell(page);
      expect(`back where it began, got ${JSON.stringify(back)}`, back.rank === start.rank && back.col === start.col);
      await page.keyboard.press('ArrowLeft');
      expect('the first column stays', (await cell(page)).col === 0);
    });
    await step(page, 'Tab and Shift and Tab go on to the next cell and back, round to the next row', async () => {
      const start = await cell(page);
      const cols = await page.locator('table.grid tbody tr[data-row]').first().locator(':scope > td:not(.grid-adds, .grid-fill)').count();
      for (let n = 1; n < cols; n += 1) await page.keyboard.press('Tab');
      expect(`Tab to the last cell of the row, got ${JSON.stringify(await cell(page))}`, (await cell(page)).col === cols - 1);
      await page.keyboard.press('Tab');
      const round = await ringedCell('Tab past the end of a row');
      expect(`round to the next row's first cell, got ${JSON.stringify(round)}`, round.rank === start.rank + 1 && round.col === 0);
      await page.keyboard.press('Shift+Tab');
      expect('Shift and Tab back to the last cell of the row before', (await cell(page)).col === cols - 1 && (await cell(page)).rank === start.rank);
      for (let n = 1; n < cols; n += 1) await page.keyboard.press('h');
    });
    await step(page, 'Enter changes a cell and Escape leaves it with the keyboard back on it, nothing changed', async () => {
      const was = await cell(page);
      await page.keyboard.press('Enter');
      await page.waitForFunction(() => document.activeElement?.matches('table.grid td.editing input'));
      expect('the cell being changed', (await cell(page)).editing);
      await page.keyboard.type(' changed');
      await shot('editing');
      await page.keyboard.press('Escape');
      await page.locator('table.grid td.editing').waitFor({ state: 'detached' });
      await page.waitForFunction(() => document.activeElement?.closest('table.grid td') !== null);
      const now = await ringedCell('the cell left by Escape');
      expect(`the keyboard back on the cell, as it was, got ${JSON.stringify(now)}`, now.row === was.row && now.col === was.col && now.words === was.words);
    });
    await step(page, 'F2 changes a cell and Enter keeps what was written, the keyboard back on it', async () => {
      const was = await cell(page);
      await page.keyboard.press('F2');
      await page.waitForFunction(() => document.activeElement?.matches('table.grid td.editing input'));
      await page.keyboard.press('End');
      await page.keyboard.type(' kept');
      await page.keyboard.press('Enter');
      await page.waitForFunction(([row, col]) => document.querySelector(`tr[data-row="${row}"]`)?.children[col]?.textContent?.includes('kept'), [was.row, was.col]);
      await page.waitForFunction(() => document.activeElement?.closest('table.grid td') !== null);
      const now = await cell(page);
      expect(`the keyboard back on the cell kept, got ${JSON.stringify(now)}`, now.row === was.row && now.col === was.col && now.words.endsWith('kept'));
    });
    await step(page, 'Tab from a cell being changed keeps it and goes on to the next', async () => {
      await page.keyboard.press('j');
      const was = await cell(page);
      await page.keyboard.press('F2');
      await page.waitForFunction(() => document.activeElement?.matches('table.grid td.editing input'));
      await page.keyboard.press('End');
      await page.keyboard.type(' tabbed');
      await page.keyboard.press('Tab');
      await page.waitForFunction(([row, col]) => document.querySelector(`tr[data-row="${row}"]`)?.children[col]?.textContent?.includes('tabbed'), [was.row, was.col]);
      await page.waitForFunction((col) => document.activeElement?.closest('table.grid td') && [...document.activeElement.closest('tr').children].indexOf(document.activeElement.closest('td')) === col, was.col + 1);
      await page.keyboard.press('h');
    });
    await step(page, 'Ctrl and Enter opens the row, and Escape closes it with the keyboard back on the cell', async () => {
      const was = await cell(page);
      await page.keyboard.press('Control+Enter');
      await page.locator('.main > .drawer').waitFor();
      await shot('opened');
      await page.keyboard.press('Alt+Shift+D');
      await page.keyboard.press('Escape');
      await page.locator('.main > .drawer').waitFor({ state: 'detached' });
      await page.waitForFunction(() => document.activeElement?.closest('table.grid td') !== null);
      const now = await cell(page);
      expect(`the keyboard back on the cell, got ${JSON.stringify(now)}`, now.row === was.row && now.col === was.col);
    });
    await step(page, 'j past the rows drawn goes on row by row as they are drawn, and only a window is drawn', async () => {
      const drawn = await page.locator('table.grid tbody tr[data-row]').count();
      const start = await cell(page);
      const steps = Math.min(ROWS - start.rank - 2, drawn + 20);
      for (let n = 1; n <= steps; n += 1) {
        await page.keyboard.press('j');
        await page.waitForFunction((rank) => Number(document.activeElement?.closest('tr[data-row]')?.getAttribute('data-rank') ?? -1) === rank, start.rank + n, { timeout: 5000 }).catch(async () => {
          throw new Error(`j number ${n} to reach the row ranked ${start.rank + n}, got ${JSON.stringify(await cell(page))}`);
        });
      }
      ringed(await where(page), 'a cell far down the table');
      const now = await page.locator('table.grid tbody tr[data-row]').count();
      expect(`a window of the ${ROWS} rows drawn, got ${now}`, now < ROWS);
      await shot('far');
    });
    await page.context().close();
  }

  await vim(cli, true);
  {
    const page = await signedIn(chrome, url, { problems });
    await step(page, "with Vim mode on, j and l are the table's", async () => {
      await openTable(page);
      await page.keyboard.press('j');
      await page.keyboard.press('l');
      const now = await cell(page);
      expect(`j and l from cell to cell with Vim on, got ${JSON.stringify(now)}`, now.rank === 1 && now.col === 1);
    });
    await page.context().close();
  }
  await vim(cli, false);

  for (const scheme of ['dark', 'light']) {
    const page = await signedIn(chrome, url, { scheme, width: 390, height: 800, problems });
    await step(page, `the table by keys at a phone's width (${scheme})`, async () => {
      await page.keyboard.press('Alt+3');
      await page.locator('.shell > .sidebar .nav button.nav-item', { hasText: 'Shop' }).waitFor();
      await pressUntil(page, 'F6', (now) => now.pane === 'side' && /nav-item|section-fold/.test(now.what), 'a line of the tree', 8);
      await page.keyboard.press('Home');
      await page.keyboard.type('sho');
      await intoShop(page);
      await page.locator('.shell > .sidebar .nav button.nav-item', { hasText: /runs$/i }).waitFor();
      await page.keyboard.press('Home');
      await page.keyboard.type('runs');
      expect(`the line of runs, got ${(await where(page)).text}`, /runs$/i.test((await where(page)).text));
      await page.keyboard.press('Enter');
      await page.locator('table.grid tbody tr[data-row]').first().waitFor();
      await pressUntil(page, 'F6', (now) => now.pane === 'page', 'the page', 8);
      await pressUntil(page, 'Tab', (now) => now.what.includes('grid-scroll'), 'the table', 30);
      await page.keyboard.press('ArrowDown');
      await page.keyboard.press('ArrowRight');
      const now = await cell(page);
      expect(`a cell with the keyboard at a phone's width, got ${JSON.stringify(now)}`, now.col === 1);
      ringed(await where(page), "a cell at a phone's width");
      await page.screenshot({ path: `${out}/keysgrid-phone-${scheme}.png` });
    });
    await page.context().close();
  }
  expect(`no errors on the page: ${problems.join('; ')}`, problems.length === 0);
  await chrome.close();
} catch (err) {
  failed = err;
} finally {
  stop();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log('keysgrid: a table goes cell by cell, is changed and left, tabbed through and opened by keys alone, past the rows drawn too, with Vim on and off');
