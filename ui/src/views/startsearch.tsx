// The search at the top of the start page, as a browser's new tab has its
// box: everything its reader may read, asked and listed as the dialog and
// the Search panel ask and list it (`search.tsx`). A new tab opens with the
// keyboard in it (`blanktab.ts`); what is opened from a new tab takes its
// place, and from the start page there always was, opens beside it.
//
// Nothing is listed while nothing is typed: the start page under it is the
// Setup Guide, which is what is worth reading then.

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { SEARCH_LIMIT } from '../api.ts';
import type { Hit } from '../api.ts';
import { searchAsked } from '../blanktab.ts';
import { found } from '../util.ts';
import { HitLine, hitKeys, HitsNone, openHit, useSearched } from './search.tsx';

/** The box and what it finds, on the start page that is tab `at`. */
export function StartSearch({ at }: { at: string }) {
  const [text, setText] = useState('');
  const { hits, chosen, setChosen } = useSearched(text, null);
  const input = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLDivElement>(null);
  // Asked for this page (a new tab, or the + pressed again while one shows): the keyboard is in the box. Read where
  // the page is drawn, so that a page drawn after the asking still finds it asked.
  const asked = searchAsked.value;
  useLayoutEffect(() => {
    if (asked?.key !== at) return;
    input.current?.focus();
    searchAsked.value = null;
  }, [asked]);
  useEffect(() => list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }), [chosen]);
  const open = (hit: Hit) => openHit(hit);
  return (
    <div class="start-search">
      <input
        ref={input}
        type="search"
        class="start-search-box"
        aria-label="Search everything"
        placeholder="Search everything"
        title="Searches everything you may read. Up and Down choose among what is found, Enter opens it."
        value={text}
        onInput={(event) => setText(event.currentTarget.value)}
        onKeyDown={(event) => {
          // Emptying the box is all Escape does while there is something in it.
          if (event.key === 'Escape' && text !== '') {
            event.stopPropagation();
            setText('');
          } else hitKeys(event, hits, chosen, setChosen, open);
        }}
      />
      {text.trim() !== '' && (
        <div class="start-search-hits" ref={list} role="listbox" aria-label="Results" onKeyDown={(event) => hitKeys(event, hits, chosen, setChosen, open)}>
          <div class="faint start-search-found" aria-live="polite">
            {hits ? found(hits.length, SEARCH_LIMIT) : ''}
          </div>
          <HitsNone hits={hits} />
          {hits?.map((hit, index) => (
            <HitLine key={hit.reference} hit={hit} chosen={index === chosen} onChoose={() => setChosen(index)} onOpen={() => open(hit)} />
          ))}
        </div>
      )}
    </div>
  );
}
