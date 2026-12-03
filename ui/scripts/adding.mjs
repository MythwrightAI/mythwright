// How a check comes to the one dialog that adds to a channel: as a person
// does, by the participants in the channel's head and the line at the foot
// of the list they open (`Participants` in `src/views/participants.tsx`).
// The line says what may be added (`lineCalled` in `src/memberadded.ts`),
// so it is found by where it is and not by its words.

/** The dialog the line opens, once it is open, at either step: what to add, or the form of what was picked (card 829). */
export const addingDialog = (page) => page.locator('.modal.add-member');

/** The titles of the lines the dialog's first step lists, in order. */
export const linesListed = (dialog) => dialog.locator('.pick-lines .pick-line strong').allTextContents();

/**
 * Picks the line whose title begins `title` in the dialog's first step (the agent's two ways are `An agent run here`
 * and `An agent from outside`), going back to the list first where a form is showing, and waits for its form.
 */
export async function pickLine(dialog, title) {
  const back = dialog.locator('.fill-head .fill-back');
  if ((await dialog.locator('.pick-lines').count()) === 0 && (await back.count())) await back.click();
  await dialog.locator('.pick-line', { has: dialog.page().locator('strong', { hasText: new RegExp(`^${title}`) }) }).first().click();
  await dialog.locator('.fill-form:not([hidden])').waitFor();
}

/** The line that adds somebody, in the list of who is in the channel showing, once that list is open. */
export const addLine = (page) => page.getByRole('menu', { name: 'Participants' }).locator('.people-add');

/**
 * Opens the list of who is in the channel showing and presses the line at its foot, by a finger where `tap` is said,
 * and hands back the dialog it opened, open.
 */
export async function openAdding(page, { tap = false } = {}) {
  const press = (locator) => (tap ? locator.tap() : locator.click());
  await press(page.locator('.channel > .split > .view-head').getByRole('button', { name: /participants?$/ }));
  await press(addLine(page));
  const dialog = addingDialog(page);
  await dialog.waitFor();
  return dialog;
}

/** The form showing in the dialog's second step: those picked before and gone back from are kept, hidden. */
export const shownForm = (dialog) => dialog.locator('.fill-form:not([hidden])');

/** Opens what an agent may do in the channel in the form showing, folded until opened (card 829). */
export async function unfoldMay(dialog) {
  const folded = shownForm(dialog).locator('details.add-agent-may');
  if ((await folded.count()) && !(await folded.evaluate((one) => one.open))) await folded.locator('summary').click();
}
