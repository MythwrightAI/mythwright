// A table's name in its page's head, renamed in place, as a page's title is (card 848, `Title` in `pagewhere.tsx`;
// card 1111). Pressed, or Enter on it, it is a field as wide as what is written in it: Enter or leaving it keeps what
// is written, Escape leaves the name as it was. It goes by the same route as Rename… in the table's Settings
// (`outline.tsx`): what everybody reads it as, the name blueprints and its address know it by staying as it is, and
// emptied it is called that again. Offered to whoever may rename it (`mayArrange`); anybody else reads the name.

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { tableCalled, tableTitled } from '../called.ts';
import { toast } from '../store.ts';
import { classes } from '../util.ts';
import { mayArrange } from './outline.tsx';

interface Named {
  name: string;
  title?: string | null;
  title_chosen?: string | null;
  description?: string | null;
}

/** Sends what a table is to be called for people, or that it is to be called its name again, as Rename… does. */
export async function retitle(project: string, name: string, typed: string): Promise<void> {
  const titled = tableTitled(typed);
  if ('wrong' in titled) throw new Error(titled.wrong);
  const at = `/collections/${encodeURIComponent(project)}/${encodeURIComponent(name)}/title`;
  if (titled.title !== null) await call('PUT', at, { title: titled.title });
  else await call('DELETE', at);
}

export function TableTitle({ project, table }: { project: string; table: Named }) {
  const called = tableCalled(table);
  const [naming, setNaming] = useState(false);
  // Shown as it was written until the table is read again with it, so that the head does not go back a moment.
  const [kept, setKept] = useState<string | null>(null);
  const settled = useRef(false);
  // Whether Escape was pressed in the field: what is written is thrown away however the field is then left.
  const threw = useRef(false);
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => setKept(null), [called]);
  // As the field is drawn, not a moment after as effects are: on a slow machine an effect came after Escape had been
  // pressed in the field, and took it for open again.
  useLayoutEffect(() => {
    if (!naming || settled.current) return;
    field.current?.focus();
    field.current?.select();
    // A press anywhere else is leaving it, whether or not what was pressed takes the keyboard (the page's empty room
    // under a table takes none, and the field would keep it).
    const pressed = (event: PointerEvent) => {
      const own = field.current;
      if (own && !(event.target instanceof Node && own.contains(event.target)) && !settled.current) done(own.value);
    };
    // Escape pressed in it is heard as it comes, before anything else of the page may take the keyboard from the field
    // for it (on a slow machine the field was left by the key before it heard it, and kept what Escape was to throw away).
    const escaped = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && event.target === field.current) threw.current = true;
    };
    document.addEventListener('pointerdown', pressed, true);
    window.addEventListener('keydown', escaped, true);
    return () => {
      document.removeEventListener('pointerdown', pressed, true);
      window.removeEventListener('keydown', escaped, true);
    };
  }, [naming]);
  const shown = kept ?? called;
  const about = table.description || undefined;
  if (!mayArrange()) return <h1 title={about}>{shown}</h1>;
  async function keep(typed: string) {
    const now = typed.trim();
    if (now === called) return;
    const titled = tableTitled(typed);
    if ('wrong' in titled) return toast(titled.wrong, true);
    setKept(titled.title ?? tableCalled({ name: table.name }));
    try {
      await retitle(project, table.name, typed);
    } catch (error) {
      setKept(null);
      toast(error instanceof Error ? error.message : String(error), true);
    }
  }
  function done(typed: string | null) {
    settled.current = true;
    setNaming(false);
    if (typed !== null) void keep(typed);
  }
  return (
    <h1 class={classes('table-title', naming && 'is-naming')} title={naming ? undefined : about}>
      {naming ? (
        // As wide as what is written in it: the field and its words, unseen, share one cell (`head.css`).
        <span class="table-title-sized" data-words={shown}>
          <input
            ref={field}
            class="table-title-field"
            aria-label="Table name"
            defaultValue={shown}
            maxLength={200}
            size={1}
            onInput={(event) => {
              const one = event.currentTarget;
              if (one.parentElement) one.parentElement.dataset.words = one.value;
            }}
            onKeyDown={(event) => {
              if (event.key === 'Enter') {
                event.preventDefault();
                done(event.currentTarget.value);
              } else if (event.key === 'Escape') {
                // Escape is the field's: the name is left as it was, and nothing else is put away.
                event.preventDefault();
                event.stopPropagation();
                done(null);
              }
            }}
            onFocusOut={(event) => settled.current || done(threw.current ? null : event.currentTarget.value)}
          />
        </span>
      ) : (
        <button type="button" class="ghost table-title-name" title={`${shown}: press to rename it`} onClick={() => {
            settled.current = false;
            threw.current = false;
            setNaming(true);
          }}>
          {shown}
        </button>
      )}
    </h1>
  );
}
