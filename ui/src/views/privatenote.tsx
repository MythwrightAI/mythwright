// A private note on a member, a person or an agent, wherever their details show (the Tools panel beside a channel,
// and the drawer from the side panel's Members): written in place and saved as it is typed, the way a page is
// (`SAVE_AFTER_MS` after typing stops, and at once as the field is left), and seen by nobody but whoever wrote it
// (`people::noted`). Another open window of the writer's follows it by `note.kept`, which carries no words: it reads
// the note again, unless its own field has the keyboard.

import { useEffect, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { keepsNotes, LONGEST, sendingOf } from '../privatenote.ts';
import type { Note } from '../privatenote.ts';
import { me } from '../store.ts';
import { SAVE_AFTER_MS } from '../topicsaving.ts';
import { useEvents } from '../ui.tsx';

const at = (member: string) => `/notes/${encodeURIComponent(member)}`;

/** Sends what was typed: kept as written, or cleared where it is nothing but spaces. */
function save(member: string, text: string, leaving: boolean): Promise<Note> {
  const how = { keepalive: leaving };
  return sendingOf(text) === 'clear' ? call<Note>('DELETE', at(member), undefined, how) : call<Note>('PUT', at(member), { note: text }, how);
}

type Said = 'idle' | 'saving' | 'saved' | 'failed';

/** The field, for whoever keeps notes; nothing at all for anybody else. */
export function PrivateNote({ actor }: { actor: string }) {
  if (!keepsNotes(me.value?.principal.scopes)) return null;
  return <Field key={actor} actor={actor} />;
}

function Field({ actor }: { actor: string }) {
  const [text, setText] = useState<string | null>(null);
  const [said, setSaid] = useState<Said>('idle');
  const [error, setError] = useState('');
  const box = useRef<HTMLTextAreaElement>(null);
  const timer = useRef<number | undefined>(undefined);
  // What is typed and not yet sent, and what was last sent or read: a save sends only what changed.
  const pending = useRef<string | null>(null);
  const sent = useRef('');
  const nth = useRef(0);

  const read = () =>
    void call<Note>('GET', at(actor)).then(
      (note) => {
        if (pending.current !== null || note.nth < nth.current) return;
        nth.current = note.nth;
        sent.current = note.note ?? '';
        setText(note.note ?? '');
      },
      () => setText((now) => now ?? ''),
    );
  useEffect(read, [actor]);

  const flush = (leaving: boolean) => {
    window.clearTimeout(timer.current);
    const words = pending.current;
    if (words === null) return;
    pending.current = null;
    if (words === sent.current) return;
    const before = sent.current;
    sent.current = words;
    setSaid('saving');
    save(actor, words, leaving).then(
      (note) => {
        nth.current = Math.max(nth.current, note.nth);
        setError('');
        setSaid('saved');
      },
      (err: unknown) => {
        // Kept to be sent again with the next keystroke, or as the field is left.
        sent.current = before;
        pending.current = pending.current ?? words;
        setError(err instanceof Error ? err.message : String(err));
        setSaid('failed');
      },
    );
  };
  // Leaving the card, or the page, saves what was typed.
  useEffect(() => {
    const leave = () => flush(true);
    window.addEventListener('pagehide', leave);
    return () => {
      window.removeEventListener('pagehide', leave);
      flush(true);
    };
  }, [actor]);

  // Changed in another window of the writer's: read again, unless this one is being written in.
  useEvents(
    'note.kept',
    (event) => {
      if (event.data?.member !== actor || document.activeElement === box.current) return;
      if (typeof event.data?.nth === 'number' && event.data.nth <= nth.current && event.data.kept !== false) return;
      read();
    },
    [actor],
    read,
  );

  const typed = (words: string) => {
    setText(words);
    pending.current = words;
    setSaid('idle');
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => flush(false), SAVE_AFTER_MS);
  };

  return (
    <div class="private-note" data-member={actor}>
      <label class="private-note-label" for={`private-note-${actor}`}>
        Private note
      </label>
      <textarea
        id={`private-note-${actor}`}
        ref={box}
        class="private-note-text"
        rows={3}
        maxLength={LONGEST}
        placeholder={text === null ? 'Reading…' : 'Add a note about them'}
        disabled={text === null}
        value={text ?? ''}
        onInput={(event) => typed(event.currentTarget.value)}
        onBlur={() => flush(false)}
      />
      <p class="faint private-note-hint">
        Only you see this.
        {said === 'saving' && <span class="private-note-said"> Saving…</span>}
        {said === 'saved' && <span class="private-note-said"> Saved.</span>}
      </p>
      {said === 'failed' && error && <p class="error-text private-note-error">{error}</p>}
    </div>
  );
}
