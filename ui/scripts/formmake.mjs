// A form view made and edited where it is drawn (card 926, F6).
//
//   DAEMON=../target/debug/factory node scripts/formmake.mjs [out-dir]
//
// Ada opens Shop's leads and adds a view laid out as a form: it asks the name, which the table needs, already, and
// that question cannot be taken out. She adds the email, marks it required, puts it first, titles the form and says
// how often it may be sent; each is saved as it is made. Only she sees it until she shares it; shared, Who may send
// it and Copy link are offered, with what is plainly true of each, and Members let in is kept. A form the daemon will
// not take is refused in its sentence: one that asks nothing. Each drawn with nothing over anything, in the scheme `SCHEME` says (dark unless it says light).
//
// As the list of checks said it (docs/working/client-checks.md, moved here by card 1331):
// (card 926, F6) a view laid out as a form made from Add a view, asking what the table needs at first and keeping it
// asked; a question added, made required and put first, the form titled and limited, each saved as it is made; Share,
// then Who may send it (Members kept), Copy link and the plain words; a form that asks nothing refused in the
// daemon's sentence (`formmake-*-<scheme>.png`).
import { resolve } from 'node:path';
import { pageCrowded } from './crowded.mjs';
import { browsing, expect, factory } from './formrig.mjs';

const out = resolve(process.argv[2] ?? 'shots');
const scheme = process.env.SCHEME ?? 'dark';
const { url, asked, stop } = await factory('formmake', out);

let failed = null;
try {
  const problems = [];
  const { browser, page } = await browsing(url, 'ada@example.com', problems);
  const crowded = async (what) => {
    const wrong = await pageCrowded(page, '.form-editor');
    expect(`nothing of ${what} over anything else: ${wrong.join('; ')}`, wrong.length === 0);
  };
  const view = async () => (await asked('GET', '/collections/shop/leads/views')).body.views.find((one) => one.kind === 'form');
  const settles = async (what, ok) => {
    for (let tries = 0; tries < 100; tries += 1) {
      const now = await view();
      if (now && ok(now)) return now;
      await new Promise((later) => setTimeout(later, 100));
    }
    throw new Error(`expected ${what}, got ${JSON.stringify(await view())}`);
  };

  await page.goto(`${url}/shop/leads`);
  await page.getByRole('button', { name: 'Add a view', exact: true }).click();
  await page.getByRole('menuitem').filter({ hasText: 'Questions others answer' }).click();
  const editor = page.locator('.form-editor');
  await editor.waitFor();
  const questions = editor.locator('.form-question-edit');
  expect('the name asked at first', (await questions.count()) === 1 && (await questions.first().innerText()).includes('name'));
  expect('the name, which the table needs, not taken out', await questions.first().getByRole('button', { name: /Take out/ }).isDisabled());
  await settles('the form saved, the reader\'s own', (now) => now.visibility === 'private' && now.form.questions.length === 1);

  // The email added, required, and put first; titled; sent at most once a day by each person.
  await editor.getByLabel('Add a question').selectOption('email');
  await questions.nth(1).waitFor();
  await questions.nth(1).getByLabel('Required').check();
  await questions.nth(1).getByRole('button', { name: 'Up' }).click();
  await settles('the email first and required', (now) => now.form.questions[0]?.field === 'email' && now.form.questions[0]?.required === true);
  await editor.locator('.form-title-edit input').fill('Talk to us');
  await editor.locator('.form-title-edit input').blur();
  await editor.getByText('Limit how often it is sent').click();
  await settles('the title and the limit', (now) => now.form.title === 'Talk to us' && now.form.limit?.count === 1);
  await crowded('the editor');
  await page.screenshot({ path: `${out}/formmake-01-editor-${scheme}.png` });

  // Shared: who may send it, and its address.
  await editor.getByRole('button', { name: 'Share', exact: true }).click();
  const sharing = editor.locator('.form-senders');
  await sharing.waitFor();
  await sharing.getByLabel('Members').check();
  const said = await settles('every member let in', (now) => (now.form.senders ?? []).includes('members'));
  expect('an id once shared', typeof said.form.id === 'string' && said.form.id.startsWith('form_'));
  expect('the plain words', (await editor.innerText()).includes('everyone who may edit it can add rows anyway') && (await editor.innerText()).includes("sees the table's name and these questions"));
  await editor.getByRole('button', { name: 'Copy link' }).waitFor();
  await crowded('the sharing');
  await page.screenshot({ path: `${out}/formmake-02-shared-${scheme}.png` });

  // A form the daemon will not take: refused in its sentence.
  const nothing = await asked('POST', '/collections/shop/leads/views', { name: 'Empty', kind: 'form', form: { questions: [] } });
  expect(`a form asking nothing refused, got ${nothing.status}`, nothing.status === 400 && nothing.body.error.message.includes('asks nothing'));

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
