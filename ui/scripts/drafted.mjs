// A view's draft, done with as a person does (card 1113, `views/drafted.tsx`): Reset or Save for everyone pressed on its
// line where the row of tools has room for it, and else from the menu of the … it is folded into.

/** Presses `word` (Reset, Save for everyone) of the draft of the view showing on `page`. */
export async function draftDo(page, word) {
  const draft = page.locator('.view:not([data-away]) .view-drafted').first();
  await draft.waitFor();
  const more = draft.locator('.view-draft-more');
  if ((await more.count()) === 0) return draft.getByRole('button', { name: word, exact: true }).click();
  await more.click();
  await page.locator('.row-menu').getByRole('menuitem', { name: word, exact: true }).click();
}
