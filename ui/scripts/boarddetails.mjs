// The board's Details, as `head.mjs` holds them: that check's own part for
// what a board once had two buttons for, and then a gear, in a file of its
// own because the check was at its limit of lines. It starts no daemon and
// no browser: it is handed the page `head.mjs` has open on Shop's board (a
// board with one table, `extras`, beside it and one row in that), where its
// pictures go, and how that check says what it expected.
//
// The board's head has no gear and no button for its tables or its tools:
// what the gear held is the list of the Tools panel beside it, Details,
// which stands from the top of the page's area. Its groups are in one order,
// each a heading over its lines: the view's settings, the board's own (what
// declares it, its properties, what acts on it, its cards in the Trash),
// what is written out and read in, its tables with how many rows each has,
// its tools with a word on what each does, what its project runs and
// measures, and when it was changed; no Copy link but the view's (the
// page's is the head's). Every line is inside the panel, none over another
// and none cut short; the head and the board beside it move nothing as a
// line is pressed and what it opened put away. A table opens in the drawer,
// each tool does what it says, and the Layout line lays the board out. Then
// the same at each width `head.mjs` goes through, and on a phone.
import { drawerAtRest } from './drawer.mjs';
import { detailGroups, detailLine, detailsPart, detailTables, headButtons, openDetails, openLayout, openProperties, toolsOf } from './gear.mjs';

/** Everything of the head and of the board under it, by its boxes. */
const still = (page) =>
  page
    .locator('.split')
    .first()
    .evaluate((split) =>
      [...split.querySelectorAll('.view-head *, .board, .column, .card')]
        .map((one) => {
          const at = one.getBoundingClientRect();
          const box = [at.left, at.top, at.width, at.height].map((figure) => Math.round(figure * 10) / 10).join(',');
          return `${one.tagName.toLowerCase()}${[...one.classList].map((name) => `.${name}`).join('')}@${box}`;
        })
        .join(' '),
    );

/** What of the head and the board is not where it was, for a check that finds something moved. */
const moved = (before, now) => {
  const [was, is] = [before.split(' '), now.split(' ')];
  const differ = is.flatMap((one, at) => (one === was[at] ? [] : [`${was[at] ?? 'nothing'} → ${one}`]));
  return `${was.length} then ${is.length} boxes; ${differ.slice(0, 6).join('; ')}`;
};

/** Whether the head's buttons have no gear of its own lines and none for a board's tables or its layout, and one gear, Page settings, which opens the panel beside it. */
const onlyThePanel = (buttons) => !buttons.some((one) => /^(Its tables|Layout|More for this page)/.test(one)) && buttons.filter((one) => /^Page settings/.test(one)).length === 1;

/** Each group as a line of words: its heading, and what its lines say. */
const said = async (page) => (await detailGroups(page)).map((group) => `${group.heading}: ${group.lines.join(' | ')}`);

/** The Details by their boxes: in the window, from the top of the page's area, every line inside the panel, none over another, none cut short. */
async function framed(page, expect, where) {
  const got = await page.evaluate(() => {
    const panel = document.querySelector('.view .table-with > .table-tools');
    const view = panel.closest('.view');
    const head = view.querySelector('.split > .view-head');
    const box = (one) => {
      const at = one.getBoundingClientRect();
      return { left: at.left, right: at.right, top: at.top, bottom: at.bottom };
    };
    const edge = box(panel);
    const lines = [...panel.querySelectorAll('.table-details .tools-name, .table-details .tools-heading, .table-details .table-details-lines > *')].map((one) => ({
      ...box(one),
      is: one.textContent.replace(/\s+/g, ' ').trim().slice(0, 40),
      cut: [...one.querySelectorAll('.truncate, .hint')].filter((part) => part.scrollWidth > part.clientWidth + 0.5).map((part) => part.textContent),
    }));
    return { view: box(view), panel: edge, head: box(head), lines, window: { width: window.innerWidth, height: window.innerHeight } };
  });
  const told = JSON.stringify({ view: got.view, panel: got.panel, head: got.head });
  expect(`the panel to be in the window ${where}: ${told}`, got.panel.left >= -0.5 && got.panel.right <= got.window.width + 0.5);
  // Where the window is a phone's width it lies over the page, the whole screen, as the drawer does there.
  const over = got.panel.left <= 0.5 && got.panel.right >= got.window.width - 0.5 && got.panel.top <= 0.5;
  expect(`the panel to stand from the top of the page's area to its foot, or to have the screen ${where}: ${told}`, over || (Math.abs(got.panel.top - got.view.top) <= 0.5 && Math.abs(got.panel.bottom - got.view.bottom) <= 0.5));
  expect(`the head's row to end before the panel ${where}: ${told}`, over || got.head.right <= got.panel.left + 0.5);
  for (const [nth, one] of got.lines.entries()) {
    expect(`"${one.is}" of the Details to be inside the panel ${where}: ${JSON.stringify(one)} in ${JSON.stringify(got.panel)}`, one.left >= got.panel.left - 0.5 && one.right <= got.panel.right + 0.5);
    expect(`"${one.is}" of the Details to say all of its words ${where}: ${JSON.stringify(one.cut)} are cut short`, one.cut.length === 0);
    for (const other of got.lines.slice(nth + 1)) {
      const over = one.left < other.right - 0.5 && other.left < one.right - 0.5 && one.top < other.bottom - 0.5 && other.top < one.bottom - 0.5;
      expect(`"${one.is}" and "${other.is}" of the Details not to lie over each other ${where}`, !over);
    }
  }
}

/** The board's Details at the usual width: its groups, their boxes, and what each line does. */
export async function boardDetails({ page, out, expect }) {
  // Its one Tools button opens the panel beside it (`tabletools.mjs`), whose Details hold what can be done to it.
  expect(`the board's head to have no gear and no button for its tables or its layout, and one gear, Page settings, for its panel; got ${(await headButtons(page)).join(' | ')}`, onlyThePanel(await headButtons(page)));
  await page.locator('.column').first().waitFor();
  // The table beside the board has been read by the time its line says how many rows it has.
  const tables = await detailTables(page);
  expect(`the board's tables in its Details, each with how many rows it has, got ${tables.join(' | ')}`, tables.join(' | ') === 'Extras 1 extra | Kinds 4 kinds | Releases no releases yet');
  await page.locator('.table-details .tools-group[data-heading="Last edited"]').waitFor();
  const groups = await said(page);
  const at = (heading) => groups.findIndex((one) => one.startsWith(`${heading}:`));
  expect(
    `the board's Details in their order: the view's settings, the board's, its data, tables and tools, what its project runs and measures, and when it was changed, with no Copy link but the view's; got ${groups.join(' || ')}`,
    at('View settings') === 0 &&
      at('View settings') < at('Board settings') &&
      at('Board settings') < at('Data') &&
      at('Data') < at('Its tables') &&
      at('Its tables') < at('Board') &&
      at('Board') < at('Activity') &&
      at('Activity') === groups.length - 2 &&
      groups[at('Board')] === 'Board: Add a card to backlog | Add a column after done | Arrange the columns | Change their order, or take one away.' &&
      groups[at('Activity')] === 'Activity: Activity of Shop | Measurements of Shop' &&
      /^Last edited: /.test(groups.at(-1)) &&
      /^Board settings: (Card types \| )?Edit properties \d+ properties \| Automations \| View archived cards$/.test(groups[at('Board settings')]) &&
      !groups.some((one) => /Copy link(?! to view)/.test(one)),
  );
  // Every line that is pressed has a drawing before it.
  const part = detailsPart(page);
  expect('every line that is pressed to have a drawing before it', (await part.locator('button.table-detail').count()) === (await part.locator('button.table-detail > .table-detail-mark').count()));
  await framed(page, expect, "on the board's page");
  await page.screenshot({ path: `${out}/head-03-details-of-the-board.png` });
  const before = await still(page);

  // A table beside it opens in the drawer, which has a head of its own and none of a page's.
  await detailLine(page, /^Extras/);
  const drawer = drawerAtRest(page);
  await drawer.locator('.sits-table table.grid').waitFor();
  expect('nothing of the right of a head in the drawer', (await drawer.locator('.head-acts').count()) === 0);
  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached' });

  // Its layout is the line Layout: the board laid out as a table there, its columns' switches under Property
  // visibility, and back.
  const settings = await openLayout(page);
  expect('the board to be laid out as a board under Layout', (await settings.getByRole('radio', { checked: true }).innerText()).trim() === 'Board');
  await settings.getByRole('radio', { name: 'Table' }).click();
  await page.locator('.view .table-main table.grid').waitFor();
  await (await openProperties(page)).getByRole('group', { name: 'Columns shown' }).waitFor();
  await (await openLayout(page)).getByRole('radio', { name: 'Board' }).click();
  await page.locator('.column').first().waitFor();

  // Each tool does what it says: a card is added in the drawer, in a form that stands in the board's first column
  // with its title having the keyboard, and the columns are asked about, with the caret where a new one is typed
  // when one is to be added and nothing being typed when they are arranged.
  await newCards({ page, expect });
  for (const [name, typing] of [[/^Add a column/, true], [/^Arrange the columns/, false]]) {
    await detailLine(page, name);
    const asked = page.getByRole('dialog');
    await asked.getByRole('heading', { name: "The board's columns" }).waitFor();
    // What is offered there lies over the dialog's buttons; Escape puts it away, and only it.
    if (typing) {
      await asked.getByText('Select an option or create one').waitFor();
      await page.keyboard.press('Escape');
      await asked.getByText('Select an option or create one').waitFor({ state: 'detached' });
    } else expect('nothing to be typed where the columns are only arranged', (await asked.getByText('Select an option or create one').count()) === 0);
    await asked.getByRole('button', { name: 'Cancel', exact: true }).click();
    await asked.waitFor({ state: 'detached' });
  }
  await openDetails(page);
  const after = await still(page);
  expect(`the board and its head to be as they were once each tool has been put away: ${moved(before, after)}`, after === before);
}

/**
 * A card being added, on a board laid out as a board. No column has a `+`: adding one is the board's own
 * action, Add card, at the right of the row its views are on, opposite them. It and the Details' line open a new
 * card's form in the drawer, standing in the board's first column, and nothing is written in a column itself.
 * Escape and Cancel put the form away and add nothing, and what was written is not there the next time. It
 * adds no card: the board is left as it was found.
 */
async function newCards({ page, expect }) {
  const drawer = drawerAtRest(page);
  const form = drawer.getByRole('form', { name: 'New card', exact: true });
  const title = form.getByLabel('Title', { exact: true });
  const standing = () => form.getByRole('combobox', { name: /^Column/ }).inputValue();
  const cards = () => page.locator('.board .card').count();
  const columns = await page.locator('.board .column').evaluateAll((all) => all.map((one) => one.dataset.column));
  const had = await cards();

  await detailLine(page, /^Add a card/);
  await drawer.getByRole('heading', { name: 'New card', exact: true }).waitFor();
  await title.waitFor();
  expect(`a card added from the Details to stand in the board's first column, ${columns[0]}; got ${await standing()}`, (await standing()) === columns[0]);
  expect('the title of a new card to have the keyboard', await title.evaluate((one) => one === document.activeElement));
  expect('nothing to be written in a column itself where a card is added', (await page.locator('.board .column input').count()) === 0);
  expect('a card that is not one yet to have nothing said on it, and no way to delete it', (await drawer.getByRole('tab').count()) === 0 && (await drawer.getByRole('button', { name: 'Delete', exact: true }).count()) === 0);
  await title.fill('Never added');
  await title.press('Escape');
  await drawer.waitFor({ state: 'detached' });
  expect(`Escape to add nothing: ${had} cards before it, ${await cards()} after`, (await cards()) === had);

  // No column has a `+` of its own: what its head holds to press is the mark for what is set up for it, where there is one.
  const plusses = await page.locator('.board .column-head button').evaluateAll((all) => all.filter((one) => /^Add a card/.test(one.getAttribute('aria-label') ?? '') || one.textContent.trim() === '+').length);
  expect(`no column of the board to have a + that adds a card, got ${plusses}`, plusses === 0);
  // The board's own action: at the right of the row its views are on, the views at its left, on one line while they fit.
  const act = page.locator('.view-head .board-acts').getByRole('button', { name: 'Add card', exact: true });
  const [row, tabs, at] = [await page.locator('.view-head .view-bar').boundingBox(), await page.locator('.view-head .view-bar > .view-tabs').boundingBox(), await act.boundingBox()];
  expect(`Add card to be at the right of the views' row and the views at its left: ${JSON.stringify(at)} and ${JSON.stringify(tabs)} in ${JSON.stringify(row)}`, Math.abs(row.x + row.width - (at.x + at.width)) <= 1 && Math.abs(tabs.x - row.x) <= 1 && at.x >= tabs.x + tabs.width);
  expect(`Add card to be on the views' own line while they fit beside it: ${JSON.stringify(at)} beside ${JSON.stringify(tabs)}`, at.y < tabs.y + tabs.height && tabs.y < at.y + at.height);
  await act.click();
  await title.waitFor();
  expect(`a card added from Add card to stand in the board's first column, ${columns[0]}; got ${await standing()}`, (await standing()) === columns[0]);
  expect('the title of a card added from Add card to have the keyboard', await title.evaluate((one) => one === document.activeElement));
  expect(`what was written in a form that was put away not to be in the next; got ${await title.inputValue()}`, (await title.inputValue()) === '');
  await title.fill('Never added either');
  await form.getByRole('button', { name: 'Cancel', exact: true }).click();
  await drawer.waitFor({ state: 'detached' });
  expect(`Cancel to add nothing: ${had} cards before it, ${await cards()} after`, (await cards()) === had && (await page.locator('.board .card', { hasText: 'Never added' }).count()) === 0);
}

/** The board's Details at whatever width the page is: from the top of the page's area, in the window, each line whole. */
export async function boardDetailsAt({ page, out, expect }, where, pictured = false) {
  await page.locator('.column').first().waitFor();
  await openDetails(page);
  const groups = await said(page);
  expect(`the board's Details to hold its tables and its tools ${where}, got ${groups.join(' || ')}`, groups.some((one) => one.startsWith('Its tables: ')) && groups.some((one) => one.startsWith('Board: Add a card to backlog')));
  await framed(page, expect, `on the board ${where}`);
  if (pictured) await page.screenshot({ path: `${out}/head-10-narrow-board-details.png` });
}

/** The board's Details on a phone, by touch: over the page, on the screen, its lines whole, and put away by the way back at its head. */
export async function boardDetailsOnPhone({ page, out, expect }) {
  const room = page.viewportSize();
  await page.locator('.column').first().waitFor();
  expect(`a phone's head of the board to have no gear and no button for its tables or its layout, and one gear, Page settings, for its panel; got ${(await headButtons(page)).join(' | ')}`, onlyThePanel(await headButtons(page)));
  await openDetails(page, 'tap');
  const at = await toolsOf(page).boundingBox();
  expect(`the panel to have the screen on a phone: ${JSON.stringify(at)}`, at.x <= 0.5 && at.x + at.width >= room.width - 0.5);
  const groups = await said(page);
  expect(`a phone's Details of the board to hold its tables and its tools, got ${groups.join(' || ')}`, groups.some((one) => one.startsWith('Its tables: Extras')) && groups.some((one) => one.startsWith('Board: Add a card')));
  const cut = await detailsPart(page).locator('.truncate, .hint').evaluateAll((all) => all.filter((one) => one.scrollWidth > one.clientWidth + 0.5 || one.getBoundingClientRect().right > window.innerWidth + 0.5).map((one) => one.textContent));
  expect(`every line of the Details whole on a phone, got ${cut.join(' | ')} cut short`, cut.length === 0);
  await page.screenshot({ path: `${out}/head-11-phone-board-details.png` });
  await toolsOf(page).getByRole('button', { name: 'Back to the table' }).tap();
  await toolsOf(page).waitFor({ state: 'detached' });
}
