// A failure said in a channel opens the run that failed, at the step that
// failed, as `channel.mjs` holds it: that check's own part, in
// a file of its own because the check was near its limit of lines. It
// starts no daemon and no browser: it is handed the page `channel.mjs` has
// open on #general, the command line of its factory and its program.
//
// A blueprint of the night's steps, three that go well and one that fails,
// and a handler that says the failure in #general as the fleet says one
// (as the fleet says one: the reason, the whole of it as detail, and the
// run it is about). Opened, the message offers the run that failed first
// and what was running after it; the first opens the run's page as a tab,
// its steps one table with the step that failed marked, in view and open,
// saying why in its row and what it wrote under it. A message about a run that is not kept says so in its place and
// offers nothing to press for it. Nothing of the details lies over
// anything else of them, and nothing of the run scrolls sideways, at three widths and a
// phone's, plainly and at whatever look the check is run with.

import { blueprint, loaded } from './behaved.mjs';

/** Each box of what the details hold, to hold that none lies over another. */
const boxes = (where) =>
  where.evaluate((root) =>
    [...root.querySelectorAll(':scope > *')].map((one) => {
      const b = one.getBoundingClientRect();
      return { what: one.className || one.tagName, left: b.left, top: b.top, right: b.right, bottom: b.bottom };
    }),
  );
const crossing = (all) =>
  all.flatMap((a, i) => all.slice(i + 1).filter((b) => a.left < b.right - 1 && b.left < a.right - 1 && a.top < b.bottom - 1 && b.top < a.bottom - 1).map((b) => `${a.what} over ${b.what}`));

export async function failedRun({ page, out, expect, cli, binary }) {
  // The night's steps, and what says the failure: `gone`, where it is said, is the run the message is about in place of the one that failed.
  const night = (name, gone) =>
    blueprint({
      name,
      description: "Runs the night's steps, and says in the channel when one fails.",
      holds: ['channels', 'shell'],
      takes: [
        { name: 'name', kind: 'text', default: name, sentence: 'What the night is called where its failure is said.' },
        { name: 'gone', kind: 'text', default: gone, sentence: 'A run the failure is said to be about in place of its own, or nothing.' },
      ],
      on: {
        went: {
          hears: { on: `${name}.go` },
          steps: [
            ...['first', 'second', 'third'].map((key) => ({ key, do: 'shell', with: { cmd: [binary, 'help'] } })),
            { key: 'onward', do: 'shell', with: { cmd: [binary, '--no-such-flag'] } },
          ],
        },
        slipped: {
          hears: { on: 'run.failed', scope: 'own' },
          steps: [
            {
              key: 'said',
              do: 'channel.post',
              when: ({ heard }) => heard.data.flow !== 'main',
              with: ({ about, heard }) => ({
                channel: 'general',
                body: `${about.name} failed: ${heard.data.reason ?? heard.data.error}`,
                detail: `${heard.data.flow} of ${heard.data.blueprint}: ${heard.data.error}`,
                about_run: about.gone || (heard.source && heard.source.run) || '',
              }),
            },
          ],
        },
      },
    });
  for (const [name, gone] of [['failing', ''], ['forgotten', 'run_1m85442mg8j93j1c']]) {
    await loaded(cli, out, night(name, gone));
    await cli('apply', name);
    await cli('emit', `${name}.go`);
  }
  const inChannel = page.locator('.channel .messages [data-id]');
  const said = inChannel.filter({ hasText: 'failing failed:' });
  await said.waitFor({ timeout: 30_000 });
  await said.hover();
  await said.getByRole('button', { name: 'Details' }).click();
  const details = said.locator('.said-by');
  const open = details.getByRole('button', { name: 'Open the run that failed' });
  await open.waitFor();
  await page.waitForFunction((el) => !el.disabled, await open.elementHandle());
  expect('what was running to be offered still, after the run that failed', (await details.getByRole('button', { name: 'Open what was running' }).count()) === 1);
  const order = await details.locator('button').allInnerTexts();
  expect(`the run that failed offered first, got ${order.join(' | ')}`, order[0] === 'Open the run that failed');
  // The other, about a run that is not kept, says so where it would be pressed.
  const gone = inChannel.filter({ hasText: 'forgotten failed:' });
  await gone.waitFor({ timeout: 30_000 });
  await gone.hover();
  await gone.getByRole('button', { name: 'Details' }).click();
  await gone.locator('.failed-run-gone', { hasText: 'The run that failed is no longer kept.' }).waitFor();
  expect('nothing to press for a run that is not kept', (await gone.getByRole('button', { name: 'Open the run that failed' }).count()) === 0);

  const widths = [
    [1280, 860],
    [900, 860],
    [640, 860],
    [390, 844],
  ];
  for (const [width, height] of widths) {
    await page.setViewportSize({ width, height });
    for (const one of [said, gone]) {
      await one.locator('.said-by').scrollIntoViewIfNeeded();
      const over = crossing(await boxes(one.locator('.said-by')));
      expect(`nothing of a failure's details over anything else at ${width} wide, got ${over.join('; ')}`, over.length === 0);
    }
    await said.locator('.said-by').screenshot({ path: `${out}/failedrun-details-${width}.png` });
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  await said.locator('.said-by').scrollIntoViewIfNeeded();
  // A run's steps in their view All steps, a table, which this part reads (the graph is `rungraph.mjs`'s).
  await page.evaluate(() => localStorage.setItem('client.view.@.@steps', 'All steps'));
  await open.click();

  // The run's page, a tab of its own, its steps one table: the step that failed marked, open, in view, with why and what it wrote.
  const run = page.locator('.pipeline-run');
  await run.waitFor();
  const stage = run.locator('tr[data-row][aria-current="true"]');
  await stage.waitFor();
  const marked = await stage.getAttribute('data-row');
  expect(`the step marked to be the one that failed, got ${marked}`, marked?.endsWith('/onward'));
  expect('only that step marked', (await run.locator('[aria-current]').count()) === 1);
  const why = await stage.locator('td').evaluateAll((cells) => cells.map((one) => one.textContent).join(' '));
  expect(`why it failed said in its row, got "${why}"`, /exited|code|fail/i.test(why));
  expect('its row open as the run is read', (await stage.locator('button.grid-turn').getAttribute('aria-expanded')) === 'true');
  const inside = stage.locator('xpath=following-sibling::tr[1][contains(@class, "grid-within")]');
  await inside.locator('.step-log', { hasText: '--no-such-flag' }).waitFor({ timeout: 15_000 });
  const inView = async () =>
    run.evaluate((root) => {
      const marked = root.querySelector('tr[aria-current]');
      // What the page scrolls in: the nearest part above the row that scrolls.
      let scroller = marked.parentElement;
      while (scroller && !(/(auto|scroll)/.test(getComputedStyle(scroller).overflowY) && scroller.scrollHeight > scroller.clientHeight)) scroller = scroller.parentElement;
      const seen = (scroller ?? document.documentElement).getBoundingClientRect();
      const box = marked.getBoundingClientRect();
      return box.top >= Math.max(seen.top, 0) - 1 && box.bottom <= Math.min(seen.bottom, innerHeight) + 1;
    });
  let seen = await inView();
  for (const until = Date.now() + 10_000; !seen && Date.now() < until; seen = await inView()) await page.evaluate(() => new Promise(requestAnimationFrame));
  expect('the step that failed in view as the run is opened', seen);
  await page.screenshot({ path: `${out}/failedrun-run.png` });
  for (const [width, height] of widths) {
    await page.setViewportSize({ width, height });
    await stage.scrollIntoViewIfNeeded();
    const sideways = await page.evaluate(() => document.scrollingElement.scrollWidth > window.innerWidth || [...document.querySelectorAll('.pipeline-run .step-log')].some((log) => log.scrollWidth > log.clientWidth + 1));
    expect(`nothing of the page nor of a log scrolling sideways at ${width} wide`, !sideways);
    await page.screenshot({ path: `${out}/failedrun-run-${width}.png` });
  }
  await page.setViewportSize({ width: 1280, height: 860 });
  // Back to the channel, as it was: the run's tab closed.
  // The tab is called what the run is of, which may say its version.
  await page.locator('.tab', { has: page.getByText(/^failing run$/) }).locator('.close').click();
  await page.locator('.tab', { has: page.getByText('general', { exact: true }) }).click();
  await page.locator('.channel').waitFor();
}
