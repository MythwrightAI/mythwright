// Filling a form in (card 926, F7): its own tab and address.
//
//   DAEMON=../target/debug/factory node scripts/formsend.mjs [out-dir]
//
// Ada shares a form of Shop's private table of salaries, asking a name (needed) and a figure, sent at most twice a day
// by each person, and lets every member send it. Theo, a member who may not read the table, opens its address
// (`/form/shop/salaries/<id>`): its title and questions, and Send. Sent with no name, the refusal is under the name's
// question and nothing is written; sent with a name, the thanks, and Send another. The table stays unreadable to
// him. Sent twice more, the limit's sentence is over Send, saying when the next is taken in his own time. Each drawn
// with nothing over anything, in the scheme `SCHEME` says (dark unless it says light).
import { resolve } from 'node:path';
import { pageCrowded } from './crowded.mjs';
import { browsing, expect, factory, shared } from './formrig.mjs';

const out = resolve(process.argv[2] ?? 'shots');
const scheme = process.env.SCHEME ?? 'dark';
const { url, asked, stop } = await factory('formsend', out);

let failed = null;
try {
  const id = await shared(asked, 'salaries', 'Ask', {
    title: 'Tell us your figure',
    lead: 'Kept to HR.',
    questions: [
      { field: 'name', ask: 'Your name', required: true },
      { field: 'figure', ask: 'What you would like', help: 'A yearly figure' },
    ],
    thanks: 'Thank you: HR has it.',
    limit: { count: 2, per: 'day', each: true },
  });
  const let_in = await asked('PUT', `/forms/shop/salaries/${id}/senders`, { senders: ['members'] });
  expect(`every member let in, got ${let_in.status}`, let_in.status === 200);

  const problems = [];
  const { browser, page } = await browsing(url, 'theo@example.com', problems);
  const crowded = async (what) => {
    const wrong = await pageCrowded(page, '.form-page');
    expect(`nothing of ${what} over anything else: ${wrong.join('; ')}`, wrong.length === 0);
  };
  await page.goto(`${url}/form/shop/salaries/${id}`);
  const form = page.locator('.form-page form.form-fill');
  await form.waitFor();
  expect('the title', (await form.locator('.form-title').innerText()) === 'Tell us your figure');
  expect('both questions', (await form.locator('.form-question label').allInnerTexts()).map((one) => one.replace(/\s*\*$/, '')).join(' | ') === 'Your name | What you would like');
  await crowded('the form');
  await page.screenshot({ path: `${out}/formsend-01-form-${scheme}.png` });

  // Sent with no name: refused under its question, nothing written.
  await form.getByRole('button', { name: 'Send', exact: true }).click();
  const refused = form.locator('.form-question', { hasText: 'Your name' }).locator('.form-refused');
  await refused.waitFor();
  await crowded('the refusal');
  await page.screenshot({ path: `${out}/formsend-02-refused-${scheme}.png` });

  // Sent: the thanks, and Send another.
  await form.locator('#form-q-name').fill('Theo');
  await form.locator('#form-q-figure').fill('52000');
  await form.getByRole('button', { name: 'Send', exact: true }).click();
  const sent = page.locator('.form-page .form-sent');
  await sent.waitFor();
  expect('the thanks', (await sent.innerText()).includes('Thank you: HR has it.'));
  await crowded('the thanks');
  await page.screenshot({ path: `${out}/formsend-03-sent-${scheme}.png` });
  const rows = (await asked('GET', '/collections/shop/salaries/records')).body.records;
  expect(`one row, got ${rows.length}`, rows.length === 1 && rows[0].data.name === 'Theo');
  const read = await page.evaluate(async () => (await fetch('/api/collections/shop/salaries/records', { credentials: 'same-origin' })).status);
  expect(`the table kept from Theo, got ${read}`, read !== 200);

  // Twice more: the second is over the limit, said over Send.
  await sent.getByRole('button', { name: 'Send another' }).click();
  await form.locator('#form-q-name').fill('Theo again');
  await form.getByRole('button', { name: 'Send', exact: true }).click();
  await sent.waitFor();
  expect('no Send another once none are left', (await sent.getByRole('button', { name: 'Send another' }).count()) === 0);
  await page.reload();
  await form.waitFor();
  await form.locator('#form-q-name').fill('Theo thrice');
  await form.getByRole('button', { name: 'Send', exact: true }).click();
  const limited = form.locator(':scope > .form-refused');
  await limited.waitFor();
  const words = await limited.innerText();
  expect(`the limit's sentence and when, got ${words}`, words.includes('as many times as it takes: 2 a day') && words.includes('It takes another'));
  await crowded('the limit');
  await page.screenshot({ path: `${out}/formsend-04-limited-${scheme}.png` });

  await browser.close();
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
