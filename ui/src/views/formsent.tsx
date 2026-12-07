// What you sent (card 1028, F9), under a form on its own tab: each send of the reader's, newest first, when and each
// answer by its question. Read once from the reader's own `form.sent` (`GET /api/forms/…/sent`), never the table's
// rows, and followed on the stream, where `form.sent` is told to its sender alone: a send from this tab, or from
// another, comes in as it is said. Nothing is shown until there is a send to show.

import { useEffect, useState } from 'preact/hooks';
import type { JSX } from 'preact';
import { stream } from '../events.ts';
import { readSent } from '../formsapi.ts';
import type { FormRead, SentOne } from '../formsapi.ts';
import { answerSaid, answersAsked, sentOf, withSent } from '../formsent.ts';
import { when } from '../util.ts';

interface Kept {
  sent: SentOne[];
  more: boolean;
}

/** The reader's own sends of `form`, under it. */
export function FormSentList({ form }: { form: FormRead }): JSX.Element | null {
  const [kept, setKept] = useState<Kept | null>(null);
  const [older, setOlder] = useState(false);
  useEffect(() => {
    let gone = false;
    // What is told while the list is read is kept, and put with it once it is here.
    let arrived: SentOne[] | null = [];
    const read = () => {
      arrived = arrived ?? [];
      readSent(form.project, form.table, form.form).then(
        (got) => {
          if (gone) return;
          const meanwhile = arrived ?? [];
          arrived = null;
          setKept({ sent: withSent(got.sent, meanwhile), more: got.more });
        },
        () => !gone && setKept({ sent: [], more: false }),
      );
    };
    const off = stream.on(
      'form.sent',
      (event) => {
        const one = sentOf(event, form.project, form.form);
        if (!one) return;
        if (arrived) arrived.push(one);
        else setKept((was) => ({ sent: withSent(was?.sent ?? [], [one]), more: was?.more ?? false }));
      },
      read,
    );
    read();
    return () => {
      gone = true;
      off();
    };
  }, [form.project, form.table, form.form]);
  if (!kept || kept.sent.length === 0) return null;
  const more = async () => {
    const last = kept.sent[kept.sent.length - 1];
    if (!last) return;
    setOlder(true);
    try {
      const got = await readSent(form.project, form.table, form.form, last.seq);
      setKept((was) => ({ sent: withSent(was?.sent ?? [], got.sent), more: got.more }));
    } finally {
      setOlder(false);
    }
  };
  return (
    <section class="form-sent-list" aria-label="What you sent">
      <h3>What you sent</h3>
      <ol>
        {kept.sent.map((one) => (
          <li key={`${one.seq}:${one.at}`} class="form-sent-one">
            <time class="faint" dateTime={new Date(one.at).toISOString()}>
              {when(one.at)}
            </time>
            <dl>
              {answersAsked(one.answers, form.questions).map(([asked, value], nth) => (
                <div key={nth}>
                  <dt>{asked}</dt>
                  <dd>{answerSaid(value)}</dd>
                </div>
              ))}
            </dl>
          </li>
        ))}
      </ol>
      {kept.more && (
        <button type="button" onClick={more} disabled={older}>
          Show older
        </button>
      )}
    </section>
  );
}
