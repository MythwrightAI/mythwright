// The lines of the side panel's trees: a line of a project's tree with its
// toggle and its mark (`Line`), and one that folds what is under it as the
// other panels draw it (`Fold`). A line that opens something says what
// (`data-names`), so that pressed with Ctrl or ⌘ or the middle button it is
// opened in a tab of the browser's own (`address.ts`).
//
// They are apart from the frame (`app.tsx`) because more than one part of
// the panels draws them: a project's tree, the Factory's lines, the
// Channels panel's members and the Topics panel's closed wikis.

import type { ComponentChildren, HTMLAttributes } from 'preact';
import { useEffect } from 'preact/hooks';
import { startsUnfolded } from '../folds.ts';
import { names } from '../inplace.ts';
import { NOTHING_INSIDE } from '../linemarks.ts';
import type { Mark } from '../linemarks.ts';
import { active, openTab, tabKey, turn, turned } from '../store.ts';
import type { Tab } from '../store.ts';
import { Twist } from '../ui.tsx';
import { classes } from '../util.ts';
import { useDropping } from './bringing.tsx';
import { signs } from './signs.tsx';
import { RowActs } from './rowacts.tsx';

/**
 * Something in a tree that folds: an arrow, a name, and what is
 * under it. It starts folded unless it is said to start `unfolded`, and what it was last left as is remembered
 * under `at`. One that has a page of its own (`tab`) is like a project:
 * its name opens the page, and the arrow beside it does the folding.
 * One that is `held` open is open whatever was remembered, and its arrow
 * does nothing and changes nothing that is kept: what is under it is
 * there because something else says so (what was typed in a box), and is
 * as it was left when that is over. A few faint words may stand at the
 * end of its line (`hint`), and a menu after it (`more`: what can be made in a
 * folder of a project's repo). One a project's outline can place says
 * what it is there (`place`), which is what carrying it goes by.
 */
export function Fold(props: {
  at: string;
  label: string;
  tab?: Tab;
  called?: string;
  unfolded?: boolean;
  held?: boolean;
  hint?: string;
  /** How many wait unread under it, said beside its name while it is folded, whether or not it has a page. */
  count?: number;
  title?: string;
  onOpen?: () => void;
  more?: ComponentChildren;
  place?: string;
  children: ComponentChildren;
}) {
  // What is remembered is that it was turned from how it starts.
  const open = props.held || turned.value.has(props.at) !== !!props.unfolded;
  // What is under it may need reading, which is done when it is first
  // shown: now, or when the page comes back with it already unfolded. One that is only held open by what was typed
  // reads nothing: a box narrows what was read, and asks for nothing more.
  useEffect(() => {
    if (open && !props.held) props.onOpen?.();
  }, [open]);
  const fold = () => {
    if (!props.held) turn(props.at);
  };
  const under = open && <div class="tree">{props.children}</div>;
  const hint = props.hint ? <span class="nav-hint">{props.hint}</span> : null;
  if (props.tab) {
    const tab = props.tab;
    const current = active.value === tabKey(tab);
    const called = props.called ?? props.label;
    return (
      <div data-place={props.place}>
        <div class={classes('nav-row', 'inner', current && 'current')}>
          <button class="nav-twist" aria-label={open ? `Fold ${called}` : `Unfold ${called}`} aria-expanded={open} aria-disabled={props.held || undefined} onClick={fold}>
            <Twist open={open} />
          </button>
          <button class="nav-item" aria-current={current} data-names={names(tab)} title={props.title} onClick={() => openTab(tab)}>
            <span class="truncate">{props.label}</span>
            {hint}
            {!open && props.count ? <span class="count">{props.count}</span> : null}
          </button>
          {props.more && <RowActs>{props.more}</RowActs>}
        </div>
        {under}
      </div>
    );
  }
  const line = (
    <button class="nav-item" aria-expanded={open} aria-disabled={props.held || undefined} title={props.title} onClick={fold}>
      <span class="glyph">
        <Twist open={open} />
      </span>
      <span class="truncate">{props.label}</span>
      {hint}
      {!open && props.count ? <span class="count">{props.count}</span> : null}
    </button>
  );
  return (
    <div data-place={props.place}>
      {props.more ? (
        <div class="nav-line">
          {line}
          <RowActs>{props.more}</RowActs>
        </div>
      ) : (
        line
      )}
      {under}
    </div>
  );
}

/** A line's mark as it is drawn: one of the client's signs, or a letter. */
export function MarkOf({ mark }: { mark: Mark }) {
  if ('glyph' in mark) return <>{mark.glyph}</>;
  if (mark.sign === 'mark') return signs.mark(13);
  if (mark.sign === 'person') return signs.person();
  if (mark.sign === 'bin') return signs.bin();
  return signs.folder(14);
}

/**
 * A line of a project's tree in the Resources panel (`linemarks.ts`): a
 * toggle and a mark, each in a column of its own, and its name, so that
 * marks and names stand one under the other at every depth. One that
 * folds (`at`, what it is kept as, starting folded) has its toggle
 * whether or not anything is in it now, as every page in Notion's sidebar
 * has, and one with nothing in it says so unfolded (`empty`). One that
 * nothing can be in (a file, a row) keeps the toggle's room empty.
 *
 * Its name opens its page (`tab`), or does what it is handed (`press`: a
 * row's form), or else folds it, as a folder's does. What is under it may
 * need reading, which is done when it is first unfolded (`onOpen`), as a
 * `Fold` does. One that is `held` open by what was typed is open whatever
 * was kept, and its toggle changes nothing. `own` is said on the element
 * that holds the line and what is under it (`data-project`, `data-folder`).
 */
export function Line(props: {
  at?: string;
  mark: Mark;
  label: string;
  tab?: Tab;
  press?: () => void;
  /** What pressing its name does before opening its page: a project's unfolds it (`openedByName`). */
  onName?: () => void;
  current?: boolean;
  /** What its toggle says it folds, where that is more than its name (`Shop repo`). */
  called?: string;
  held?: boolean;
  /** Whether nothing is in it, which it says unfolded; never while something typed narrows the panel, which may have hidden what is. */
  empty?: boolean;
  /** A project's name, written as the names of projects are. */
  strong?: boolean;
  hint?: string;
  /** How its hint is coloured, where it says how something stands (`inside.ts`). */
  tone?: string;
  count?: number;
  title?: string;
  /** What stands after its name, inside it (a mark that a project is not trusted). */
  after?: ComponentChildren;
  /** Its menu, at the line's end. */
  more?: ComponentChildren;
  place?: string;
  own?: Record<string, string | undefined>;
  /** Said of its name's button: what a check or a carry finds a row by (`data-row`). */
  named?: Record<string, string | undefined>;
  onContextMenu?: (event: MouseEvent) => void;
  onOpen?: () => void;
  onFiles?: (files: File[]) => void;
  /** What the tree under it is besides (a carry's handlers), as a `Section` is handed. */
  under?: Omit<HTMLAttributes<HTMLDivElement>, 'class'>;
  children?: ComponentChildren;
}) {
  const folds = props.at !== undefined;
  const open = folds && (props.held || turned.value.has(props.at!));
  useEffect(() => {
    if (open && !props.held) props.onOpen?.();
  }, [open]);
  const dropping = useDropping((_, files) => props.onFiles?.(files));
  const drop = props.onFiles ? dropping.on('') : {};
  const fold = () => {
    if (folds && !props.held) turn(props.at!);
  };
  const tab = props.tab;
  const current = props.current ?? (tab !== undefined && active.value === tabKey(tab));
  const called = props.called ?? props.label;
  const pressed = () => {
    if (tab) {
      props.onName?.();
      openTab(tab);
    } else if (props.press) props.press();
    else fold();
  };
  // A name that folds says whether it is unfolded, as its toggle does; one that opens something says what.
  const naming = !tab && !props.press && folds;
  return (
    <div data-place={props.place} {...props.own}>
      <div class={classes('nav-row', 'nav-line', 'marked', !props.strong && 'inner', current && 'current')} onContextMenu={props.onContextMenu}>
        {folds ? (
          <button class="nav-twist" aria-label={open ? `Fold ${called}` : `Unfold ${called}`} aria-expanded={open} aria-disabled={props.held || undefined} onClick={fold}>
            <Twist open={open} />
          </button>
        ) : (
          <span class="nav-twist" aria-hidden="true" />
        )}
        <button
          class={classes('nav-item', dropping.over !== null && 'dropping')}
          aria-current={current || undefined}
          aria-expanded={naming ? open : undefined}
          aria-disabled={naming && props.held ? true : undefined}
          data-names={tab ? names(tab) : undefined}
          title={props.title}
          onClick={pressed}
          {...props.named}
          {...drop}
        >
          <span class="glyph" aria-hidden="true">
            <MarkOf mark={props.mark} />
          </span>
          <span class={classes('truncate', props.strong && 'project-name')}>{props.label}</span>
          {props.after}
          {props.hint ? <span class={classes('nav-hint', props.tone && `tone-${props.tone}`)}>{props.hint}</span> : null}
          {!open && props.count ? <span class="count">{props.count}</span> : null}
        </button>
        {props.more && <RowActs>{props.more}</RowActs>}
      </div>
      {open && (
        <div {...props.under} class="tree">
          {props.empty && !props.held ? <span class="nav-note inside">{NOTHING_INSIDE}</span> : props.children}
        </div>
      )}
    </div>
  );
}

/**
 * Left and Right on a line of a tree that folds: Right unfolds it, Left
 * folds it, as the arrows of a tree do; on a line that is folded already,
 * or that nothing can be in, Left goes up to the line it is under. Handed
 * to the panel, which takes them from whichever line has the keyboard;
 * with Alt they are a carry's (`treedrag.tsx`), and they are nothing's in
 * a field.
 */
export function foldKeyed(event: KeyboardEvent): void {
  if ((event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
  const at = event.target instanceof HTMLElement ? event.target : null;
  if (!at || !at.matches('button.nav-item, button.nav-twist')) return;
  const row = at.closest('.nav-row, .nav-line');
  if (!row) return;
  const toggle = row.querySelector<HTMLElement>(':scope > button.nav-twist[aria-expanded]') ?? (at.matches('[aria-expanded]') ? at : null);
  const open = toggle?.getAttribute('aria-expanded') === 'true';
  event.preventDefault();
  if (event.key === 'ArrowRight') {
    if (toggle && !open) toggle.click();
    return;
  }
  if (toggle && open) {
    toggle.click();
    return;
  }
  // Up to the line this one is under: the row just over the tree that holds it.
  const over = row.parentElement?.closest('.tree')?.previousElementSibling;
  over?.querySelector<HTMLElement>('button.nav-item, button.section-fold')?.focus();
}

/**
 * A part of a panel under its heading, folded as anything in the tree
 * is: an arrow beside its name, which folds what is under it, kept under
 * `at` as having been turned from how it starts (folded, but for the
 * three that start unfolded: `startsUnfolded`). One that is
 * `held` open is open whatever was kept, as a `Fold` is. What else stands
 * in the heading (`act`, a button that adds) is beside the name and is
 * no part of the fold. What is under it is a tree hung from the heading's
 * arrow, as what is under a project hangs from the project's:
 * the same lines, one step in. A part whose lines are
 * held together for a reason of its own (what was lately opened, held
 * still under the pointer) says what the tree is besides (`under`), so
 * that each line is still a thing of the tree.
 */
export function Section(props: {
  at: string;
  label: string;
  held?: boolean;
  act?: ComponentChildren;
  under?: Omit<HTMLAttributes<HTMLDivElement>, 'class'> & { class?: string };
  children?: ComponentChildren;
}) {
  // Kept is that it was turned from how it starts: Projects, Factory and Blueprints start unfolded (`folds.ts`).
  const open = props.held || turned.value.has(props.at) !== startsUnfolded(props.at);
  return (
    <>
      <h3 class="nav-section">
        <button
          class="section-fold"
          aria-label={open ? `Fold ${props.label}` : `Unfold ${props.label}`}
          aria-expanded={open}
          aria-disabled={props.held || undefined}
          onClick={() => !props.held && turn(props.at)}
        >
          <Twist open={open} />
          <span class="truncate">{props.label}</span>
        </button>
        {props.act}
      </h3>
      {open && (
        <div {...props.under} class={classes('tree', props.under?.class)}>
          {props.children}
        </div>
      )}
    </>
  );
}
