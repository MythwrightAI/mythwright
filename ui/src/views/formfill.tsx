// Filling a form in (card 926): its questions drawn by each field's kind, Send, a refusal shown where it is about,
// and the thanks. The same body draws the form's own tab (F7, `/form/<project>/<table>/<id>`), a form on a page
// (F8, read through the page's row of its table) and, with nothing to send, what a reader who may not change the
// table sees of a form view (F6).

import { useEffect, useState } from 'preact/hooks';
import type { JSX } from 'preact';
import { ApiError } from '../sent.ts';
import { Limited, limitSaid, nextSaid, readForm, readFormAt, sendForm } from '../formsapi.ts';
import type { Asked, FormRead } from '../formsapi.ts';

/** What is said where a form is not there, or not the reader's to send: the daemon's one sentence for every miss. */
export const NOT_HERE = 'There is no form here, or it is not yours to send';
/** What is said after sending, where the form says no thanks of its own (as `design::forms::SENT`). */
export const SENT = 'Thank you: it was sent.';

type Answers = Record<string, unknown>;

/** Whether an answer says something: what a required question needs. */
const said = (value: unknown) => value !== undefined && value !== null && value !== '' && !(Array.isArray(value) && value.length === 0);

/** The question a refusal is about: one whose field it names in backticks, or whose words it says. */
function aboutOf(message: string, questions: Asked[]): string | null {
  const named = questions.find((question) => message.includes(`\`${question.field}\``) || (question.ask && message.includes(`\`${question.ask}\``)));
  return named?.field ?? null;
}

/** One question's answer, drawn by its field's kind. */
function Answer({ question, value, onValue, disabled }: { question: Asked; value: unknown; onValue: (value: unknown) => void; disabled: boolean }) {
  const id = `form-q-${question.field}`;
  const common = { id, disabled, 'aria-required': question.required ? 'true' : undefined } as const;
  switch (question.kind) {
    case 'choice':
      return (
        <select {...common} value={String(value ?? '')} onChange={(event) => onValue((event.target as HTMLSelectElement).value || null)}>
          <option value="">{question.required ? 'Choose one' : 'None'}</option>
          {(question.of ?? []).map((one) => (
            <option key={one} value={one}>
              {one}
            </option>
          ))}
        </select>
      );
    case 'number':
      return <input {...common} type="number" value={value === undefined || value === null ? '' : String(value)} onInput={(event) => onValue(((event.target as HTMLInputElement).value === '' ? null : Number((event.target as HTMLInputElement).value)))} />;
    case 'flag':
      return <input {...common} type="checkbox" checked={value === true} onChange={(event) => onValue((event.target as HTMLInputElement).checked)} />;
    case 'date':
      return <input {...common} type="date" value={String(value ?? '')} onInput={(event) => onValue((event.target as HTMLInputElement).value || null)} />;
    case 'list':
      return (
        <input
          {...common}
          type="text"
          placeholder="Words, each after a comma"
          value={Array.isArray(value) ? value.join(', ') : ''}
          onInput={(event) =>
            onValue(
              (event.target as HTMLInputElement).value
                .split(',')
                .map((word) => word.trim())
                .filter(Boolean),
            )
          }
        />
      );
    default:
      return <textarea {...common} rows={question.help && question.help.length > 60 ? 3 : 2} value={String(value ?? '')} onInput={(event) => onValue((event.target as HTMLTextAreaElement).value)} />;
  }
}

interface FillProps {
  form: FormRead;
  /** Sends the answers; nothing where the form is drawn as it will be sent, with nothing to send (F6's preview). */
  onSend?: (answers: Answers) => Promise<{ left?: number }>;
}

/** A form as whoever sends it sees it: what it asks, Send, and the thanks once it is sent. */
export function FormFill({ form, onSend }: FillProps): JSX.Element {
  // What is typed is kept while the page that draws it is open.
  const [answers, setAnswers] = useState<Answers>({});
  const [refused, setRefused] = useState<{ field: string | null; message: string } | null>(null);
  const [sending, setSending] = useState(false);
  const [sent, setSent] = useState<{ left?: number } | null>(null);
  const [left, setLeft] = useState(form.left);
  if (sent) {
    return (
      <div class="form-fill form-sent" role="status">
        <p>{form.thanks || SENT}</p>
        {sent.left !== 0 && (
          <button
            type="button"
            onClick={() => {
              setAnswers({});
              setSent(null);
            }}
          >
            Send another
          </button>
        )}
      </div>
    );
  }
  const submit = async (event: Event) => {
    event.preventDefault();
    if (!onSend) return;
    const missing = form.questions.find((question) => question.required && !said(answers[question.field]));
    if (missing) {
      setRefused({ field: missing.field, message: `${missing.ask || missing.field} is to be answered.` });
      return;
    }
    setSending(true);
    setRefused(null);
    try {
      const done = await onSend(Object.fromEntries(Object.entries(answers).filter(([, value]) => value !== null && value !== undefined)));
      setLeft(done.left);
      setSent(done);
    } catch (err) {
      if (err instanceof Limited) setRefused({ field: null, message: err.nextAt ? `${err.message}. It takes another ${nextSaid(err.nextAt)}.` : `${err.message}.` });
      else if (err instanceof ApiError && err.status === 404) setRefused({ field: null, message: NOT_HERE });
      else {
        const message = err instanceof Error ? err.message : String(err);
        setRefused({ field: aboutOf(message, form.questions), message });
      }
    } finally {
      setSending(false);
    }
  };
  return (
    <form class="form-fill" onSubmit={submit} aria-label={form.title || 'Form'}>
      {form.title && <h2 class="form-title">{form.title}</h2>}
      {form.lead && <p class="form-lead">{form.lead}</p>}
      {form.questions.map((question) => (
        <div class="form-question" key={question.field}>
          <label for={`form-q-${question.field}`}>
            {question.ask || question.field}
            {question.required && (
              <span class="form-required" title="To be answered">
                {' '}
                *
              </span>
            )}
          </label>
          {question.help && <p class="faint form-help">{question.help}</p>}
          <Answer question={question} value={answers[question.field]} onValue={(value) => setAnswers((was) => ({ ...was, [question.field]: value }))} disabled={!onSend || sending} />
          {refused?.field === question.field && (
            <p class="form-refused" role="alert">
              {refused.message}
            </p>
          )}
        </div>
      ))}
      {refused && refused.field === null && (
        <p class="form-refused" role="alert">
          {refused.message}
        </p>
      )}
      <div class="form-send">
        <button type="submit" class="primary" disabled={!onSend || sending}>
          Send
        </button>
        {form.limit && <span class="faint">{left === undefined ? `Sent ${limitSaid(form.limit)}.` : `${left} left of ${limitSaid(form.limit)}.`}</span>}
      </div>
    </form>
  );
}

/** A form read and drawn to be sent: by its address (F7), or through the page row of its table (F8, `page`). */
export function FormSending({ project, table, form, page }: { project?: string; table?: string; form: string; page?: string }): JSX.Element {
  const [read, setRead] = useState<FormRead | null | 'missing'>(null);
  useEffect(() => {
    let gone = false;
    const asked = page ? readFormAt(page, form) : readForm(project ?? '', table ?? '', form);
    asked.then(
      (found) => !gone && setRead(found),
      () => !gone && setRead('missing'),
    );
    return () => {
      gone = true;
    };
  }, [project, table, form, page]);
  if (read === null) return <p class="faint">Reading the form…</p>;
  if (read === 'missing') return <p class="form-missing">{page ? 'A form that is not yours to send' : NOT_HERE}</p>;
  if (read.broken) return <p class="form-refused">This form cannot be sent: {read.broken}</p>;
  return <FormFill form={read} onSend={(answers) => sendForm(read.project, read.table, read.form, answers)} />;
}

/** A form's own tab (F7): the form at the width it is read at, filled in and sent by whoever it lets in. */
export function FormPage({ project, table, form }: { project: string; table: string; form: string }): JSX.Element {
  return (
    <div class="form-page">
      <FormSending project={project} table={table} form={form} />
    </div>
  );
}
