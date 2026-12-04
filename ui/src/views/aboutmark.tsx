// What a panel is, said behind a question mark in its head rather than as a paragraph over what it holds: pointed at,
// the words are its title; pressed, they open under it, and close again as it is pressed or the focus goes elsewhere.

import { useState } from 'preact/hooks';
import { signs } from './signs.tsx';

export function AboutMark({ about }: { about: string }) {
  const [open, setOpen] = useState(false);
  return (
    <span class="about-mark" onFocusOut={(event) => !event.currentTarget.contains(event.relatedTarget as Node | null) && setOpen(false)}>
      <button type="button" class="ghost icon about-mark-press" aria-label="About this" title={about} aria-expanded={open} onClick={() => setOpen(!open)}>
        {signs.question()}
      </button>
      {open && (
        <p class="about-mark-said" role="note" tabIndex={-1}>
          {about}
        </p>
      )}
    </span>
  );
}

/** What a drawer says of itself, where it says anything. */
export function drawerAbout(drawer: { about?: () => string | null }): string | null {
  return drawer.about?.() ?? null;
}
