// The composer's tools, in a row under what is being written, beside the
// button that attaches a file.
//
// Each changes the text in the box (`format.ts` says how) and leaves the
// caret in it: pressing one does not take the caret out, so what was
// selected is still selected when the tool is used on it. The same row
// stands over a box written in as a document is (`writebox.tsx`), where
// each is used on its blocks and marks instead (`write/tooled.ts`).

import type { ComponentChildren, RefObject } from 'preact';
import { useMenuKeys } from './menukeys.ts';
import { useEffect, useRef, useState } from 'preact/hooks';
import { answers } from '../answering.ts';
import { runCommand } from '../commandlist.ts';
import { format } from '../format.ts';
import { contextsAt } from '../keyed.ts';
import { boundTo, keysSaid } from './keycaps.tsx';
import type { Tool, Written } from '../format.ts';
import { shown } from '../shortcuts.ts';
import { classes } from '../util.ts';
import { besideTool, Floating } from './offered.tsx';
import { vimArea } from './vimarea.ts';

/**
 * Makes what is in the box `next`. As though it had been typed, where the
 * browser can do that: then undoing takes the tool's work back like any
 * other writing.
 */
export function write(area: HTMLTextAreaElement, next: Written): void {
  const was = area.value;
  // Only what differs is written: what is the same before it and after it stays.
  let head = 0;
  while (head < was.length && head < next.text.length && was[head] === next.text[head]) head++;
  let tail = 0;
  while (tail < was.length - head && tail < next.text.length - head && was[was.length - 1 - tail] === next.text[next.text.length - 1 - tail]) tail++;
  const put = next.text.slice(head, next.text.length - tail);
  area.focus();
  if (was !== next.text) {
    area.setSelectionRange(head, was.length - tail);
    const typed = put === '' ? document.execCommand('delete') : document.execCommand('insertText', false, put);
    if (!typed || area.value !== next.text) {
      area.value = next.text;
      area.dispatchEvent(new Event('input', { bubbles: true }));
    }
  }
  area.setSelectionRange(next.from, next.to);
}

/** Runs a tool on a box of text as its button does: as the command of its name (`format.bold`), as its keys and the palette run it. */
export function runTool(box: HTMLTextAreaElement, tool: Tool): void {
  runCommand(`format.${tool}`, { el: box, here: contextsAt(box) });
}

/** Uses a tool on what is selected in the box. */
export function use(area: HTMLTextAreaElement | null, tool: Tool): void {
  if (area) write(area, format(tool, { text: area.value, from: area.selectionStart, to: area.selectionEnd }));
}

const line = { fill: 'none', stroke: 'currentColor', 'stroke-width': 1.4, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' } as const;
const Mark = ({ children }: { children: ComponentChildren }) => (
  <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true" {...line}>
    {children}
  </svg>
);

/** A tool: what it is called, the keys for it, and how it is drawn. */
const TOOLS: [Tool, string, string[], ComponentChildren][] = [
  ['bold', 'Bold', ['Mod', 'B'], <b>B</b>],
  ['italic', 'Italic', ['Mod', 'I'], <i>I</i>],
  ['underline', 'Underline', ['Mod', 'U'], <u>U</u>],
  ['strike', 'Strikethrough', ['Mod', 'Shift', 'X'], <s>S</s>],
  [
    'link',
    'Link',
    ['Mod', 'Shift', 'U'],
    <Mark>
      <path d="M6.8 9.2a2.6 2.6 0 0 0 3.7 0l2-2a2.6 2.6 0 0 0-3.7-3.7l-.7.7M9.2 6.8a2.6 2.6 0 0 0-3.7 0l-2 2a2.6 2.6 0 0 0 3.7 3.7l.7-.7" />
    </Mark>,
  ],
  [
    'numbers',
    'Numbered list',
    ['Mod', 'Shift', '7'],
    <Mark>
      <path d="M7 4h6.5M7 8h6.5M7 12h6.5M2.6 3.2l1-.6v3M2.4 10.4c.3-.5 1.7-.6 1.7.3 0 .7-1.7 1.3-1.7 2.1h1.8" />
    </Mark>,
  ],
  [
    'bullets',
    'Bulleted list',
    ['Mod', 'Shift', '8'],
    <Mark>
      <path d="M7 4h6.5M7 8h6.5M7 12h6.5" />
      <path d="M3.3 4h.01M3.3 8h.01M3.3 12h.01" stroke-width="2.4" />
    </Mark>,
  ],
  [
    'todo',
    'To-do list',
    [],
    <Mark>
      <rect x="1.8" y="2.3" width="4" height="4" rx="1" />
      <path d="m2.6 11.1 1 1 1.7-2M8 4.3h5.5M8 11.3h5.5" />
    </Mark>,
  ],
  [
    'quote',
    'Quotation',
    ['Mod', 'Shift', '9'],
    <Mark>
      <path d="M3 3v10" stroke-width="2" />
      <path d="M6.5 4.5h7M6.5 8h7M6.5 11.5h4.5" />
    </Mark>,
  ],
  [
    'code',
    'Code',
    ['Mod', 'Shift', 'C'],
    <Mark>
      <path d="m5.2 4.5-3.4 3.5 3.4 3.5M10.8 4.5l3.4 3.5-3.4 3.5M9 3l-2 10" />
    </Mark>,
  ],
  [
    'block',
    'Block of code',
    ['Mod', 'Alt', 'Shift', 'C'],
    <Mark>
      <rect x="1.8" y="2.5" width="12.4" height="11" rx="2" />
      <path d="m6.4 6.2-1.9 1.8 1.9 1.8M9.6 6.2l1.9 1.8-1.9 1.8" />
    </Mark>,
  ],
];

/** What a line can be, behind one button. */
const LINES: [Tool, string][] = [
  ['text', 'Text'],
  ['h1', 'Heading 1'],
  ['h2', 'Heading 2'],
  ['h3', 'Heading 3'],
];

/** Tools only a page's editor offers, where a box of text has no use for them: a message's boxes could not be ticked. */
const PAGES_ONLY: readonly Tool[] = ['todo'];

/** What a tool is called and its keys, as its button says them: what a row's "…" says of one off the row. */
export function toolSaid(tool: Tool): { name: string; keys: string } {
  const one = TOOLS.find(([each]) => each === tool);
  if (one) return { name: one[1], keys: keysOf(tool, one[2]) };
  return { name: LINES.find(([each]) => each === tool)?.[1] ?? tool, keys: '' };
}

/** The keys of a tool's command as the keymap has them now, the person's own among them; the composer's own where none is bound. */
const keysOf = (tool: Tool, held: string[]) => {
  const all = boundTo(`format.${tool}`);
  // The composer's own while it is bound; what the person bound instead where it is not.
  if (all.length === 0 || all.some((one) => one.keys === held.join('+').toLowerCase())) return keys(held);
  return keysSaid(all[0]!.keys);
};
const keys = (held: string[]) => {
  if (held.length === 0) return '';
  const mac = /Mac|iPhone|iPad/.test(navigator.platform);
  return held.map((key) => shown(key, mac)).join(mac ? ' ' : '+');
};
// Not to take the caret out of the box, which a press on a button would.
const stay = (event: Event) => event.preventDefault();

/**
 * The tools, used on the box of text `area`, or by `apply` where what is written is not a box of text. `offers` is
 * which of them there are, where that is not all of them; `tabbed` is false where the row is reached by its own key
 * and not by Tab, which goes on to the next input.
 */
export function Formatting({ area, apply, offers, tabbed = true, hide = [] }: { area?: RefObject<HTMLTextAreaElement | null>; apply?: (tool: Tool) => void; offers?: Tool[]; tabbed?: boolean; hide?: readonly string[] }) {
  // Each is the command of its name (`format.bold`), run on the box, as its keys and the palette run it; a box
  // written as a document is told by `apply`, and its own element answers the command (`write/boxed.ts`).
  const used = (tool: Tool) => {
    const box = area?.current ?? null;
    if (apply || !box) return apply?.(tool);
    runTool(box, tool);
  };
  // The box of text says what the commands do to it: the tools, used on what is selected in it.
  useEffect(() => {
    const box = area?.current;
    if (apply || !box) return;
    const unanswered = answers(box, { tool: (tool) => (use(box, tool), true), focus: () => box.focus() });
    // Vim mode works in the box too, where the person turned it on.
    const unvimmed = vimArea(box);
    return () => {
      unanswered();
      unvimmed();
    };
  }, [area?.current, apply]);
  // What is offered, less what is off the row under its "…" (`hide`, `views/toolsfolded.tsx`).
  const offered = <T extends [Tool, ...unknown[]]>(tools: T[]) => (offers ? tools.filter(([tool]) => offers.includes(tool)) : tools.filter(([tool]) => !PAGES_ONLY.includes(tool))).filter(([tool]) => !hide.includes(tool));
  const tab = tabbed ? undefined : -1;
  // What a tool is, with its keys: the composer draws its own (`composer.css`), and everywhere else it is said as any control's is (`tips.ts`).
  const tip = (words: string) => (apply ? { title: words } : { 'data-tip': words });
  const [open, setOpen] = useState(false);
  const menu = useRef<HTMLSpanElement>(null);
  // The menu is on the page's body (`offered.tsx`): a press in it is not one outside.
  const kinds = useRef<HTMLDivElement>(null);
  const kindFrom = useRef<HTMLButtonElement>(null);
  // Kind of line's menu, by keys as any menu is (`menukeys.ts`).
  useMenuKeys(kinds, open, () => setOpen(false), kindFrom);
  useEffect(() => {
    if (!open) return;
    const away = (event: Event) => {
      const inside = menu.current?.contains(event.target as Node) || kinds.current?.contains(event.target as Node);
      if (event instanceof KeyboardEvent ? event.key === 'Escape' : !inside) setOpen(false);
    };
    window.addEventListener('pointerdown', away);
    window.addEventListener('keydown', away);
    return () => {
      window.removeEventListener('pointerdown', away);
      window.removeEventListener('keydown', away);
    };
  }, [open]);
  const button = ([tool, name, held, mark]: (typeof TOOLS)[number]) => (
    <button key={tool} type="button" class="ghost icon" tabIndex={tab} aria-label={name} {...tip(keysOf(tool, held) ? `${name} (${keysOf(tool, held)})` : name)} onMouseDown={stay} onClick={() => used(tool)}>
      {mark}
    </button>
  );
  const [first, second, third] = [offered(TOOLS.slice(0, 4)), offered(TOOLS.slice(4, 8)), offered(TOOLS.slice(8))];
  const lines = !hide.includes('lines');
  return (
    <div class="format" role="toolbar" aria-label="Formatting">
      {first.map(button)}
      {lines && <span class="format-lines" ref={menu}>
        <button ref={kindFrom} type="button" tabIndex={tab} class={classes('ghost icon wide', open && 'on')} aria-label="Kind of line" {...tip('Text, or a heading')} aria-haspopup="menu" aria-expanded={open} onMouseDown={stay} onClick={() => setOpen(!open)}>
          ¶<span class="faint">▾</span>
        </button>
        {open && (
          // Over what is above it, moving nothing, and over whatever the composer is drawn in: the tools are at the foot of the window.
          <Floating beside={() => besideTool(menu.current?.querySelector('button') ?? null)} own={kinds} class="format-menu" role="menu" label="Kind of line">
            {offered(LINES).map(([tool, name]) => (
              <button
                key={tool}
                type="button"
                role="menuitem"
                class={`ghost line-${tool}`}
                onMouseDown={stay}
                onClick={() => {
                  setOpen(false);
                  used(tool);
                }}
              >
                {name}
              </button>
            ))}
          </Floating>
        )}
      </span>}
      {(first.length > 0 || lines) && second.length > 0 && <span class="format-rule" />}
      {second.map(button)}
      {(first.length > 0 || lines || second.length > 0) && third.length > 0 && <span class="format-rule" />}
      {third.map(button)}
    </div>
  );
}
