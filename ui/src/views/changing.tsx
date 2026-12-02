// A comment changed where it is drawn: what is said beside it, its menu
// (Edit for whoever said it; Redact and Delete for whoever manages the
// factory), and the box it is changed in, in place of its words. Drawn the
// same in a card of a page's margin, the drawer's Comments, and a card's
// and a record's Comments (`changed.ts` says what is offered and said).
//
// Which comment is being changed is one thing at a time, kept beside the
// page and not in what draws it: a thread read again meanwhile draws its
// comments anew, and what was being written stays.

import { signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';
import { useEffect, useRef } from 'preact/hooks';
import { call } from '../api.ts';
import { changesOf, goneSaid, markOf, mayChange, STAYS } from '../changed.ts';
import type { Changed } from '../changed.ts';
import { heldOnce } from '../elevate.ts';
import type { Comment } from '../journey.ts';
import { viaOf } from '../journey.ts';
import { attempt, me, toast } from '../store.ts';
import { isTopicId } from '../topicpage.ts';
import { offer } from './rowmenu.tsx';
import type { Offered } from './rowmenu.tsx';
import { TagBox } from './tagbox.tsx';

type Does = 'edit' | 'redact' | 'delete';
const changing = signal<{ record: string; seq: number; does: Does; words: string; note: string; busy: boolean } | null>(null);

/** A line of a record's history that is something said, as it is read to be changed. */
export const changedOf = ({ line, said }: Comment): Changed => ({
  seq: line.seq,
  actor: line.actor,
  words: said.words,
  through: viaOf(line) !== null,
  changes: changesOf(line.data?.changes),
  deleted: line.data?.deleted === true,
});

const at = (record: string, seq: number) => `/records/${encodeURIComponent(record)}/comments/${seq}`;

/** `edited`, or `edited by Adam`, with when and why for whoever points at it. */
export function ChangedMark({ of }: { of: Changed }) {
  const mark = markOf(of);
  return mark && <span class="comment-edited faint" title={mark.more}>{` · ${mark.says}`}</span>;
}

/** The menu of a comment, where whoever is signed in may do anything with it. */
export function ChangeMenu({ record, of, who }: { record: string; of: Changed; who: string }) {
  const held = heldOnce(me.value?.principal);
  const may = mayChange(of, me.value?.actor ?? null, held);
  if (!may.edit && !may.remove) return null;
  const begin = (does: Does) => () => {
    changing.value = { record, seq: of.seq, does, words: of.words, note: '', busy: false };
  };
  const items: Offered[] = [
    ...(may.edit ? [{ label: 'Edit', act: begin('edit') }] : []),
    ...(may.remove ? [{ label: 'Redact…', under: 'Change what it says, and remove what it said', act: begin('redact') }, { label: 'Delete…', look: 'grave' as const, act: begin('delete') }] : []),
  ];
  return (
    <button
      type="button"
      class="ghost comment-menu"
      aria-label={`Change the comment by ${who}`}
      aria-haspopup="menu"
      title="Change this comment"
      onMouseDown={(event) => event.stopPropagation()}
      onClick={(event) => {
        event.stopPropagation();
        const box = event.currentTarget.getBoundingClientRect();
        offer({ x: box.left, y: box.bottom + 2 }, items, { from: event.currentTarget, label: `The comment by ${who}`, fit: true });
      }}
    >
      …
    </button>
  );
}

/** A comment's words as they are drawn; the box they are changed in, while they are; or what stands where they were. */
export function ChangedWords({ record, of, children }: { record: string | undefined; of: Changed; children: ComponentChildren }) {
  const now = changing.value;
  if (record && now && now.record === record && now.seq === of.seq) return <Changing />;
  const gone = goneSaid(of);
  if (gone) return <p class="comment-gone faint">{gone}</p>;
  return <>{children}</>;
}

function Changing() {
  const now = changing.value!;
  const box = useRef<HTMLTextAreaElement>(null);
  const first = useRef<HTMLInputElement>(null);
  const topic = isTopicId(now.record);
  useEffect(() => {
    const area = now.does === 'delete' ? first.current : box.current;
    area?.focus();
    if (area) area.setSelectionRange(area.value.length, area.value.length);
  }, []);
  const set = (change: Partial<typeof now>) => {
    changing.value = { ...changing.value!, ...change };
  };
  const away = () => {
    changing.value = null;
  };
  const empty = now.does !== 'delete' && now.words.trim() === '';
  const send = async () => {
    if (empty || now.busy) return;
    set({ busy: true });
    const note = now.note.trim() ? { note: now.note.trim() } : {};
    const done = await attempt(() =>
      now.does === 'delete'
        ? call<{ seq: number }>('DELETE', at(now.record, now.seq), note)
        : call<{ seq: number }>('PATCH', at(now.record, now.seq), { body: now.words, ...(now.does === 'redact' ? { redact: true, ...note } : {}) }),
    );
    if (done === undefined) return set({ busy: false });
    away();
    if (now.does !== 'edit') toast(now.does === 'delete' ? 'Deleted.' : 'Redacted.');
  };
  const key = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      event.stopPropagation();
      away();
    }
    if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
      event.preventDefault();
      void send();
    }
  };
  return (
    <div class="comment-changing" data-does={now.does} onMouseDown={(event) => event.stopPropagation()} onKeyDown={(event) => event.stopPropagation()}>
      {now.does !== 'delete' && (
        <TagBox boxRef={box} rows={2} value={now.words} label={now.does === 'edit' ? 'Edit the comment' : 'What the comment is to say'} placeholder="" among={topic ? 'topic' : 'record'} page={topic ? now.record : null} onInput={(words) => set({ words })} onKeyDown={key} />
      )}
      {now.does !== 'edit' && (
        <>
          <input ref={first} value={now.note} aria-label="Why (optional)" placeholder="Why (optional)" maxLength={500} onInput={(event) => set({ note: event.currentTarget.value })} onKeyDown={key} />
          <p class="faint comment-stays">{STAYS}</p>
        </>
      )}
      <div class="comment-changing-acts">
        <button type="button" class="ghost" onClick={away}>
          Cancel
        </button>
        <button type="button" class={now.does === 'edit' ? 'primary' : 'danger'} disabled={empty || now.busy} onClick={() => void send()}>
          {now.does === 'edit' ? 'Save' : now.does === 'redact' ? 'Redact' : 'Delete'}
        </button>
      </div>
    </div>
  );
}
