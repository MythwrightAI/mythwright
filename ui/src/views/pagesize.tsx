// The control beside a pager that says how many rows a page shows and drops
// down the same choices the Tools panel's Load limit has (`loadpart.tsx`).

import { useRef, useState } from 'preact/hooks';
import { loadSaid } from '../paging.ts';
import type { PagedAs } from '../paging.ts';
import { Dropdown } from './dropdown.tsx';
import { LoadPart } from './loadpart.tsx';

/** What a view says of how many rows a page shows, how it is laid out, and what changes it. */
export interface Sizes {
  said: number | null;
  as: PagedAs;
  onPages: (said: number | null) => void;
}

export function PageSize({ size, sizes }: { size: number; sizes: Sizes }) {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const close = () => setOpen(false);
  return (
    <>
      <button ref={button} type="button" class="ghost pager-size" aria-haspopup="dialog" aria-expanded={open} title="How many a page shows" onClick={() => setOpen(!open)}>
        {loadSaid(size)}
        <span class="faint" aria-hidden="true">
          ▾
        </span>
      </button>
      {open && button.current && (
        <Dropdown opener={button.current} label="How many a page shows" width={260} onClose={close}>
          <LoadPart
            {...sizes}
            onDone={() => {
              close();
              // The keyboard is in the view again before the page is drawn another way, which may take this control with it.
              button.current?.focus();
            }}
          />
        </Dropdown>
      )}
    </>
  );
}
