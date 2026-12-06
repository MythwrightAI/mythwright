// Settings at one of its sections (card 984): its list down the left, or on a narrow window its menu at the top.
export async function settingsAt(page, section) {
  await page.getByRole('heading', { name: 'Settings', level: 1 }).waitFor();
  const item = page.locator(`.settings-nav [data-section="${section}"]`);
  if (await item.isVisible()) await item.click();
  else await page.locator('.settings-menu select').selectOption(section);
  await page.locator(`.settings-shown[data-section="${section}"]`).waitFor();
}
