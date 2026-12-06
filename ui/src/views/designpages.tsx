// Which page of a design canvas is shown, chosen at the top of its layers
// (card 811; Figma's pages): a button saying the page's name, opening a
// list of the pages with New page at its end, each renamed in place or
// removed by the two quiet buttons at its end. The arrows go up and down
// the list; Enter chooses; Escape closes it.

import { useRef, useState } from 'preact/hooks';
import type { Page } from '../designscreen.ts';
import { Popover } from './popover.tsx';
import { signs } from './signs.tsx';

export interface PagePickProps {
  pages: Page[];
  page: Page | null;
  writes: boolean;
  onPage: (id: string) => void;
  onAdd: () => void;
  onRename: (id: string, name: string) => void;
  onRemove: (id: string) => void;
}

export function PagePick({ pages, page, writes, onPage, onAdd, onRename, onRemove }: PagePickProps) {
  const opener = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const [renaming, setRenaming] = useState<string | null>(null);
  const close = () => (setOpen(false), setRenaming(null));
  const moved = (event: KeyboardEvent) => {
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
    const lines = [...(event.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('.canvas-page-line')];
    const at = lines.indexOf(document.activeElement as HTMLElement);
    event.preventDefault();
    lines[(at + (event.key === 'ArrowDown' ? 1 : lines.length - 1)) % lines.length]?.focus();
  };
  // A name is taken once: by Enter, or by the field being left; Escape takes none. The field going away is a blur too.
  const settled = useRef(false);
  const startRenaming = (id: string) => ((settled.current = false), setRenaming(id));
  const renamed = (id: string, name: string) => {
    if (settled.current) return;
    settled.current = true;
    const was = pages.find((one) => one.id === id)?.name;
    if (name.trim() && name.trim() !== was) onRename(id, name.trim());
    setRenaming(null);
  };
  return (
    <>
      <button ref={opener} type="button" class="ghost canvas-page-pick" aria-haspopup="dialog" aria-expanded={open} aria-label={`Page: ${page?.name ?? ''}`} title="Choose the page, add one, rename or remove one" onClick={() => (open ? close() : setOpen(true))}>
        <span class="truncate">{page?.name ?? ''}</span>
        {signs.chevron()}
      </button>
      {open && (
        <Popover opener={opener} label="Pages" class="canvas-page-list" width={240} first=".canvas-page-line[aria-current='page']" onClose={close}>
          <ul role="list" onKeyDown={moved}>
            {pages.map((one) => (
              <li key={one.id} class="canvas-page-row" data-page-layer={one.id}>
                {renaming === one.id ? (
                  <input
                    class="canvas-page-name"
                    aria-label="The page's name"
                    data-own-escape
                    defaultValue={one.name}
                    ref={(field) => void (field && document.activeElement !== field && (field.focus(), field.select()))}
                    onKeyDown={(event) => {
                      if (event.key === 'Enter') renamed(one.id, event.currentTarget.value);
                      if (event.key === 'Escape') ((settled.current = true), setRenaming(null));
                    }}
                    onFocusOut={(event) => renamed(one.id, event.currentTarget.value)}
                  />
                ) : (
                  <button type="button" class="ghost canvas-page-line" aria-current={one.id === page?.id ? 'page' : undefined} onClick={() => (onPage(one.id), close(), opener.current?.focus())}>
                    <span class="truncate">{one.name}</span>
                  </button>
                )}
                {writes && renaming !== one.id && (
                  <span class="canvas-page-acts">
                    <button type="button" class="ghost icon" aria-label={`Rename ${one.name}`} title="Rename" onClick={() => startRenaming(one.id)}>
                      {signs.pencil()}
                    </button>
                    <button type="button" class="ghost icon" aria-label={`Remove ${one.name}`} title={pages.length < 2 ? 'A canvas keeps one page at least' : 'Remove the page; its screens are kept'} disabled={pages.length < 2} onClick={() => onRemove(one.id)}>
                      {signs.bin()}
                    </button>
                  </span>
                )}
              </li>
            ))}
          </ul>
          {writes && (
            <button type="button" class="ghost canvas-page-new" onClick={() => (onAdd(), close(), opener.current?.focus())}>
              {signs.plus()} New page
            </button>
          )}
        </Popover>
      )}
    </>
  );
}
