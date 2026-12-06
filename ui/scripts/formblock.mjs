// A form on a page (card 926, F8): a table block laid out as a form, naming the form by its id, drawn through the form
// and sent from the page.
//
//   DAEMON=../target/debug/factory node scripts/formblock.mjs [out-dir]
//
// Ada shares a form of Shop's private table of salaries, which has no page row, and lets Theo alone send it; she
// writes a page of Shop holding it (`layout: form`, `form: <id>`, naming no table and no page's row). Theo opens the
// page: the form is drawn on it, he sends it from there, and the thanks are said there; one row is added, and the
// table stays kept from him. Uma, a member it does not name, opens the page: "A form that is not yours to send",
// nothing of the table's name anywhere on it, and the door answers her 404; a key is told the same. The `/` menu
// offers the form to Ada as Form: <title>, beside the design library's Site form. Each drawn with nothing over
// anything, in the scheme `SCHEME` says (dark unless it says light).
import { resolve } from 'node:path';
import { pageCrowded } from './crowded.mjs';
import { browsing, expect, factory, shared } from './formrig.mjs';

const out = resolve(process.argv[2] ?? 'shots');
const scheme = process.env.SCHEME ?? 'dark';
const { url, cli, asked, theo, tokens, stop } = await factory('formblock', out);

let failed = null;
try {
  const id = await shared(asked, 'salaries', 'Ask', {
    title: 'Tell us your figure',
    questions: [
      { field: 'name', ask: 'Your name', required: true },
      { field: 'figure', ask: 'What you would like' },
    ],
    thanks: 'Thank you: HR has it.',
  });
  const let_in = await asked('PUT', `/forms/shop/salaries/${id}/senders`, { senders: [theo] });
  expect(`Theo alone let in, got ${let_in.status}`, let_in.status === 200);
  const made = async (...args) => (await cli('page', 'make', ...args)).stdout.match(/@-topics-\d+/)[0];
  const contact = await made('Pay', '--project', 'shop', '--body', `Tell HR.\n\n\`\`\`table\nlayout: form\nform: ${id}\n\`\`\``);

  // ── Theo, whom the form names: drawn and sent from the page ───────────────
  const problems = [];
  const { browser, page } = await browsing(url, 'theo@example.com', problems);
  await page.goto(`${url}/topic/${encodeURIComponent(contact)}`);
  const block = page.locator(`.form-block[data-form-block="${id}"]`);
  await block.locator('form.form-fill').waitFor();
  expect('the form drawn on the page', (await block.locator('.form-title').innerText()) === 'Tell us your figure');
  const wrong = await pageCrowded(page, '.topic-article');
  expect(`nothing of the page over anything else: ${wrong.join('; ')}`, wrong.length === 0);
  await page.screenshot({ path: `${out}/formblock-01-page-${scheme}.png` });
  await block.locator('#form-q-name').fill('Theo');
  await block.locator('#form-q-figure').fill('52000');
  await block.getByRole('button', { name: 'Send', exact: true }).click();
  await block.locator('.form-sent', { hasText: 'Thank you: HR has it.' }).waitFor();
  await page.screenshot({ path: `${out}/formblock-02-sent-${scheme}.png` });
  const rows = (await asked('GET', '/collections/shop/salaries/records')).body.records;
  expect(`one row sent from the page, got ${rows.length}`, rows.length === 1 && rows[0].data.name === 'Theo');
  const kept = await page.evaluate(async () => (await fetch('/api/collections/shop/salaries/records', { credentials: 'same-origin' })).status);
  expect(`the table kept from Theo, got ${kept}`, kept !== 200);
  await browser.close();

  // ── Uma, whom it does not name: only that it is not hers to send ──────────
  const uma = await browsing(url, 'uma@example.com', problems);
  await uma.page.goto(`${url}/topic/${encodeURIComponent(contact)}`);
  const missing = uma.page.locator(`.form-block[data-form-block="${id}"] .form-missing`);
  await missing.waitFor();
  expect(`the miss said, got ${await missing.innerText()}`, (await missing.innerText()) === 'A form that is not yours to send');
  const words = await uma.page.locator('body').innerText();
  expect('nothing of the table on her page', !words.includes('salaries') && !words.includes('Tell us your figure'));
  await uma.page.screenshot({ path: `${out}/formblock-03-not-hers-${scheme}.png` });
  await uma.browser.close();
  const door = await asked('GET', `/forms/shop/${id}`, undefined, tokens.uma);
  expect(`the door a 404 to Uma, got ${door.status}`, door.status === 404 && !JSON.stringify(door.body).includes('salaries'));
  // A key is nobody a form lets in: the same.
  const key = JSON.parse((await cli('key', 'reader', '--scope', 'records', '--json')).stdout).token;
  const keyed = await asked('GET', `/forms/shop/${id}`, undefined, key);
  expect(`a key told the miss, got ${keyed.status}`, keyed.status === 404 && !JSON.stringify(keyed.body).includes('salaries'));

  // ── The `/` menu offers the form beside the site's ────────────────────────
  const own = await browsing(url, 'ada@example.com', problems);
  await own.page.goto(`${url}/topic/${encodeURIComponent(contact)}`);
  const doc = own.page.locator('.topic-post .writer .ProseMirror');
  await doc.locator(':scope > p', { hasText: 'Tell HR.' }).click();
  await own.page.keyboard.press('End');
  await own.page.keyboard.press('Enter');
  await own.page.keyboard.type('/form');
  await own.page.getByText('Form: Tell us your figure', { exact: true }).waitFor();
  await own.page.getByText('Site form', { exact: true }).waitFor();
  await own.page.screenshot({ path: `${out}/formblock-04-offered-${scheme}.png` });
  await own.page.keyboard.press('Escape');
  await own.browser.close();
  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
} finally {
  await stop();
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
