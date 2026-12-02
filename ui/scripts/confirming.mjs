// Answers the page's "Confirm it's you" (`views/elevated.tsx`), as a person
// does, for a check whose page was refused something held only while
// elevated (`people::elevated`): with the password, or, where `cli` is given
// (a function that runs the built program with the check's own settings and
// `--url`), by running `elevate <code>` with the code the page shows, as a
// terminal on that machine would. Nothing of the product is turned off for
// a check: it confirms as anybody would.

/** Waits for the dialog on `page`, answers it, and waits for it to close. */
export async function confirmItsYou(page, { password, cli } = {}) {
  const dialog = page.locator('.elevate-ask');
  await dialog.getByRole('heading', { name: "Confirm it's you" }).waitFor();
  if (cli) {
    const terminal = dialog.getByRole('button', { name: 'Use a terminal instead' });
    if (await terminal.count()) await terminal.click();
    const code = dialog.locator('.elevate-terminal .code-box');
    await code.waitFor();
    const said = (await code.innerText()).trim().split(/\s+/);
    await cli('elevate', said.at(-1));
  } else {
    await dialog.getByLabel('Password').fill(password ?? 'correct horse');
    await dialog.getByRole('button', { name: 'Confirm', exact: true }).click();
  }
  await dialog.waitFor({ state: 'detached' });
}
