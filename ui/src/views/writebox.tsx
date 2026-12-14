// A field of a form that holds Markdown, written in as a document is: a
// card's details, and a long field of a row. What is typed is shown as
// what it means as it is typed (a heading as a heading, a list as a list),
// the composer's tools stand over it with the composer's keys, and Source
// shows the Markdown it holds, to be read and written as text. What is
// kept is that Markdown, every block nobody changed as it was written
// (`write/kept.ts`), so that `mw`, agents and the API read and write it as
// before.
//
// It is one input among the form's: Tab goes on to the next input, the row
// of tools is reached with Alt and F10 (and left with Escape, the arrows
// going along it), and in a form closed to whoever reads it nothing can be
// written in it. The editor is fetched the first time one is drawn; until
// then the box stands as tall as it will be, so nothing moves as it comes.

import { useEffect, useRef, useState } from 'preact/hooks';
import { newline, toolFor } from '../format.ts';
import type { Tool } from '../format.ts';
import { partMissing } from '../store.ts';
import { classes } from '../util.ts';
import type { Box } from '../write/boxed.ts';
import type { Picturing } from '../write/pictured.ts';
import { BOX_TOOLS } from '../write/boxtools.ts';
import { diffsDrawn } from './codeblock.tsx';
import { Formatting, use, write } from './formatting.tsx';

/** Whether whoever reads the form may not write in it: closed by the form itself (a `fieldset` closed round it). */
const closedIn = (box: HTMLElement | null) => !!box?.closest('fieldset:disabled');

export function WriteBox({
  label,
  value,
  onChange,
  class: named,
  lines = 20,
  picturing,
}: {
  /** What the field is called: said over it, and by whatever reads the page aloud. */
  label: string;
  value: string;
  onChange: (markdown: string) => void;
  class?: string;
  /** How many lines tall it is as it opens, before what it holds makes it taller. */
  lines?: number;
  /** Where it takes pictures and files pasted and dropped (a record's form): none where there is no record yet. */
  picturing?: Picturing;
}) {
  const field = useRef<HTMLDivElement>(null);
  const host = useRef<HTMLDivElement>(null);
  const area = useRef<HTMLTextAreaElement>(null);
  const editor = useRef<Box | null>(null);
  const tools = useRef<HTMLDivElement>(null);
  const [source, setSource] = useState(false);
  // Where the link being made leads, while it is asked; and whether the words were a link already.
  const [asking, setAsking] = useState<{ href: string; had: boolean } | null>(null);
  const address = useRef<HTMLInputElement>(null);
  // What the box holds now, and what it said that the form has not yet handed back: the form hands back each of
  // those in turn, a drawing or more behind what is typed, and none of them is something written elsewhere.
  const said = useRef(value);
  const unanswered = useRef<string[]>([]);
  const latest = useRef({ onChange, label, picturing });
  latest.current = { onChange, label, picturing };

  const told = (markdown: string) => {
    said.current = markdown;
    unanswered.current.push(markdown);
    latest.current.onChange(markdown);
  };
  const askLink = () => {
    const href = editor.current?.linkAt() ?? null;
    setAsking({ href: href ?? 'https://', had: href !== null });
  };

  useEffect(() => {
    if (source) return;
    let gone = false;
    let made: Box | null = null;
    void import('../write/boxed.ts').then(({ createBox }) => {
      if (gone || !host.current) return;
      made = createBox({
        parent: host.current,
        markdown: said.current,
        label: latest.current.label,
        onChange: told,
        onLink: askLink,
        picturing: latest.current.picturing,
        // A change written as a block in the language `diff` (a three-way merge's card) is drawn as one (card 1281).
        drawing: diffsDrawn,
        editable: !closedIn(field.current),
      });
      editor.current = made;
    }, partMissing);
    return () => {
      gone = true;
      made?.destroy();
      editor.current = null;
    };
  }, [source]);
  // Written elsewhere (the form begun again, a draft given back), it shows what it is now.
  useEffect(() => {
    const back = unanswered.current.indexOf(value);
    if (back >= 0) {
      unanswered.current.splice(0, back + 1);
      return;
    }
    if (value === said.current) return;
    unanswered.current = [];
    said.current = value;
    editor.current?.replace(value);
  }, [value]);
  // Closed or opened as the form is, whenever it is drawn.
  useEffect(() => editor.current?.editable(!closedIn(field.current)));
  useEffect(() => {
    if (asking) address.current?.select();
  }, [asking !== null]);

  const apply = (tool: Tool) => {
    if (source) return use(area.current, tool);
    if (tool === 'link') return askLink();
    editor.current?.use(tool);
  };
  const linked = (href: string | null) => {
    setAsking(null);
    if (href === null) return editor.current?.focus();
    editor.current?.link(href);
  };
  const toWriting = () => (source ? area.current?.focus() : editor.current?.focus());
  // Along the row of tools with the arrows, as a toolbar is; Escape is back in the box.
  const along = (event: KeyboardEvent) => {
    const all = [...(tools.current?.querySelectorAll<HTMLButtonElement>('button:not(:disabled)') ?? [])];
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    if (at < 0) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      return toWriting();
    }
    const step = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0;
    if (event.key === 'Home' || event.key === 'End') all[event.key === 'Home' ? 0 : all.length - 1]?.focus();
    else if (step) all[(at + step + all.length) % all.length]?.focus();
    else return;
    event.preventDefault();
  };
  const toTools = (event: KeyboardEvent) => {
    if (event.key !== 'F10' || !event.altKey) return;
    event.preventDefault();
    tools.current?.querySelector<HTMLButtonElement>('button:not(:disabled)')?.focus();
  };

  return (
    <div ref={field} class={classes('write-field', named && `${named}-field`)} onKeyDown={toTools}>
      <span class="write-field-name" onClick={toWriting}>
        {label}
      </span>
      <div class={classes('write-box', named, source && 'source')} style={{ '--lines': lines }}>
        <div class="write-box-tools" ref={tools} onKeyDown={along}>
          <Formatting apply={apply} offers={BOX_TOOLS} tabbed={false} />
          <span class="grow" />
          <button
            type="button"
            tabIndex={-1}
            class={classes('ghost write-box-source', source && 'on')}
            aria-pressed={source}
            data-tip={source ? 'Show it formatted, as it reads' : 'Show the Markdown it is kept as, to read and write as text'}
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => {
              setAsking(null);
              setSource(!source);
            }}
          >
            Source
          </button>
        </div>
        {asking && (
          <div class="write-box-link" role="group" aria-label="Link">
            <input
              ref={address}
              aria-label="Where the link leads"
              value={asking.href}
              onInput={(event) => setAsking({ ...asking, href: event.currentTarget.value })}
              onKeyDown={(event) => {
                if (event.key === 'Enter') {
                  event.preventDefault();
                  linked(asking.href);
                } else if (event.key === 'Escape') {
                  event.preventDefault();
                  event.stopPropagation();
                  linked(null);
                }
              }}
            />
            <button type="button" onClick={() => linked(asking.href)}>
              {asking.had ? 'Change' : 'Link'}
            </button>
            {asking.had && (
              <button type="button" class="ghost" onClick={() => linked('')}>
                Remove link
              </button>
            )}
          </div>
        )}
        {source ? (
          <textarea
            ref={area}
            class="write-box-source-text mono"
            aria-label={label}
            spellcheck={false}
            value={value}
            onInput={(event) => told(event.currentTarget.value)}
            onKeyDown={(event) => {
              const tool = toolFor(event);
              if (tool) {
                event.preventDefault();
                if (BOX_TOOLS.includes(tool)) use(event.currentTarget, tool);
                return;
              }
              // In a list, the next line is the next item, as in the composer.
              if (event.key === 'Enter' && !event.isComposing && !event.ctrlKey && !event.metaKey) {
                const box = event.currentTarget;
                const next = newline({ text: box.value, from: box.selectionStart, to: box.selectionEnd });
                if (next) {
                  event.preventDefault();
                  write(box, next);
                }
              }
            }}
          />
        ) : (
          <div class="write-box-host" ref={host} />
        )}
      </div>
    </div>
  );
}
