// Where a page is, at the left of its top row: its wiki and each page above
// it, each pressed to open it, and its own title as the path's end, always
// (the owner, card 848: "just move the title to the breadcrumb by
// default"). A long path keeps the wiki and the last two, and the rest are a
// menu under `…`.
//
// The title is the page's heading. Whoever may change the page renames it in
// place there: pressed (or Enter on it), its words become a field in the
// part's own box, as wide as what is written in it; Enter keeps it, as does
// leaving the field, and Escape leaves it as it was. A page just made from
// another's foot opens with its title chosen there, to be written. What is
// said beside it while the page is written (who is here, how saving stands)
// and its status, where it is a tracked question, come after it.
//
// It was once drawn only as the title left the view, and took the page to
// its top when pressed (card 816): that went with card 848, the title being
// here from the first.

import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { openTab, toast } from '../store.ts';
import { classes } from '../util.ts';
import { titled } from '../topicpage.ts';
import { freshPages } from '../topicshown.ts';
import { crumbsOf } from '../wikipage.ts';
import type { Named } from '../wikipage.ts';
import { TopicIcon } from './pageicon.tsx';
import { offer } from './rowmenu.tsx';
import { pageHref } from './topicarticle.tsx';

/** The pages above it, and `end` after them: its title. */
function Parts({ path, end }: { path: Named[]; end: ComponentChildren }) {
  const { shown, folded } = crumbsOf(path);
  const fold = (event: MouseEvent) => {
    const from = event.currentTarget as HTMLElement;
    const box = from.getBoundingClientRect();
    const items = folded.map((page) => ({ label: page.title, act: () => openTab({ kind: 'topic', id: page.id, title: page.title }) }));
    offer({ x: box.left, y: box.bottom + 2 }, items, { from, label: 'The pages between' });
  };
  const sep = (
    <span class="topic-path-sep" aria-hidden="true">
      ›
    </span>
  );
  return (
    <>
      {shown.map((page, at) => (
        <span class="topic-path-part" key={page === 'fold' ? 'fold' : page.id}>
          {at > 0 && sep}
          {page === 'fold' ? (
            <button type="button" class="ghost topic-path-fold" aria-haspopup="menu" aria-label={`${folded.length} pages between`} onClick={fold}>
              …
            </button>
          ) : (
            <a class="topic-path-page" href={pageHref(page)} title={at === shown.length - 1 ? `Up to ${page.title}` : page.title}>
              <TopicIcon id={page.id} size={13} />
              {page.title}
            </a>
          )}
        </span>
      ))}
      <span class="topic-path-part is-end" key="end">
        {path.length > 0 && sep}
        {end}
      </span>
    </>
  );
}

/** What renaming the page in its path needs: whether it may, and what is said once it was renamed. */
export interface Renaming {
  onSaved: () => void;
}

/** The page's title at the path's end, renamed in place where `renaming` is given. */
function Title({ id, title, renaming }: { id: string; title: string; renaming?: Renaming }) {
  const [naming, setNaming] = useState(false);
  const settled = useRef(false);
  const field = useRef<HTMLInputElement>(null);
  // Whether the person is leaving the field themselves: a press anywhere else, or Tab from it. The keyboard taken from it
  // by anything else (the article's editor given it as it joins its room) is no leaving, and keeps nothing (card 848).
  const leaving = useRef(false);
  useEffect(() => {
    if (!naming) return;
    settled.current = false;
    leaving.current = false;
    field.current?.focus();
    field.current?.select();
    const pressed = (event: PointerEvent) => {
      if (!(event.target instanceof Node && field.current?.contains(event.target))) leaving.current = true;
    };
    document.addEventListener('pointerdown', pressed, true);
    return () => document.removeEventListener('pointerdown', pressed, true);
  }, [naming]);
  // A page just made opens with its title chosen in its field, to be written.
  useEffect(() => {
    if (renaming && freshPages.delete(id)) setNaming(true);
  }, [id]);
  const keep = async (typed: string) => {
    const { title: now, refused } = titled(typed);
    if (refused) return toast(refused, true);
    if (now === title) return;
    try {
      await api.setRecord(id, { title: now });
      renaming?.onSaved();
    } catch (error) {
      toast(error instanceof Error ? error.message : String(error), true);
    }
  };
  if (!renaming) {
    return (
      <h1 class="topic-page-title topic-path-title" tabIndex={-1} title={title}>
        <TopicIcon id={id} size={13} />
        <span class="topic-path-name">{title}</span>
      </h1>
    );
  }
  return (
    <h1 class={classes('topic-page-title', 'topic-path-title', naming && 'is-naming')}>
      <TopicIcon id={id} size={13} />
      {naming ? (
        // As wide as what is written in it: the field and its words, unseen, share one cell (`pagewhere.css`).
        <span class="topic-path-sized" data-words={title}>
          <input
            class="topic-path-field"
            aria-label="Title"
            defaultValue={title}
            maxLength={200}
            size={1}
            ref={field}
            onInput={(event) => {
              const field = event.currentTarget;
              if (field.parentElement) field.parentElement.dataset.words = field.value;
            }}
            onKeyDown={(event) => {
              if (event.key === 'Tab') leaving.current = true;
              if (event.key === 'Enter') {
                event.preventDefault();
                settled.current = true;
                setNaming(false);
                void keep(event.currentTarget.value);
              } else if (event.key === 'Escape') {
                // Escape is the field's: the title is left as it was, and nothing else is put away.
                event.preventDefault();
                event.stopPropagation();
                settled.current = true;
                setNaming(false);
              }
            }}
            onFocusOut={(event) => {
              if (settled.current) return;
              const own = event.currentTarget;
              // Not left by the person (the editor took the keyboard, or the window went behind another): the field stays
              // open with what is written in it, and has the keyboard back where the window has it.
              if (!leaving.current || !document.hasFocus()) {
                requestAnimationFrame(() => {
                  if (own.isConnected && !settled.current && document.hasFocus()) own.focus({ preventScroll: true });
                });
                return;
              }
              settled.current = true;
              setNaming(false);
              void keep(event.currentTarget.value);
            }}
          />
        </span>
      ) : (
        <button type="button" class="ghost topic-path-name" title={`${title}: press to rename it`} onClick={() => setNaming(true)}>
          {title}
        </button>
      )}
    </h1>
  );
}

/**
 * Where the page is, its title at the end: renamed in place where `renaming` is given. `after` is what is said beside
 * the title (its status, who is here, how saving stands).
 */
export function PageWhere({ path, id, title, renaming, after }: { path: Named[]; id: string; title: string; renaming?: Renaming; after?: ComponentChildren }) {
  return (
    <nav class="topic-path" aria-label="Where it is">
      <Parts path={path} end={<Title key={id} id={id} title={title} renaming={renaming} />} />
      {after && <span class="topic-path-kept">{after}</span>}
    </nav>
  );
}
