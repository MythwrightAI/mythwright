// The bar over words chosen, as it is drawn: the marks most often wanted
// (bold, italic, underline, struck through, code, a link), a colour of the
// words and a colour under them from the theme's palette (`inks.ts`), what
// the line is turned into, Comment where the page takes comments, and
// Visualise where an agent can be asked for a moving picture of them. The
// block editor shows it over a selection while it is written
// (`formatbar.ts`), and a topic's article over one while it is read
// (`views/readbar.ts`), where anything chosen opens it to be written with
// that done: the same bar, so that what is done to words is found in one
// place.
//
// It is plain DOM with nothing of the editor in it, so that a page read
// draws it without loading the editor. What each press asks for is an
// `Act`, said to whoever drew the bar. A press keeps the keyboard where it
// was (the selection stays chosen); a menu (colours, Turn into) is drawn
// only while it is open, so that nothing hidden reads as a menu open.

import type { Tool } from '../format.ts';
import { INKS, inkSaid } from '../inks.ts';
import type { Ink, Side } from '../inks.ts';

/** What a press on the bar asks for. */
export type Act = { tool: Tool } | { ink: Side; colour: Ink | null } | { comment: true } | { ask: true } | { visualise: true };

/** What the words chosen are now, which the bar shows: each mark pressed where all of them have it. */
export interface Shown {
  pressed: Partial<Record<Tool, boolean>>;
  /** Their colour and the colour under them, where all of them have the same. */
  color: Ink | null;
  bg: Ink | null;
  /** What the line they are in is, of what Turn into offers. */
  line: Tool | null;
  /** Whether Comment is offered. */
  comment: boolean;
  /** Words that are not written here (a page's References, a table drawn, an info box): Comment alone is offered. */
  onlyComment?: boolean;
  /** What is chosen takes no comment and nothing else (a picture): said in place of the bar's buttons. */
  said?: string;
  /** Whether Visualise is offered: an agent asked for a moving picture of the words (a topic's article). */
  visualise?: boolean;
  /** Whether Ask is offered beside Comment: a comment that asks an agent about the words (a topic's article). */
  ask?: boolean;
}

/** Where something is on the screen. */
export interface Box {
  top: number;
  bottom: number;
  left: number;
  right: number;
}

export interface Bar {
  el: HTMLElement;
  show(shown: Shown): void;
  hide(): void;
  isShown(): boolean;
  /** Opens the box that asks where a link leads, holding where it leads now. */
  askLink(href: string): void;
  /** Puts away an open menu or link box: whether there was one. */
  putAway(): boolean;
  /** Whether the keyboard is in the bar (its link box). */
  holds(): boolean;
}

const MARKS: [Tool, string, string, string][] = [
  ['bold', 'Bold', 'Ctrl+B', '<b>B</b>'],
  ['italic', 'Italic', 'Ctrl+I', '<i>I</i>'],
  ['underline', 'Underline', 'Ctrl+U', '<u>U</u>'],
  ['strike', 'Strikethrough', 'Ctrl+Shift+X', '<s>S</s>'],
  ['code', 'Code', 'Ctrl+E', '<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><path d="m5.2 4.5-3.4 3.5 3.4 3.5M10.8 4.5l3.4 3.5-3.4 3.5M9 3l-2 10"/></svg>'],
  [
    'link',
    'Link',
    '',
    '<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><path d="M6.8 9.2a2.6 2.6 0 0 0 3.7 0l2-2a2.6 2.6 0 0 0-3.7-3.7l-.7.7M9.2 6.8a2.6 2.6 0 0 0-3.7 0l-2 2a2.6 2.6 0 0 0 3.7 3.7l.7-.7"/></svg>',
  ],
];

/** What a line may be turned into, in the order offered. */
export const TURNS: [Tool, string][] = [
  ['text', 'Text'],
  ['h1', 'Heading 1'],
  ['h2', 'Heading 2'],
  ['h3', 'Heading 3'],
  ['bullets', 'Bulleted list'],
  ['numbers', 'Numbered list'],
  ['quote', 'Quote'],
];

const make = <K extends keyof HTMLElementTagNameMap>(tag: K, props: Record<string, string> = {}, html?: string): HTMLElementTagNameMap[K] => {
  const one = document.createElement(tag);
  for (const [name, value] of Object.entries(props)) one.setAttribute(name, value);
  if (html !== undefined) one.innerHTML = html;
  return one;
};

/** A button that keeps the keyboard where it was when pressed. */
const pressable = (props: Record<string, string>, html: string, act: () => void): HTMLButtonElement => {
  const button = make('button', { type: 'button', ...props }, html);
  button.addEventListener('mousedown', (event) => event.preventDefault());
  button.addEventListener('click', act);
  return button;
};

/**
 * The bar, drawn once and hidden: `onAct` is told each press, `onLink` where
 * a link is to lead (nothing to take it away), and `onBack` that the link
 * box was left, for the keyboard to go back to the words.
 */
export function makeBar(onAct: (act: Act) => void, onLink: (href: string) => void, onBack: () => void): Bar {
  const el = make('div', { class: 'select-bar format-bar', role: 'toolbar', 'aria-label': 'Chosen words' });
  el.hidden = true;
  let now: Shown | null = null;
  let menu: HTMLElement | null = null;
  const marks = new Map<Tool, HTMLButtonElement>();
  for (const [tool, label, keys, mark] of MARKS) {
    const button = pressable({ class: 'ghost icon', 'aria-label': label, 'data-tool': tool, title: keys ? `${label} (${keys})` : label }, mark, () => onAct({ tool }));
    marks.set(tool, button);
    el.append(button);
  }
  el.append(make('span', { class: 'format-rule', 'aria-hidden': 'true' }));
  const opener = (label: string, kind: string) => pressable({ class: 'ghost', 'aria-label': label, title: label, 'aria-haspopup': 'menu', 'aria-expanded': 'false', 'data-menu': kind }, '', () => toggle(kind));
  const color = opener('Text colour', 'color');
  const bg = opener('Background colour', 'bg');
  const turn = opener('Turn into', 'turn');
  turn.innerHTML = 'Turn into<span class="bar-caret" aria-hidden="true">▾</span>';
  el.append(color, bg, make('span', { class: 'format-rule', 'aria-hidden': 'true' }), turn);
  const commentRule = make('span', { class: 'format-rule', 'aria-hidden': 'true' });
  const comment = pressable({ class: 'ghost', 'data-act': 'comment' }, 'Comment', () => onAct({ comment: true }));
  // What it costs is said before it is pressed: nothing runs until it is.
  const visualise = pressable(
    { class: 'ghost', 'data-act': 'visualise', title: 'Visualise: an agent makes a moving picture of these words, shown beside the page. It costs one agent turn.' },
    'Visualise',
    () => onAct({ visualise: true }),
  );
  // A comment that asks an agent: begun with the agent named, who answers under it.
  const ask = pressable({ class: 'ghost', 'data-act': 'ask', title: 'Ask an agent about these words: a comment that names it, answered under it. It costs one agent turn.' }, 'Ask', () =>
    onAct({ ask: true }),
  );
  el.append(commentRule, comment, ask, visualise);
  const said = make('span', { class: 'bar-said', role: 'status' });
  said.hidden = true;
  el.append(said);
  const link = make('form', { class: 'select-link' });
  link.hidden = true;
  const address = make('input', { type: 'text', 'aria-label': 'Link address', placeholder: 'Paste or type a link', autocomplete: 'off', spellcheck: 'false' });
  link.append(address, make('button', { type: 'submit', class: 'ghost' }, 'Link'));
  link.addEventListener('submit', (event) => {
    event.preventDefault();
    link.hidden = true;
    onLink(address.value);
  });
  address.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape') return;
    // The box's alone: the words stay chosen, and writing is not left.
    event.preventDefault();
    event.stopPropagation();
    link.hidden = true;
    onBack();
  });
  el.append(link);

  const drawInk = (button: HTMLButtonElement, side: Side, ink: Ink | null) => {
    const attr = side === 'text' ? 'data-color' : 'data-bg';
    const swatch = make('span', { class: side === 'text' ? 'bar-ink ink' : 'bar-ink ink-ground', 'aria-hidden': 'true' }, 'A');
    if (ink) swatch.setAttribute(attr, ink);
    button.replaceChildren(swatch, make('span', { class: 'bar-caret', 'aria-hidden': 'true' }, '▾'));
  };
  const close = () => {
    menu?.remove();
    menu = null;
    for (const one of [color, bg, turn]) one.setAttribute('aria-expanded', 'false');
  };
  const item = (props: Record<string, string>, html: string, act: Act) =>
    pressable({ class: 'ghost', ...props }, html, () => {
      close();
      onAct(act);
    });
  const toggle = (kind: string) => {
    const was = menu?.dataset.menu;
    close();
    if (was === kind || !now) return;
    menu = make('div', { class: 'select-menu', role: 'menu', 'data-menu': kind });
    if (kind === 'turn') {
      menu.setAttribute('aria-label', 'Turn into');
      for (const [tool, label] of TURNS) menu.append(item({ role: 'menuitemradio', 'aria-checked': String(now.line === tool), 'data-tool': tool }, label, { tool }));
    } else {
      const side: Side = kind === 'color' ? 'text' : 'ground';
      const attr = side === 'text' ? 'data-color' : 'data-bg';
      const chosen = side === 'text' ? now.color : now.bg;
      menu.setAttribute('aria-label', side === 'text' ? 'Text colour' : 'Background colour');
      menu.append(make('div', { class: 'menu-said', 'aria-hidden': 'true' }, side === 'text' ? 'Text colour' : 'Background'));
      const swatch = (ink: Ink | null) => `<span class="ink-swatch"${ink ? ` ${attr}="${ink}"` : ''}>A</span>`;
      menu.append(item({ role: 'menuitemradio', 'aria-checked': String(chosen === null), 'data-ink': '' }, `${swatch(null)}Default`, { ink: side, colour: null }));
      for (const ink of INKS) menu.append(item({ role: 'menuitemradio', 'aria-checked': String(chosen === ink), 'data-ink': ink }, `${swatch(ink)}${inkSaid(ink)}`, { ink: side, colour: ink }));
    }
    el.append(menu);
    // Under the bar, or over it where the window has no room under it.
    const box = el.getBoundingClientRect();
    if (box.bottom + Math.min(320, menu.offsetHeight) + 8 > window.innerHeight && box.top > menu.offsetHeight + 8) menu.classList.add('above');
    // Kept inside the window across.
    const across = menu.getBoundingClientRect();
    if (across.right > window.innerWidth - 8) menu.style.left = `${Math.max(-box.left + 8, window.innerWidth - 8 - across.width - box.left)}px`;
    ({ color, bg, turn } as Record<string, HTMLButtonElement>)[kind]!.setAttribute('aria-expanded', 'true');
  };

  return {
    el,
    show(shown) {
      now = shown;
      for (const [tool, button] of marks) button.setAttribute('aria-pressed', String(shown.pressed[tool] === true));
      drawInk(color, 'text', shown.color);
      drawInk(bg, 'ground', shown.bg);
      comment.hidden = !shown.comment || Boolean(shown.said);
      commentRule.hidden = (!shown.comment && !shown.visualise) || Boolean(shown.onlyComment) || Boolean(shown.said);
      // Only what may be done to what is chosen: Comment alone, or why nothing may.
      const tools = Boolean(shown.onlyComment) || Boolean(shown.said);
      for (const one of el.children) {
        if (one === comment || one === ask || one === said || one === commentRule || one === link || one === visualise) continue;
        (one as HTMLElement).hidden = tools;
      }
      visualise.hidden = !shown.visualise || tools;
      ask.hidden = !shown.ask || !shown.comment || Boolean(shown.said);
      said.textContent = shown.said ?? '';
      said.hidden = !shown.said;
      el.hidden = false;
    },
    hide() {
      close();
      link.hidden = true;
      el.hidden = true;
      now = null;
    },
    isShown: () => !el.hidden,
    askLink(href) {
      close();
      link.hidden = false;
      address.value = href;
      address.focus();
      address.select();
    },
    putAway() {
      if (menu) {
        close();
        return true;
      }
      if (!link.hidden) {
        link.hidden = true;
        return true;
      }
      return false;
    },
    holds: () => el.contains(document.activeElement),
  };
}

/** The nearest box round `host`, or `host` itself, that may scroll: what the window shows of it is what the bar may be in. */
function scrollerOf(host: HTMLElement): HTMLElement | null {
  for (let up: HTMLElement | null = host; up; up = up.parentElement) {
    if (/(auto|scroll)/.test(getComputedStyle(up).overflowY)) return up;
  }
  return null;
}

/**
 * Puts the bar over words at `words` (on the screen), `host` being the box
 * they are in: over their first line, never over them; under their last
 * where there is no room over them (the top of what scrolls, a head that
 * stays in sight there: `--held-head`); and inside the window across. It is
 * fixed to the window, so that no box that scrolls round the words cuts it
 * or its menus off; whoever draws it places it again as anything scrolls.
 */
export function placeBar(bar: HTMLElement, host: HTMLElement, words: Box): void {
  // As wide as the window lets it be, wrapping where it must: measured so, before it is placed.
  bar.style.maxWidth = `${window.innerWidth - 16}px`;
  const scroller = scrollerOf(host);
  const held = parseFloat(getComputedStyle(host).getPropertyValue('--held-head')) || 0;
  // What is held in sight at the top while it is written (a topic's head and its tools, `data-holds-top`) is never
  // stood over, wherever it is: under a row above it, it ends lower than the scroller's top and its height.
  const holding = scroller?.querySelector('[data-holds-top]')?.getBoundingClientRect().bottom ?? 0;
  const top = Math.max(Math.max(0, scroller ? scroller.getBoundingClientRect().top : 0) + held, holding);
  const height = bar.offsetHeight || 34;
  const width = bar.offsetWidth;
  let at = words.top - height - 6;
  if (at < top + 2) at = words.bottom + 6;
  bar.style.top = `${at}px`;
  bar.style.left = `${Math.max(8, Math.min(words.left, window.innerWidth - 8 - width))}px`;
}
