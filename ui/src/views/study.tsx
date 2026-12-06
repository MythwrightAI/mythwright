// A table's rows laid out as a study: the ones due, one at a time, as
// flashcards. What a row is called is asked, large; Show answer (Space)
// draws its answer as Markdown; and Again, Hard, Good or Easy (1 to 4)
// writes the grade into the row and moves on. What the view is held to
// is what it asks, so a view held to one page studies that page.
//
// It knows nothing of when a row is next due: that is the schedule's
// (`std/spaced`), which hears the grade written and sets the row's day.
// Where none is applied to the table, a grade is written all the same,
// and the study says so and offers to apply one. Which rows are due and
// in what order is `study.ts`.

import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { partsIn, worn } from '../clock.ts';
import { covers } from '../holds.ts';
import { attempt, me, nowUses, toast, used } from '../store.ts';
import { answering, counted, daySaid, dueOf, gradeOfKey, left, nextDue, scheduling, studiedBy } from '../study.ts';
import type { Studied } from '../study.ts';
import { titled, titleField } from '../table.ts';
import type { Field, Row } from '../table.ts';
import { Prose } from '../ui.tsx';
import type { Rows } from './table.tsx';
import { useAwayRef } from '../away.ts';

const two = (n: number) => String(n).padStart(2, '0');

/** The day it is now where the reader is, as a date field keeps one. */
function today(): string {
  const at = partsIn(Date.now(), worn.value.zone);
  return `${at.year}-${two(at.month)}-${two(at.day)}`;
}

/** Whether a key pressed is somebody writing, and none of the study's. */
function writing(event: KeyboardEvent): boolean {
  const at = event.target as HTMLElement | null;
  return event.ctrlKey || event.metaKey || event.altKey || !!at?.closest?.('input, textarea, select, [contenteditable=""], [contenteditable="true"]');
}

interface StudyProps extends Rows {
  of: { project: string; name: string };
  /** The field that answers what a row asks, where the table has one (`answerOf`). */
  answer: string | null;
  /** Writes a field of a row; not given where its rows are not written by hand. */
  onChange?: (row: Row, field: Field, value: unknown) => void;
}

export function StudyLayout({ fields, rows, of, answer, onChange, onOpen }: StudyProps) {
  const awayRef = useAwayRef();
  // What is applied to the table is read once, and again as what runs in the project comes and goes.
  const [studied, setStudied] = useState<Studied>(() => studiedBy([], of.name));
  const uses = used.value[of.project]?.applied.join(' ') ?? '';
  const read = () =>
    void api
      .instances({ live: true, project: of.project })
      .then((running) => setStudied(studiedBy(running, of.name)))
      .catch(() => {});
  useEffect(read, [of.project, of.name, uses]);
  // What was graded since the study began: it is asked no more, whatever its day says.
  const [done, setDone] = useState<Set<string>>(() => new Set());
  const [shown, setShown] = useState(false);
  const day = today();
  const queue = left(dueOf(rows, studied.due, day), done);
  const card = queue[0] ?? null;
  const title = titleField(fields);
  const grade = fields.find((field) => field.name === studied.grade && field.kind === 'choice') ?? null;
  const graded = (at: number) => {
    if (!card) return;
    const word = studied.grades[at]!;
    if (grade && onChange) onChange(card, grade, word);
    const id = card.id;
    setDone((was) => new Set([...was, id]));
    setShown(false);
  };
  // The keys are listened for once, and go by the study as it is drawn now: a listener put back after each drawing
  // would answer a key pressed before an effect ran with what the study was before it (no answer shown yet).
  const now = useRef({ card, shown, graded });
  now.current = { card, shown, graded };
  useEffect(() => {
    const key = (event: KeyboardEvent) => {
      if (awayRef.current) return;
      const { card, shown, graded } = now.current;
      if (!card || writing(event)) return;
      if (event.key === ' ' && !shown) {
        event.preventDefault();
        now.current.shown = true;
        setShown(true);
        return;
      }
      const at = shown ? gradeOfKey(event.key) : null;
      if (at !== null) {
        event.preventDefault();
        graded(at);
      }
    };
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  }, []);
  const mayApply = covers(me.value?.principal.scopes ?? [], 'blueprints:run');
  const apply = async () => {
    const applied = await attempt(() => api.apply(scheduling(of.project, of.name, worn.value.zone)));
    if (!applied) return;
    if (applied.finished && applied.finished.status !== 'ok') return toast(applied.finished.error ?? 'The schedule could not be applied.', true);
    nowUses(of.project, 'std/spaced');
    toast(`Each row of ${of.name} graded is given the day it is next due.`);
    read();
  };
  const said = card && answer ? card.data[answer] : null;
  const next = nextDue(rows, studied.due, day);
  return (
    <div class="study" aria-label="Study">
      <div class="study-head">
        <span class="study-count" aria-live="polite">
          {counted(queue.length, done.size)}
        </span>
      </div>
      {!studied.instance && (
        <div class="study-note" role="note">
          <span class="grow">No schedule is applied to this table: a grade is written, and no day it is next due.</span>
          {mayApply ? (
            <button class="study-apply" onClick={() => void apply()}>
              Apply the schedule
            </button>
          ) : (
            <span class="faint">Applying one takes blueprints:run.</span>
          )}
        </div>
      )}
      {!grade && (
        <div class="study-note faint" role="note">
          This table has no choice field called {studied.grade} for a grade: grading moves on and writes nothing.
        </div>
      )}
      {card ? (
        <article class="study-card" key={card.id} aria-label="Card">
          <h2 class="study-question">{String((title && card.data[title.name]) || card.id)}</h2>
          {shown ? (
            <div class="study-answer">{typeof said === 'string' && said.trim() ? <Prose text={said} attached={card.id} /> : <span class="faint">{answer ? 'No answer is written.' : `Nothing answers it: choose a text under Layout (${answering(fields, title?.name ?? null).length} there).`}</span>}</div>
          ) : (
            <button class="primary study-show" onClick={() => setShown(true)}>
              Show answer <span class="kbd">Space</span>
            </button>
          )}
          {shown && (
            <div class="study-grades" role="group" aria-label="Grade">
              {studied.grades.map((word, at) => (
                <button key={word} class={`study-grade study-grade-${at + 1}`} onClick={() => graded(at)}>
                  {titled(word)} <span class="kbd">{at + 1}</span>
                </button>
              ))}
            </div>
          )}
          <button class="ghost study-open" onClick={() => onOpen(card)}>
            Open the row
          </button>
        </article>
      ) : (
        <div class="empty study-empty">{next ? `Nothing due. Next on ${daySaid(next, day)}.` : done.size > 0 ? 'Nothing more due.' : 'Nothing due.'}</div>
      )}
    </div>
  );
}
