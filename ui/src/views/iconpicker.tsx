// Choosing the icon a table's column is drawn with.
//
// Whoever may save a view of a table may choose its columns' icons. The
// first line of a column's menu has the column's mark as a button
// (`views/headmenu.tsx`), and pressing it opens a panel under the
// column's head: somewhere to type, which has the caret and narrows the
// icons by name and by the words each is found by; the icons, which
// scroll inside the panel; and, where one was chosen, what takes the
// choice away.
//
// A page's icon is chosen in the same panel with emoji beside the icons
// (`emoji`): two tabs at its head, Emoji and Icons, as Notion has them,
// what is typed finding among the tab showing (`topicicon.tsx`); on Icons,
// a row of the theme's colours to draw the one chosen in, the text's
// first, which the icons are shown in as one is pressed.
//
// The panel lies over the page and is no part of its layout, so nothing
// moves when it opens, and it stays until an icon is chosen, something
// outside it is pressed, or Escape. It is put under the head that opened
// it and kept wholly in the window, at a phone's width too. An icon is
// the field's, for everybody (`icons.ts`): choosing one asks the daemon,
// and every page that shows the table follows what it then says.

import { createPortal } from 'preact/compat';
import { tabRound } from '../ui.tsx';
import { useEffect, useId, useMemo, useRef, useState } from 'preact/hooks';
import { calledEmoji, emojiFound } from '../emoji.ts';
import { calledIcon, found, mayChoose, moved, placed } from '../icons.ts';
import { ICON_COLOURS, iconWritten, pageIconOf, tagOf } from '../pageicon.ts';
import type { IconColour } from '../pageicon.ts';
import { chooseIcon, iconSet, wantIcons } from '../iconset.ts';
import { attempt, collections, me, refreshCollections } from '../store.ts';
import { heading } from '../table.ts';
import type { Field } from '../table.ts';
import { classes } from '../util.ts';
import { IconDrawing } from './mark.tsx';
import { SlideMark } from './slidemark.tsx';

/** A table whose columns' icons can be chosen, and what is done once one has been, where the page keeps the table itself. */
export interface Choosing {
  project: string;
  name: string;
  then?: () => void;
  /** A list that is no table (`listviews.ts`): nothing of its columns is chosen or changed. */
  list?: boolean;
}

/** The table, where whoever is signed in may choose its columns' icons; nothing, where they may not or no table was said. */
export function useChoosing(of: Choosing | undefined): Choosing | null {
  if (!of || of.list) return null;
  const table = (collections.value[of.project] ?? []).find((one) => one.name === of.name);
  return mayChoose(me.value?.principal.scopes ?? [], table ?? { name: of.name }) ? of : null;
}

/**
 * The icons to choose from for a column, opened from the column's menu
 * and put under its head (`opener`): one chosen, or the choice taken
 * away, asks the daemon and puts the panel away.
 */
export function IconPick({ of, field, opener, onClose }: { of: Choosing; field: Field; opener: { current: HTMLElement | null }; onClose: () => void }) {
  const close = () => {
    onClose();
    // The caret goes back to the head it was opened from, and the page stays where it is.
    opener.current?.focus({ preventScroll: true });
  };
  const choose = async (icon: string | null) => {
    close();
    if ((await attempt(() => chooseIcon(of.project, of.name, field.name, icon))) === undefined) return;
    // Every page hears of it and reads the table again; this one does not wait to be told.
    void refreshCollections(of.project);
    of.then?.();
  };
  return (
    <IconPicker
      opener={opener}
      called={heading(field)}
      chosen={field.icon_chosen ?? null}
      removeSays="Remove the choice: the column is drawn as its table says"
      onChoose={(icon) => void choose(icon)}
      onClose={close}
    />
  );
}

/** How many icons are drawn to begin with, and how many more each time the end of them is scrolled to. */
const DRAWN = 240;
/**
 * How wide and tall the panel is, where the window has the room: tall
 * enough that the icons shown are whole rows of them, eight under a
 * pointer and seven of the larger ones under a finger (`icons.css` says
 * how tall what is typed in, a row and the foot are).
 */
const WIDE = 320;
const tall = () => (window.matchMedia('(pointer: coarse)').matches ? 394 : 366);
/** How much taller the panel is for its tabs and its colours, where it has them (`.iconpick-shelves`, `.iconpick-tints` in `icons.css`). */
const SHELVES = 36 + 30;

/** What the panel offers: the emoji, or the icons of the set. */
type Shelf = 'emoji' | 'icons';

export interface PickerProps {
  /** What opened it, which it is put under. */
  opener: { current: HTMLElement | null };
  /** What the column is called. */
  called: string;
  /** The icon somebody chose for the column, if one was. */
  chosen: string | null;
  /** What Remove says of itself where it is pointed at: what is drawn once the choice is gone. */
  removeSays: string;
  /** Whether emoji are offered beside the icons, each on a tab of its own: a page's icon is either. */
  emoji?: boolean;
  /** An icon by its name; or none, to take the choice away. */
  onChoose: (icon: string | null) => void;
  onClose: () => void;
}

export function IconPicker({ opener, called, chosen, removeSays, emoji = false, onChoose, onClose }: PickerProps) {
  const id = useId();
  const panel = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const grid = useRef<HTMLDivElement>(null);
  const [typed, setTyped] = useState('');
  const [marked, setMarked] = useState(0);
  // Whether the mark was moved up or down since something was typed: until then the arrows to either side are the caret's.
  const [aimed, setAimed] = useState(false);
  const [drawn, setDrawn] = useState(DRAWN);
  // What is chosen is shown on its own shelf; with nothing chosen, the emoji first, as Notion opens. Where emoji are
  // offered, what is chosen may be an icon in a colour (`book-open:blue`), which is the icon and its colour here.
  const was = emoji ? pageIconOf(chosen) : null;
  const [shelf, setShelf] = useState<Shelf>(emoji && was?.kind !== 'icon' ? 'emoji' : 'icons');
  const [tint, setTint] = useState<IconColour | null>(was?.kind === 'icon' ? was.colour : null);
  const offering = emoji && shelf === 'emoji';
  const tinting = emoji && shelf === 'icons';
  const chosenName = was?.kind === 'icon' ? was.name : chosen;
  const take = (name: string) => onChoose(tinting ? iconWritten(name, tint) : name);
  const where = () => {
    const size = { width: Math.min(WIDE, window.innerWidth - 16), height: Math.min(tall() + (emoji ? SHELVES : 0), window.innerHeight - 16) };
    const at = opener.current?.getBoundingClientRect() ?? { left: 8, top: 8, bottom: 8 };
    return { ...size, ...placed(at, size, { width: window.innerWidth, height: window.innerHeight }) };
  };
  const [place, setPlace] = useState(where);

  const set = iconSet.value;
  useEffect(() => wantIcons(), []);
  const names = useMemo(() => (offering ? emojiFound(typed) : set ? found(set, typed) : []), [set, typed, offering]);
  const calledOf = (name: string) => (offering ? calledEmoji(name) : calledIcon(name));
  const show = (next: Shelf) => {
    setShelf(next);
    setMarked(0);
    setAimed(false);
    setDrawn(DRAWN);
    if (grid.current) grid.current.scrollTop = 0;
    input.current?.focus({ preventScroll: true });
  };
  const at = Math.min(marked, Math.max(0, names.length - 1));

  useEffect(() => {
    input.current?.focus({ preventScroll: true });
    const inside = (target: EventTarget | null) => target instanceof Node && (panel.current?.contains(target) || opener.current?.contains(target));
    // What opened it closes it by its own press; anything else outside it does here.
    const away = (event: Event) => {
      if (!inside(event.target)) onClose();
    };
    const key = (event: KeyboardEvent) => {
      if (event.key === 'Escape') onClose();
    };
    // The window resized, or what is under the panel scrolled: it is put where its opener now is.
    const put = (event: Event) => {
      if (event.type === 'scroll' && event.target instanceof Node && panel.current?.contains(event.target)) return;
      setPlace(where());
    };
    window.addEventListener('pointerdown', away, true);
    window.addEventListener('keydown', key);
    window.addEventListener('resize', put);
    window.addEventListener('scroll', put, true);
    return () => {
      window.removeEventListener('pointerdown', away, true);
      window.removeEventListener('keydown', key);
      window.removeEventListener('resize', put);
      window.removeEventListener('scroll', put, true);
    };
  }, []);

  // The icon that is marked is kept in sight as the mark moves.
  useEffect(() => {
    const box = grid.current;
    const one = box?.querySelector<HTMLElement>('[aria-selected="true"]');
    if (!box || !one) return;
    const top = one.offsetTop - box.offsetTop;
    if (top < box.scrollTop) box.scrollTop = top - 4;
    else if (top + one.offsetHeight > box.scrollTop + box.clientHeight) box.scrollTop = top + one.offsetHeight - box.clientHeight + 4;
  }, [at, drawn]);

  /** How many icons there are to a row, as they are laid out now. */
  const columns = () => {
    const all = grid.current?.querySelectorAll<HTMLElement>('[role="option"]') ?? [];
    let count = 0;
    for (const one of all) {
      if (one.offsetTop !== all[0]!.offsetTop) break;
      count += 1;
    }
    return Math.max(1, count);
  };
  const onKey = (event: KeyboardEvent) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      const name = names[at];
      if (name) take(name);
      return;
    }
    const upOrDown = event.key === 'ArrowDown' || event.key === 'ArrowUp';
    if (!upOrDown && !(aimed && (event.key === 'ArrowLeft' || event.key === 'ArrowRight'))) return;
    event.preventDefault();
    const next = moved(at, event.key, columns(), names.length);
    setAimed(true);
    setMarked(next);
    // The mark may go past what is drawn: more of them are drawn then.
    if (next >= drawn) setDrawn((Math.floor(next / DRAWN) + 1) * DRAWN);
  };

  return createPortal(
    <div ref={panel} onKeyDown={(event) => panel.current && tabRound(event, panel.current)} class={classes('iconpick', emoji && 'shelved', tinting && 'tinting')} role="dialog" aria-label={`Icon of ${called}`} style={`left:${place.left}px;top:${place.top}px;width:${place.width}px;height:${place.height}px`}>
      {emoji && (
        <div class="iconpick-shelves" role="tablist" aria-label="What to choose from">
          {(['emoji', 'icons'] as const).map((one) => (
            <button key={one} type="button" role="tab" class="iconpick-shelf" aria-selected={shelf === one} onMouseDown={(event) => event.preventDefault()} onClick={() => show(one)}>
              {one === 'emoji' ? 'Emoji' : 'Icons'}
            </button>
          ))}
          <span class="grow" />
          {chosen && (
            <button type="button" class="ghost iconpick-remove" title={removeSays} onClick={() => onChoose(null)}>
              Remove
            </button>
          )}
          <SlideMark />
        </div>
      )}
      <input
        ref={input}
        class="iconpick-filter"
        type="text"
        role="combobox"
        aria-label={offering ? `Find an emoji for ${called}` : `Find an icon for ${called}`}
        aria-expanded="true"
        aria-autocomplete="list"
        aria-controls={`${id}-icons`}
        aria-activedescendant={names[at] ? `${id}-${at}` : undefined}
        placeholder={offering ? 'Find an emoji' : 'Find an icon'}
        autocomplete="off"
        spellcheck={false}
        value={typed}
        onInput={(event) => {
          setTyped(event.currentTarget.value);
          setMarked(0);
          setAimed(false);
          setDrawn(DRAWN);
          if (grid.current) grid.current.scrollTop = 0;
        }}
        onKeyDown={onKey}
      />
      {tinting && (
        <div class="iconpick-tints" role="radiogroup" aria-label="Colour">
          {[null, ...ICON_COLOURS].map((one) => (
            <button
              key={one ?? 'text'}
              type="button"
              role="radio"
              class={classes('iconpick-tint', one && `tag-${tagOf(one)}`)}
              aria-checked={tint === one}
              aria-label={one ? one.charAt(0).toUpperCase() + one.slice(1) : 'Text colour'}
              title={one ? one.charAt(0).toUpperCase() + one.slice(1) : 'Text colour'}
              data-colour={one ?? 'text'}
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => setTint(one)}
            />
          ))}
        </div>
      )}
      <div
        ref={grid}
        id={`${id}-icons`}
        class={classes('iconpick-grid', tinting && tint && `tinted tag-${tagOf(tint)}`)}
        role="listbox"
        aria-label={offering ? 'Emoji' : 'Icons'}
        onScroll={(event) => {
          // More are drawn as the end of those that are is come to.
          const box = event.currentTarget;
          if (drawn < names.length && box.scrollTop + box.clientHeight > box.scrollHeight - 160) setDrawn(drawn + DRAWN);
        }}
      >
        {(set || offering) &&
          names.slice(0, drawn).map((name, index) => (
            <button
              key={name}
              id={`${id}-${index}`}
              type="button"
              role="option"
              class={classes('iconpick-one', offering && 'emoji', name === chosenName && 'chosen')}
              aria-selected={index === at}
              aria-label={calledOf(name)}
              title={calledOf(name)}
              data-icon={name}
              tabIndex={-1}
              // The caret stays where one types: a press chooses and takes it nowhere.
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => take(name)}
            >
              {offering ? name : <IconDrawing name={name} nodes={set![name]![0]} size={18} />}
            </button>
          ))}
        {!set && !offering && <div class="iconpick-none faint">Reading the icons</div>}
        {(set || offering) && names.length === 0 && <div class="iconpick-none faint">{offering ? 'No emoji is called that, or found by it.' : 'No icon is called that, or found by it.'}</div>}
      </div>
      <div class="iconpick-foot">
        <span class="grow truncate" aria-live="polite">
          {names[at] ? calledOf(names[at]) : ''}
        </span>
        {offering ? <span class="faint">{names.length === 1 ? '1 emoji' : `${names.length} emoji`}</span> : set && <span class="faint">{names.length === 1 ? '1 icon' : `${names.length} icons`}</span>}
        {chosen && !emoji && (
          <button type="button" class="ghost" title={removeSays} onClick={() => onChoose(null)}>
            Remove
          </button>
        )}
      </div>
    </div>,
    document.body,
  );
}
