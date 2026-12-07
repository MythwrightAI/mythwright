// The gear of a page's head (`src/views/pagehead.tsx`), for the checks
// that go through it. What a page once had buttons of its own for is
// lines of the gear's menu: the tables that sit beside a table, under a
// heading that says Tables, and what can be done to a board. A check
// that used to press such a button presses the gear and then the line.
//
// The menu says what there was when it was opened: a table whose rows were
// not read yet says `being read`, and goes on saying it. So a check that
// holds how many rows each has waits for the thing on the page that the
// rows put there, or asks `tablesRead`, which opens the menu as a person
// would who found it too soon: again.
//
// A line pressed whose menu is not put away in time says what the page held
// then: its menus, what had the keyboard, each press and menu that came or
// went, and each time the page's thread was held. That the menu "never
// closed" was once a page that answered nothing for twenty seconds once the
// line was pressed (a column's width rounded up into itself, `windowed.tsx`).

import { BAND } from './drawer.mjs';

/** The gear of the page's head. A table in the drawer has none. */
export const gearOf = (page) => page.locator('.view-head .head-acts').getByRole('button', { name: 'More for this page', exact: true }).first();

/** The menu the gear opens: a column's menu is a menu too, and is not this one. */
export const menuOf = (page) => page.locator('.row-menu');

/** Opens the gear's menu, by a press or by a touch (`tap`), and hands the menu back. */
export async function openGear(page, how = 'click') {
  await gearOf(page)[how]();
  await menuOf(page).waitFor();
  return menuOf(page);
}

/** What each line of the menu says: its name and the faint words after it, without the drawing before it; or what it only says. */
export const linesOf = (page) =>
  menuOf(page)
    .locator('button, .menu-said')
    .evaluateAll((all) => all.map((one) => (one.matches('button') ? [...one.querySelectorAll('.truncate, .hint')].map((part) => part.textContent).join(' ') : one.textContent).replace(/\s+/g, ' ').trim()));

/** The lines under the heading Tables in the open menu, each by its name and how many rows it has; none where there is no heading. */
export const tablesOf = (page) =>
  menuOf(page).evaluate((box) => {
    const all = [...box.children];
    const at = all.findIndex((one) => one.matches('.menu-said') && one.textContent.trim() === 'Tables');
    if (at < 0) return [];
    const under = [];
    for (const one of all.slice(at + 1)) {
      // They end at the first line of another kind of thing, or at something that is only said.
      if (!one.matches('button') || one.classList.contains('apart')) break;
      under.push([...one.querySelectorAll('.truncate, .hint')].map((part) => part.textContent).join(' ').replace(/\s+/g, ' ').trim());
    }
    return under;
  });

/**
 * Opens the gear's menu once every table beside this one has been read,
 * and hands back what is under Tables. Opened sooner, a line says
 * `being read`: it is put away and opened again, a frame later.
 */
export async function tablesRead(page, how = 'click') {
  for (let tries = 0; ; tries += 1) {
    await openGear(page, how);
    const tables = await tablesOf(page);
    if (!tables.some((one) => / being read$/.test(one))) return tables;
    if (tries > 300) throw new Error(`the tables beside this one were never read: ${tables.join(' | ')}`);
    await page.keyboard.press('Escape');
    await menuOf(page).waitFor({ state: 'detached' });
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  }
}

/** Presses a line of the gear's menu, found by its name, and waits for the menu to be put away. */
export async function gearLine(page, name, how = 'click') {
  const menu = await openGear(page, how);
  await page.evaluate(heard);
  try {
    await menu.getByRole('menuitem', { name })[how]();
    await menu.waitFor({ state: 'detached' });
  } catch (error) {
    if (error?.name !== 'TimeoutError') throw error;
    const held = await page.evaluate(said).catch((why) => `the page could not be asked: ${why.message}`);
    throw new Error(`expected ${name} to be pressed and the gear's menu put away: ${error.message.split('\n')[0]}; ${held}`);
  }
}

/** Has the page note each press, each menu that comes or goes and each time its thread was held, from now, for `said` to tell. */
function heard() {
  window.gearSince = performance.now();
  // What notes is put on the page once, and begins again each time.
  if (window.gearHeard) return void (window.gearHeard.length = 0);
  const notes = (window.gearHeard = []);
  const at = () => window.gearSince;
  const of = (one) => (one instanceof Element ? `${one.tagName.toLowerCase()}${one.className && typeof one.className === 'string' ? `.${one.className.trim().split(/\s+/).join('.')}` : ''}${one.getAttribute('aria-label') ? `[${one.getAttribute('aria-label')}]` : ''} "${(one.textContent ?? '').trim().slice(0, 40)}"` : String(one));
  const note = (what) => notes.push(`${Math.round(performance.now() - at())}ms ${what}`);
  for (const kind of ['pointerdown', 'click']) window.addEventListener(kind, (event) => note(`${kind} on ${of(event.target)} at ${Math.round(event.clientX)},${Math.round(event.clientY)}`), true);
  new MutationObserver((changes) => {
    for (const change of changes) {
      for (const one of change.addedNodes) if (one instanceof Element && one.matches('.row-menu')) note(`a menu came: ${of(one)}`);
      for (const one of change.removedNodes) if (one instanceof Element && one.matches('.row-menu')) note(`a menu went: ${of(one)}`);
    }
  }).observe(document.body, { childList: true, subtree: true });
  // A page whose thread is held answers nothing, the browser's own questions included.
  try {
    new PerformanceObserver((list) => list.getEntries().forEach((one) => note(`the page was busy ${Math.round(one.duration)}ms from ${Math.round(one.startTime - at())}ms`))).observe({ type: 'longtask' });
  } catch {
    // A browser that says nothing of long tasks.
  }
}

/** What the page holds once the gear's menu was not put away: the menus, what has the keyboard, and what it heard since `heard`. */
function said() {
  const box = (one) => {
    const { left, top, right, bottom } = one.getBoundingClientRect();
    return `${Math.round(left)},${Math.round(top)} to ${Math.round(right)},${Math.round(bottom)}`;
  };
  const menus = [...document.querySelectorAll('.row-menu')].map((one) => `[${one.getAttribute('aria-label')} at ${box(one)}: ${[...one.children].map((line) => `${line.textContent.replace(/\s+/g, ' ').trim()} (${box(line)})`).join(' | ')}]`);
  const focused = document.activeElement;
  return `the page holds ${menus.length} menu(s) ${menus.join(' ')}; the keyboard is on ${focused?.tagName} "${(focused?.getAttribute('aria-label') ?? focused?.textContent ?? '').trim().slice(0, 40)}"; heard since the menu was open: ${(window.gearHeard ?? []).join('; ') || 'nothing'}`;
}

/** The buttons of the page's head, each by what it is called: none of them is for its tables or, on a board, its tools. */
export const headButtons = (page) =>
  page
    .locator('.view-head')
    .first()
    .locator('button')
    .evaluateAll((all) => all.map((one) => (one.getAttribute('aria-label') ?? one.textContent).replace(/\s+/g, ' ').trim()));

// A table's, a library's and a board's page have no gear: what it held is the list of the Tools panel beside the page,
// Details (`src/views/tabledetails.tsx`), each group's heading over its lines, the view's settings first. A line with
// more opens a part of the panel in the list's place, with the way back at the panel's head. A check that pressed a line
// of such a page's gear opens the panel at its list and presses the line there (`detailLine`). The panel stays open, as
// it does for a person, and says what is so as it changes: a table beside it says how many rows it has once they are
// read, with no opening again.

/** The Tools panel beside the page in front. */
export const toolsOf = (page) => page.locator('.view .table-with > .table-tools').first();

/** The panel's list. */
export const detailsPart = (page) => toolsOf(page).locator('.table-details');

/** The part of the panel that shows in the list's place, where one does. */
export const partOf = (page) => toolsOf(page).locator('.table-tools-body.tools-at-part');

/** Opens the Tools panel beside the page where it is not open, by the button at the end of its head, and goes back to its list. */
async function toList(page, how) {
  const panel = toolsOf(page);
  // The head's gear, or over the drawer while a drawer is open beside the page (card 1013).
  if ((await panel.count()) === 0) await page.locator(`.view .view-head .head-acts, ${BAND} > .head-acts`).getByRole('button', { name: 'Page settings', exact: true }).first()[how]();
  await page.locator('.view .table-with > .table-tools[data-rest]').first().waitFor();
  for (let tries = 0; (await panel.locator('.tools-back').count()) > 0; tries += 1) {
    if (tries > 8) throw new Error('expected the way back to bring the Tools panel to its list');
    await panel.locator('.tools-back')[how]();
  }
}

/** Opens the Tools panel beside the page at its list, Details, by a press or a touch, and hands the list back. */
export async function openDetails(page, how = 'click') {
  await toList(page, how);
  await detailsPart(page).waitFor();
  return detailsPart(page);
}

/** Opens the panel at a line of its list that opens a part, found by its name, and hands back the part. */
export async function openPart(page, name, how = 'click') {
  const list = await openDetails(page, how);
  await list.locator('.table-detail[data-line]').filter({ has: page.locator('.truncate', { hasText: name }) }).first()[how]();
  await partOf(page).waitFor();
  return partOf(page);
}

/**
 * Opens the panel at its Layout line, and hands back what that holds: the ways the view can be laid out and that way's
 * options. A page with a Tools panel has no Layout button in its head (`views/laid.tsx`); a table in the drawer has no
 * panel, and keeps the button.
 */
export async function openLayout(page, how = 'click') {
  await openPart(page, /^Layout$/, how);
  const part = partOf(page).locator('.layout-panel');
  await part.waitFor();
  return part;
}

/** Opens the panel at Property visibility: the switches of the columns a view shows, or what a board's cards say. */
export async function openProperties(page, how = 'click') {
  await openPart(page, /^Property visibility$/, how);
  const part = partOf(page).locator('.layout-panel');
  await part.waitFor();
  return part;
}

/** Opens the panel at Group: a line to choose for each thing the view's rows can be gathered by, and None. */
export async function openGroup(page, how = 'click') {
  await openPart(page, /^Group$/, how);
  const part = partOf(page).getByRole('radiogroup', { name: 'Group by' });
  await part.waitFor();
  return part;
}

/** Opens the panel at a board's Card types. */
export async function openTypes(page, how = 'click') {
  return openPart(page, /^Card types$/, how);
}

/** Each group of the list by its heading, with what each of its lines says: its name and the faint words at its end, or what it only says. */
export const detailGroups = (page) =>
  detailsPart(page).evaluate((part) =>
    [...part.querySelectorAll('.tools-group')].map((group) => ({
      heading: group.dataset.heading,
      lines: [...group.querySelector('.table-details-lines').children].map((one) => (one.matches('.table-detail') ? [...one.querySelectorAll('.truncate, .hint')].map((bit) => bit.textContent).join(' ') : one.textContent).replace(/\s+/g, ' ').trim()),
    })),
  );

/** What every line of the list says, in order, with no headings. */
export const detailLines = async (page) => (await detailGroups(page)).flatMap((group) => group.lines);

/** What is under Tables in the list, each by its name and how many rows it has, once every one of them was read. */
export async function detailTables(page, how = 'click') {
  await openDetails(page, how);
  for (let tries = 0; ; tries += 1) {
    const tables = (await detailGroups(page)).find((group) => group.heading === 'Tables')?.lines ?? [];
    if (!tables.some((one) => / being read$/.test(one))) return tables;
    if (tries > 300) throw new Error(`the tables beside this one were never read: ${tables.join(' | ')}`);
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  }
}

/** Presses a line of the list, found by its name (and the words at its end), with the panel opened at its list first. */
export async function detailLine(page, name, how = 'click') {
  const part = await openDetails(page, how);
  await part.locator('.table-detail').filter({ has: page.locator('.truncate', { hasText: name }) }).first()[how]();
}

/** Puts the Tools panel away where it is open, by its close button or, where it lies over the page, the way back at its head (from its list). */
export async function closeTools(page, how = 'click') {
  const panel = toolsOf(page);
  if ((await panel.count()) === 0) return;
  if ((await panel.getByRole('button', { name: 'Close the tools panel' }).count()) === 0) await toList(page, how);
  await panel.getByRole('button', { name: /^(Close the tools panel|Back to the table)$/ })[how]();
  await panel.waitFor({ state: 'detached' });
  await page.locator('.table-tools-leaving').waitFor({ state: 'detached' });
}
