// The gear of a page's head (`src/views/pagehead.tsx`), for the checks
// that go through it. What a page once had buttons of its own for is
// lines of the gear's menu: the tables that sit beside a table, under a
// heading that says Its tables, and what can be done to a board. A check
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

/** The lines under the heading Its tables in the open menu, each by its name and how many rows it has; none where there is no heading. */
export const tablesOf = (page) =>
  menuOf(page).evaluate((box) => {
    const all = [...box.children];
    const at = all.findIndex((one) => one.matches('.menu-said') && one.textContent.trim() === 'Its tables');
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
 * and hands back what is under Its tables. Opened sooner, a line says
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
