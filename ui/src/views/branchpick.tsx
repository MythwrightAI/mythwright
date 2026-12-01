// The branch an environment is loaded from (`envrun.tsx`): a field that says
// the branch chosen, its commit and subject in fainter words, and under it
// a list of every branch to choose from, a line a branch over its commit
// and subject, narrowed by what is typed in the list's own box. It is the
// app's own list, as the agent picker's is (`listPlaced`): placed under
// the field, or over it, and kept inside the window, never cut off by it
// as a browser's own list of a long choice was. The arrows mark a line,
// Enter takes it, Escape puts the list away.

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { type Branch, short } from '../envrun.ts';
import { listPlaced } from '../memberadded.ts';
import { classes } from '../util.ts';

/** The branches whose name or subject has every word of `typed`, in the order they are listed. */
export function branchesFound(all: Branch[], typed: string): Branch[] {
  const words = typed.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return all;
  return all.filter((one) => {
    const said = `${one.name} ${short(one.commit)} ${one.subject ?? ''}`.toLowerCase();
    return words.every((word) => said.includes(word));
  });
}

export function BranchPick({ branches, value, onPick }: { branches: Branch[]; value: string; onPick: (name: string) => void }) {
  const [open, setOpen] = useState(false);
  const [typed, setTyped] = useState('');
  const [marked, setMarked] = useState(0);
  const field = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const box = useRef<HTMLInputElement>(null);
  const [at, setAt] = useState<{ left: number; top: number; width: number; most: number | null } | null>(null);
  const shown = branchesFound(branches, typed);
  const now = branches.find((one) => one.name === value);

  // Placed as it opens and as the window or the list changes, inside the window.
  useLayoutEffect(() => {
    if (!open || !field.current || !list.current) return;
    const place = () => {
      const f = field.current!.getBoundingClientRect();
      const width = Math.max(f.width, Math.min(520, window.innerWidth - 16));
      setAt(listPlaced({ left: f.left, top: f.top, bottom: f.bottom, width }, list.current!.scrollHeight, { width: window.innerWidth, height: window.innerHeight }));
    };
    place();
    window.addEventListener('resize', place);
    return () => window.removeEventListener('resize', place);
  }, [open, shown.length]);
  useEffect(() => {
    if (!open) return;
    setMarked(Math.max(0, shown.findIndex((one) => one.name === value)));
    box.current?.focus();
    const away = (event: MouseEvent) => {
      const target = event.target as Node;
      if (!list.current?.contains(target) && !field.current?.contains(target)) setOpen(false);
    };
    document.addEventListener('mousedown', away);
    return () => document.removeEventListener('mousedown', away);
  }, [open]);
  useEffect(() => list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }), [marked, open]);

  const take = (name: string) => {
    onPick(name);
    setOpen(false);
    setTyped('');
    field.current?.focus();
  };
  const keys = (event: KeyboardEvent) => {
    if (event.key === 'ArrowDown') setMarked((was) => Math.min(shown.length - 1, was + 1));
    else if (event.key === 'ArrowUp') setMarked((was) => Math.max(0, was - 1));
    else if (event.key === 'Enter' && shown[marked]) take(shown[marked]!.name);
    else if (event.key === 'Escape') {
      setOpen(false);
      field.current?.focus();
    } else return;
    event.preventDefault();
    event.stopPropagation();
  };

  return (
    <>
      <button
        ref={field}
        type="button"
        class="branch-field"
        aria-label="The branch to load it from"
        aria-haspopup="listbox"
        aria-expanded={open}
        title={now ? `${now.name} · ${short(now.commit)}${now.subject ? ` · ${now.subject}` : ''}` : undefined}
        onClick={() => setOpen(!open)}
        onKeyDown={(event) => {
          // Escape before the list's box has the keyboard is still the list's, and never the drawer's.
          if (event.key === 'Escape' && open) (event.preventDefault(), event.stopPropagation(), setOpen(false));
          else if (event.key === 'ArrowDown' || event.key === 'Enter' || event.key === ' ') (event.preventDefault(), setOpen(true));
        }}
      >
        <span class="branch-name">{now?.name ?? value}</span>
        {now && (
          <span class="branch-said faint">
            {short(now.commit)}
            {now.subject && ` · ${now.subject}`}
          </span>
        )}
        <span class="branch-caret" aria-hidden="true">
          ▾
        </span>
      </button>
      {open && (
        <div ref={list} class="branch-list" style={at ? { left: `${at.left}px`, top: `${at.top}px`, width: `${at.width}px`, maxHeight: at.most !== null ? `${at.most}px` : undefined } : { visibility: 'hidden' }}>
          <input ref={box} type="search" class="branch-find" aria-label="Find a branch" placeholder="Find a branch" value={typed} onInput={(event) => (setTyped(event.currentTarget.value), setMarked(0))} onKeyDown={keys} />
          <div role="listbox" aria-label="Branches" class="branch-lines">
            {shown.map((one, index) => (
              <button
                key={one.name}
                type="button"
                role="option"
                aria-selected={index === marked}
                class={classes('branch-line', one.name === value && 'chosen')}
                onMouseEnter={() => setMarked(index)}
                onClick={() => take(one.name)}
              >
                <span class="branch-name">{one.name}</span>
                <span class="branch-said faint">
                  <code>{short(one.commit)}</code>
                  {one.subject && ` ${one.subject}`}
                </span>
              </button>
            ))}
            {shown.length === 0 && <p class="faint branch-none">No branch has all of “{typed}”.</p>}
          </div>
        </div>
      )}
    </>
  );
}
