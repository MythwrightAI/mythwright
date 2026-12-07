// What you sent (card 1028, F9): under a form on its own tab, each of the reader's own sends, read from what was told
// to them alone and never from the table.
//
//   DAEMON=../target/debug/factory node scripts/formsent.mjs [out-dir]
//
// Ada shares a form of Shop's private table of salaries, asking a name (needed) and a figure, and lets every member
// send it. Theo, a member who may not read the table, opens its address: nothing he sent yet, so nothing is shown
// under the form. He sends it: the thanks, and under the form what he sent, each answer by its question. He sends it
// again: two, the newest first, each come in as it was said. Uma, a member who sent nothing, opens the same address
// and sees none of his; Ada, who may read every row, is answered none of them either. Each drawn with nothing over
// anything, at 1280 and at 390 wide, in the scheme `SCHEME` says (dark unless it says light).
import { resolve } from 'node:path';
import { pageCrowded } from './crowded.mjs';
import { browsing, expect, factory, shared } from './formrig.mjs';

const out = resolve(process.argv[2] ?? 'shots');
const scheme = process.env.SCHEME ?? 'dark';
const { url, asked, tokens, stop } = await factory('formsent', out);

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
  const let_in = await asked('PUT', `/forms/shop/salaries/${id}/senders`, { senders: ['members'] });
  expect(`every member let in, got ${let_in.status}`, let_in.status === 200);
  const address = `${url}/form/shop/salaries/${id}`;

  const problems = [];
  const { browser, page } = await browsing(url, 'theo@example.com', problems);
  // At both widths, each with nothing over anything.
  const shots = async (name, what) => {
    for (const width of [1280, 390]) {
      await page.setViewportSize({ width, height: 900 });
      const wrong = await pageCrowded(page, '.form-page');
      expect(`nothing of ${what} over anything else at ${width}: ${wrong.join('; ')}`, wrong.length === 0);
      await page.screenshot({ path: `${out}/formsent-${name}-${width}-${scheme}.png`, fullPage: true });
    }
    await page.setViewportSize({ width: 1280, height: 900 });
  };
  // What he sent is read as the tab opens: looked for once its answer is here.
  const read = (on) => on.waitForResponse((answer) => answer.url().endsWith(`/forms/shop/salaries/${id}/sent`));
  const first = read(page);
  await page.goto(address);
  const form = page.locator('.form-page form.form-fill');
  await form.waitFor();
  expect('his sends read', (await first).status() === 200);
  const list = page.locator('.form-page .form-sent-list');
  expect('nothing shown of what he sent before he sends', (await list.count()) === 0);
  await shots('01-none', 'the form');

  // Sent: the thanks, and under it what he sent, by each question.
  await form.locator('#form-q-name').fill('Theo');
  await form.locator('#form-q-figure').fill('52000');
  await form.getByRole('button', { name: 'Send', exact: true }).click();
  const thanks = page.locator('.form-page .form-sent');
  await thanks.waitFor();
  const ones = list.locator('.form-sent-one');
  await ones.first().waitFor();
  const said = async (nth) => (await ones.nth(nth).locator('dt, dd').allInnerTexts()).join(' | ');
  expect(`his send by its questions, got ${await said(0)}`, (await said(0)) === 'Your name | Theo | What you would like | 52000');
  expect('when it was sent', (await ones.first().locator('time').innerText()).trim().length > 0);
  await shots('02-sent', 'what he sent');

  // Again: the newest first, come in as it was said.
  await thanks.getByRole('button', { name: 'Send another' }).click();
  await form.locator('#form-q-name').fill('Theo again');
  await form.getByRole('button', { name: 'Send', exact: true }).click();
  await thanks.waitFor();
  await ones.nth(1).waitFor();
  expect(`two, the newest first, got ${await said(0)}`, (await said(0)).startsWith('Your name | Theo again') && (await said(1)).startsWith('Your name | Theo |'));
  await shots('03-twice', 'both sends');
  await browser.close();

  // Uma, who sent nothing, sees none of his; Ada, who may read every row, is answered none of them.
  const uma = await browsing(url, 'uma@example.com', problems);
  const hers = read(uma.page);
  await uma.page.goto(address);
  await uma.page.locator('.form-page form.form-fill').waitFor();
  expect('her sends read', (await hers).status() === 200);
  const umaSent = await asked('GET', `/forms/shop/salaries/${id}/sent`, undefined, tokens.uma);
  expect(`Uma answered nothing of his, got ${JSON.stringify(umaSent.body)}`, umaSent.status === 200 && umaSent.body.sent.length === 0);
  expect('nothing shown to Uma', (await uma.page.locator('.form-page .form-sent-list').count()) === 0);
  await uma.browser.close();
  const adaSent = await asked('GET', `/forms/shop/salaries/${id}/sent`);
  expect(`Ada answered nothing of his, got ${JSON.stringify(adaSent.body)}`, adaSent.status === 200 && adaSent.body.sent.length === 0);
  const theoSent = await asked('GET', `/forms/shop/salaries/${id}/sent`, undefined, tokens.theo);
  expect(`Theo answered his two, got ${JSON.stringify(theoSent.body)}`, theoSent.body.sent.length === 2);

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
