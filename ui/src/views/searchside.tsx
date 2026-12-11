// The Search panel: the search of everything, in the side panel, as the
// rail's other places show theirs. It asks what the dialog asks and shows
// what it finds the same way (`search.tsx`), narrowed to the panel's
// width: what is found stays listed as each is opened, so several can be
// opened one after another. The dialog is a press away at its head, and
// its keys (Ctrl and K, Ctrl, Shift and F) open it as they always did.
//
// What was typed, the kind looked among and what was last found are kept
// here, outside the panel's view, so that they are there when the panel
// comes back after another was shown; only for whoever typed them, and in
// no browser store, as the other panels' boxes keep theirs (`panelseek.tsx`).

import { signal } from '@preact/signals';
import { useEffect, useRef } from 'preact/hooks';
import { useSeekAsked } from '../seekasked.ts';
import { SEARCH_LIMIT } from '../api.ts';
import type { Hit } from '../api.ts';
import { touched } from '../phone.ts';
import { searchKeys } from '../shortcuts.ts';
import { me, searchEverything } from '../store.ts';
import { grab } from '../titlebar.tsx';
import { SideFold, useFocus } from '../ui.tsx';
import { found } from '../util.ts';
import type { Answer } from './search.tsx';
import { HitLine, hitKeys, HitsNone, KindPills, openHit, useSearched } from './search.tsx';

interface Kept {
  by: string;
  text: string;
  kind: Hit['kind'] | null;
  answer: Answer;
}
const NOTHING: Kept = { by: '', text: '', kind: null, answer: { hits: null, instead: null } };
const kept = signal<Kept>(NOTHING);

/** What the panel holds now: nothing where somebody else, who was signed in on this page before, left it. */
function keptNow(): Kept {
  const now = kept.value;
  return now.by === (me.value?.actor ?? '') ? now : NOTHING;
}

function keep(change: Partial<Omit<Kept, 'by'>>): void {
  kept.value = { ...keptNow(), ...change, by: me.value?.actor ?? '' };
}

/** Whether the keys in front of whoever reads are a Mac's, which say ⌘ for Ctrl. */
const mac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);

/** A window with another over its corner, on the rail's grid: what is here, opened over the page. */
const DIALOG = 'M3 6.5h8.5V15H3zM6.5 3H15v8.5h-3.5';

/** How long the box takes the caret back from what a hit opened, which is drawn by then. */
const KEPT_FOR = 600;

/**
 * Keeps the caret in `box` while what a hit opened is drawn, which may put it in a box of its own (a channel's
 * composer does), so that Up, Down and Enter go on through what was found. Not under a finger, where the panel is
 * put away as a hit opens; and not past anything pressed meanwhile, which is where the reader went.
 */
function caretKept(box: HTMLInputElement | null): void {
  if (!box || touched) return;
  const back = (event: FocusEvent) => {
    if (box.isConnected && event.target !== box) box.focus();
  };
  const done = () => {
    document.removeEventListener('focusin', back);
    document.removeEventListener('pointerdown', done, true);
  };
  document.addEventListener('focusin', back);
  document.addEventListener('pointerdown', done, true);
  setTimeout(done, KEPT_FOR);
  box.focus();
}

export function SearchSide() {
  const { text, kind, answer } = keptNow();
  const { hits, instead, chosen, setChosen } = useSearched(text, kind, answer, (next) => keep({ answer: next }));
  // The caret in the box as the panel is shown, as pressing a search anywhere puts it.
  const input = useFocus<HTMLInputElement>();
  useSeekAsked(input);
  useEffect(() => input.current?.setSelectionRange(text.length, text.length), []);
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }), [chosen]);
  // Opened, a hit stays listed and chosen, and the caret stays in the box: the next is a key or a press away.
  const open = (hit: Hit) => {
    setChosen(hits?.indexOf(hit) ?? 0);
    openHit(hit);
    caretKept(input.current);
  };
  const dialog = () => searchEverything(text.trim(), kind);
  return (
    <nav class="sidebar search-side" aria-label="Search">
      <div class="brand" onMouseDown={grab}>
        <span>Search</span>
        <span class="brand-acts">
          <button class="ghost icon brand-act" aria-label="Open in a dialog" title={`Open in a dialog (${searchKeys(mac)})`} onMouseDown={(event) => event.stopPropagation()} onClick={dialog}>
            <svg width="15" height="15" viewBox="0 0 18 18" aria-hidden="true">
              <path d={DIALOG} fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" stroke-linecap="round" />
            </svg>
          </button>
          <SideFold class="ghost icon side-fold" />
        </span>
      </div>
      <div class="panel-seek search-side-box">
        <div class="panel-seek-box">
          <input
            ref={input}
            type="search"
            aria-label="Search everything"
            placeholder="Search everything"
            title="Searches everything you may read. Up and Down choose among what is found, Enter opens it in a tab."
            value={text}
            onInput={(event) => keep({ text: event.currentTarget.value })}
            onKeyDown={(event) => {
              if (event.key === 'Escape' && text !== '') {
                // Emptying the box is all the key does while there is something in it.
                event.stopPropagation();
                keep({ text: '' });
              } else if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
                // The dialog, with what is typed here: the frame would open it empty.
                event.preventDefault();
                event.stopPropagation();
                dialog();
              } else hitKeys(event, hits, chosen, setChosen, open);
            }}
          />
        </div>
      </div>
      <KindPills kind={kind} onKind={(one) => keep({ kind: one })} class="search-side-kinds" />
      <div class="search-side-found faint" aria-live="polite">
        {hits ? found(hits.length, SEARCH_LIMIT) : ''}
        {instead && hits && hits.length > 0 && (
          <>
            {' · '}for <strong>{instead}</strong>
          </>
        )}
      </div>
      {/* The keys go on choosing where a hit was pressed and has the keyboard. */}
      <div class="search-side-hits" ref={list} role="listbox" aria-label="Results" onKeyDown={(event) => hitKeys(event, hits, chosen, setChosen, open)}>
        <HitsNone hits={hits} />
        {hits?.map((hit, index) => (
          <HitLine key={hit.reference} hit={hit} chosen={index === chosen} onChoose={() => setChosen(index)} onOpen={() => open(hit)} />
        ))}
      </div>
    </nav>
  );
}
