// A topic's documents as its page draws them: its post (the article) and
// its summary, read as they are by anybody, and written in place, always, in
// the block editor a library's document is written in by whoever may change
// the topic (`DocField`): there is no Edit, Done or Cancel. Each saves itself
// (`topicsaving.ts`, through the page: `topicheld.tsx`). The summary is in a
// band of its own (`Summary`), drawn only where it says something or Add
// summary was pressed, which whoever may change it takes away by emptying
// it or by Remove summary.

import { useContext, useEffect, useRef } from 'preact/hooks';
import { Prose } from '../ui.tsx';
import { classes } from '../util.ts';
import { Writer } from '../write/writer.tsx';
import type { Writer as Handle } from '../write/prosemirror.ts';
import { picturingOf } from './picturein.tsx';
import { WordsOf } from './pathlink.tsx';
import { openOf } from '../topicediting.ts';
import type { DocName, Editing } from '../topicediting.ts';
import { afterSave, SAVE_AFTER_MS } from '../topicsaving.ts';
import type { SaveState } from '../topicsaving.ts';
import { useKept, useKeptRef } from './returned.tsx';
import { HeldBy } from './topicheld.tsx';
import type { Field } from './topicheld.tsx';

/**
 * One of the topic's documents (its summary, its post): read as it is by
 * anybody, and written in place by whoever may change it, saving itself a
 * moment after typing stops.
 *
 * What it began from (`base`, as the daemon keeps it) goes with each save,
 * so that a change made elsewhere meanwhile is put together with it; what
 * it is in the editor's own way of writing (`shown`) says whether anything
 * was typed, so that a text written another way by somebody else is not
 * saved again for that alone. What the daemon keeps that it did not type
 * (somebody else's change while nothing was typed, or what a save was put
 * together as) is put into the editor as a change of only what differs, so
 * that nothing is drawn anew, and the cursor stays. What is typed and not
 * yet saved is kept by the tab.
 */
export function DocField(props: {
  name: DocName;
  /** The topic, whose attachments its pictures are. */
  record: string;
  saved: string;
  editable: boolean;
  /** The press, by number, that asked the cursor into it, where one did. */
  focus?: number;
  /** What is said where it says nothing, to whoever may only read it. */
  empty: string;
  /** What it is kept as, of what the editor writes (what says nothing is kept as nothing). */
  kept?: (markdown: string) => string;
  /** Saved as saying nothing. */
  onEmptied?: () => void;
  /** Left while it says nothing and nothing was typed in it: what was begun to write it is let go of. */
  onLeave?: () => void;
  /** What a button that empties it at once is called, where there is one. */
  remove?: string;
}) {
  // The project its words are of, where they are a project's: a link from the top of it names a page there.
  const own = useContext(WordsOf);
  const holding = useContext(HeldBy);
  const [draft, setDraft] = useKept<string | null>(`draft:${props.name}`, null);
  const base = useKeptRef(`base:${props.name}`, props.saved);
  const showing = useKeptRef(`showing:${props.name}`, draft ?? props.saved);
  const [made] = useKept(`made:${props.name}`, 0);
  const focused = useKeptRef<number | undefined>(`focused:${props.name}`, undefined);
  // What `base` says in the editor's own way of writing, once the editor is made.
  const shown = useRef<string | null>(null);
  const editor = useRef<Handle | null>(null);
  const timer = useRef(0);
  const flying = useRef(false);
  const replacing = useRef(false);
  const alive = useRef(true);
  const state = useRef<SaveState>(draft !== null ? 'waiting' : 'saved');
  const writing = props.editable && holding !== null;
  const stated = (now: SaveState) => {
    state.current = now;
    holding?.stated(props.name, now);
  };
  const same = () => showing.current === (shown.current ?? base.current);

  const save = async (leaving: boolean) => {
    window.clearTimeout(timer.current);
    if (!holding || same()) return;
    if (flying.current) {
      // Saved again as the one on its way is answered.
      timer.current = window.setTimeout(() => void latest.current(false), SAVE_AFTER_MS);
      return;
    }
    flying.current = true;
    stated('saving');
    const sent = showing.current;
    const text = props.kept ? props.kept(sent) : sent;
    const kept = await holding.save(props.name, text, base.current, leaving);
    flying.current = false;
    if (!kept) return stated('failed');
    // What the daemon kept took in whatever was changed elsewhere before it; anything after is read again behind it.
    pending.current = false;
    const after = afterSave(text, props.kept ? props.kept(showing.current) : showing.current, kept.text);
    base.current = after.base;
    const handle = editor.current;
    if (after.show !== null && handle) {
      replacing.current = true;
      handle.replace(after.show);
      replacing.current = false;
      showing.current = handle.written();
    }
    shown.current = handle ? handle.normal(base.current) : null;
    if (after.again || !same()) {
      stated('waiting');
      timer.current = window.setTimeout(() => void latest.current(false), SAVE_AFTER_MS);
    } else {
      if (alive.current) setDraft(null);
      stated('saved');
    }
    if (kept.text === '') props.onEmptied?.();
  };
  const latest = useRef(save);
  latest.current = save;

  // What the daemon keeps changed, by somebody else, while nothing is typed here: put into the editor where it differs.
  // Only a change of what is read counts: what was read before a save of this page was answered is no change.
  // One that came while something was typed is put in once nothing is (where a save did not take it in first).
  const read = useKeptRef(`read:${props.name}`, props.saved);
  const pending = useRef(false);
  useEffect(() => {
    const fresh = props.saved !== read.current;
    read.current = props.saved;
    if (fresh && props.saved !== base.current) pending.current = true;
    if (!pending.current || draft !== null || flying.current) return;
    pending.current = false;
    if (props.saved === base.current) return;
    base.current = props.saved;
    const handle = editor.current;
    if (!handle) {
      showing.current = props.saved;
      return;
    }
    replacing.current = true;
    handle.replace(props.saved);
    replacing.current = false;
    showing.current = handle.written();
    shown.current = handle.normal(props.saved);
  }, [props.saved, draft]);

  // A press that asked the cursor into it, not yet taken up.
  const fresh = writing && props.focus !== undefined && props.focus !== focused.current;
  const takeUp = () => {
    if (!editor.current || props.focus === undefined || props.focus === focused.current) return;
    focused.current = props.focus;
    editor.current.focus();
  };
  useEffect(() => {
    if (fresh) takeUp();
  }, [fresh]);

  // What the page is handed to save it and use a tool on it, as it is at each drawing.
  const field = useRef<Field>({ state: state.current, save, use: () => {} });
  field.current = { state: state.current, save: (leaving) => latest.current(leaving), use: (tool) => editor.current?.use(tool) };
  useEffect(() => {
    if (!writing) return;
    holding.say(props.name, field);
    holding.stated(props.name, state.current);
    return () => {
      holding.say(props.name, null);
      holding.stated(props.name, 'saved');
    };
  }, [writing]);
  // Gone from the page (another tab shown, the page closed), what was typed is saved as it goes.
  useEffect(
    () => () => {
      alive.current = false;
      if (!same()) void latest.current(true);
      window.clearTimeout(timer.current);
    },
    [],
  );

  if (!writing) {
    return props.saved.trim() ? (
      <div class="topic-doc-read" data-field={props.name}>
        {/* The post's sources are its article's References, listed at its end. */}
        <Prose text={props.saved} attached={props.record} notes={props.name === 'body' ? 'apart' : 'here'} pages={`topic:${props.record}`} />
      </div>
    ) : (
      <p class="faint topic-doc-empty">{props.empty}</p>
    );
  }
  return (
    <div
      class={classes('topic-doc', draft !== null && 'unsaved')}
      data-field={props.name}
      onFocusOut={(event) => {
        // Begun and left with nothing in it: it goes, as though it had not been begun.
        const to = event.relatedTarget as Node | null;
        if (to && event.currentTarget.contains(to)) return;
        if (!props.onLeave || props.saved.trim() !== '' || showing.current.trim() !== '' || draft !== null) return;
        if (to instanceof Element && to.closest('.topic-editing-tools, .format-menu, .select-bar')) return;
        props.onLeave();
      }}
    >
      <Writer
        key={made}
        markdown={draft ?? base.current}
        elsewhere
        picturing={picturingOf(props.record)}
        linking={{ page: props.record }}
        pages={{ project: own, document: null, where: `topic:${props.record}` }}
        onChange={(markdown) => {
          showing.current = markdown;
          if (replacing.current) return;
          const typed = !same();
          setDraft(typed ? markdown : null);
          window.clearTimeout(timer.current);
          if (!typed) return stated(flying.current ? 'saving' : 'saved');
          stated(flying.current ? 'saving' : 'waiting');
          timer.current = window.setTimeout(() => void latest.current(false), SAVE_AFTER_MS);
        }}
        onSave={() => holding.saveAll()}
        onReady={(handle) => {
          editor.current = handle;
          shown.current = handle.normal(base.current);
          showing.current = handle.written();
          takeUp();
        }}
      />
      {props.remove && (
        <div class="topic-doc-acts">
          <button
            type="button"
            class="ghost topic-doc-remove"
            onClick={() => {
              const handle = editor.current;
              if (!handle) return;
              handle.replace('');
              showing.current = handle.written();
              setDraft('');
              void latest.current(false);
            }}
          >
            {props.remove}
          </button>
        </div>
      )}
    </div>
  );
}

/**
 * What is known now, in a band of its own: drawn by the page only where it
 * says something or whoever may change it pressed Add summary. Saved empty,
 * removed, or left before anything is typed in it, it goes (`onGone`), and
 * the head offers it again.
 */
export function Summary(props: { record: string; saved: string; editable: boolean; editing: Editing; onGone: () => void }) {
  return (
    <section class="topic-summary" aria-label="Summary">
      <h2 class="topic-part-label">Summary</h2>
      <DocField
        name="summary"
        record={props.record}
        saved={props.saved}
        editable={props.editable}
        {...openOf(props.editing, 'summary')}
        empty="Sum up what is known now, in a few lines."
        // What says nothing is kept as nothing, and not as the empty line an emptied editor gives.
        kept={(summary) => (summary.trim() ? summary : '')}
        onEmptied={props.onGone}
        onLeave={props.onGone}
        remove="Remove summary"
      />
    </section>
  );
}
