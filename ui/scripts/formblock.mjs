// A form on a page (card 926, F8): a table block laid out as a form, drawn through the form and sent from the page.
//
//   DAEMON=../target/debug/factory node scripts/formblock.mjs [out-dir]
//
// Ada shares a form of Shop's leads, Talk to us, and writes a page holding it (`layout: form`, `form: <id>`, naming
// the table's page row and never the table). Theo, a member, opens the page: the form is drawn on it, he sends it
// from there, and the thanks are said there; one row is added. A key, which no form lets in, reads the form through
// the page as the one sentence of a miss, with nothing of the table's name. The `/` menu offers the form to Ada as
// Form: Talk to us, beside the design library's Site form. Each drawn with nothing over anything, in the scheme
// `SCHEME` says (dark unless it says light).
import { resolve } from 'node:path';
import { pageCrowded } from './crowded.mjs';
import { browsing, expect, factory, shared } from './formrig.mjs';

const out = resolve(process.argv[2] ?? 'shots');
const scheme = process.env.SCHEME ?? 'dark';
const { url, cli, asked, stop } = await factory('formblock', out);

let failed = null;
try {
  const id = await shared(asked, 'leads', 'Talk', {
    title: 'Talk to us',
    questions: [
      { field: 'name', ask: 'Your name', required: true },
      { field: 'status', ask: 'Where we are' },
    ],
    thanks: 'Thank you: we will write back.',
  });
  // The pages' table is made with the first page, and the table's row with it.
  const made = async (...args) => (await cli('page', 'make', ...args)).stdout.match(/@-topics-\d+/)[0];
  await made('Notes', '--body', 'Nothing here.');
  let row = null;
  for (let tries = 0; tries < 200 && !row; tries += 1) row = (await asked('GET', '/collections/shop/leads/page')).body?.page ?? null;
  if (!row) throw new Error("expected the table of leads to be given a row");
  const contact = await made('Contact', '--project', 'shop', '--body', `Write to us.\n\n\`\`\`table\npage: ${row}\nlayout: form\nform: ${id}\n\`\`\``);

  const problems = [];
  const { browser, page } = await browsing(url, 'theo@example.com', problems);
  await page.goto(`${url}/topic/${encodeURIComponent(contact)}`);
  const block = page.locator(`.form-block[data-form-block="${id}"]`);
  await block.locator('form.form-fill').waitFor();
  expect('the form drawn on the page', (await block.locator('.form-title').innerText()) === 'Talk to us');
  const wrong = await pageCrowded(page, '.topic-article');
  expect(`nothing of the page over anything else: ${wrong.join('; ')}`, wrong.length === 0);
  await page.screenshot({ path: `${out}/formblock-01-page-${scheme}.png` });
  await block.locator('#form-q-name').fill('Mira');
  await block.locator('#form-q-status').selectOption('new');
  await block.getByRole('button', { name: 'Send', exact: true }).click();
  await block.locator('.form-sent', { hasText: 'Thank you: we will write back.' }).waitFor();
  await page.screenshot({ path: `${out}/formblock-02-sent-${scheme}.png` });
  const rows = (await asked('GET', '/collections/shop/leads/records')).body.records;
  expect(`one row sent from the page, got ${rows.length}`, rows.length === 1 && rows[0].data.name === 'Mira' && rows[0].data.status === 'new');

  // A key is nobody a form lets in: the one sentence of a miss, nothing of the table.
  const key = JSON.parse((await cli('key', 'reader', '--scope', 'records', '--json')).stdout).token;
  const kept = await asked('GET', `/pages/${encodeURIComponent(row)}/forms/${id}`, undefined, key);
  expect(`a key told the miss, got ${kept.status}`, kept.status === 404 && !JSON.stringify(kept.body).includes('leads'));
  await browser.close();

  // The `/` menu offers the form beside the site's.
  const own = await browsing(url, 'ada@example.com', problems);
  await own.page.goto(`${url}/topic/${encodeURIComponent(contact)}`);
  const doc = own.page.locator('.topic-post .writer .ProseMirror');
  await doc.locator(':scope > p', { hasText: 'Write to us.' }).click();
  await own.page.keyboard.press('End');
  await own.page.keyboard.press('Enter');
  await own.page.keyboard.type('/form');
  await own.page.getByText('Form: Talk to us', { exact: true }).waitFor();
  await own.page.getByText('Site form', { exact: true }).waitFor();
  await own.page.screenshot({ path: `${out}/formblock-03-offered-${scheme}.png` });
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
