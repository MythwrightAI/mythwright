// A page's Title as the first of its Properties in its drawer's Details (the owner: the drawer says no name of its own
// beside the page that says it, and Details has it as a field). Changed in place, as the breadcrumb renames it: pressed,
// a field with the title chosen; Enter or leaving it keeps what was typed, as `titled` has it, and Escape keeps nothing.

import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { toast } from '../store.ts';
import { titled } from '../topicpage.ts';

/** The line of the title: its label and its value, a field while it is changed where whoever reads may change it (`set`). */
export function TitleLine({ title, set }: { title: string; set?: (title: string) => Promise<unknown> }) {
  const [naming, setNaming] = useState(false);
  const field = useRef<HTMLInputElement>(null);
  // Escape puts the field away without keeping; the leaving that follows then keeps nothing.
  const dropped = useRef(false);
  useLayoutEffect(() => {
    if (!naming) return;
    dropped.current = false;
    field.current?.focus();
    field.current?.select();
  }, [naming]);
  const keep = async (typed: string) => {
    setNaming(false);
    if (dropped.current || !set) return;
    const { title: now, refused } = titled(typed);
    if (refused) return toast(refused, true);
    if (now !== title) await set(now);
  };
  return (
    <div class="doc-prop" data-prop="title">
      <dt class="faint" title="Title. What the page is called, as its path says it">
        Title
      </dt>
      <dd>
        {naming ? (
          <input
            ref={field}
            class="doc-prop-title"
            aria-label="Title"
            defaultValue={title}
            onFocusOut={(event) => void keep(event.currentTarget.value)}
            onKeyDown={(event) => {
              if (event.key === 'Enter') {
                event.preventDefault();
                event.currentTarget.blur();
              } else if (event.key === 'Escape') {
                event.preventDefault();
                event.stopPropagation();
                dropped.current = true;
                event.currentTarget.blur();
              }
            }}
          />
        ) : set ? (
          <button type="button" class="ghost doc-prop-value" aria-label={`Title: ${title}`} title="Rename it" onClick={() => setNaming(true)}>
            <span class="truncate">{title}</span>
          </button>
        ) : (
          <span class="doc-prop-value closed">{title}</span>
        )}
      </dd>
    </div>
  );
}
