// The emoji picker (card 1168): opened from a composer's bar to put an
// emoji in what is written, and from a message's or a comment's Add
// reaction to react with one.
//
// It is the icon picker's panel with emoji alone (`iconpicker.tsx`, the
// same look, `icons.css`): somewhere to type that has the caret and finds
// emoji by the words each is found by, the emoji chosen last first while
// nothing is typed (`reactions.ts`), the arrows moving through them and
// Enter choosing. It lies over the page, under what opened it or over it
// where there is no room under, wholly in the window at a phone's width
// too, and stays until an emoji is chosen, something outside it is
// pressed, or Escape, which goes no further than it.
//
// The factory's own emoji come first, under Custom (card 1253,
// `ownemoji.ts`), found by the same search, each chosen as its name
// (`:shipit:`); whoever may add one has Add emoji there, which turns the
// panel into the small form that adds one (`views/ownemoji.tsx`), and one
// they may remove has Remove in the foot while the keys are at it, into the
// Trash with Undo. The arrows move among rows that need not be whole.

import { createPortal } from 'preact';
import { useEffect, useId, useMemo, useRef, useState } from 'preact/hooks';
import { calledEmoji } from '../emoji.ts';
import { movedAmong, placed } from '../icons.ts';
import { ownFound, ownMay, ownNamed, ownWritten, removeOwnEmoji } from '../ownemoji.ts';
import { chosenEmoji, offeredEmoji, recentEmoji, shortcodeOf } from '../reactions.ts';
import { restore, movedSaid } from '../trash.ts';
import { attempt, toast } from '../store.ts';
import { tabRound } from '../ui.tsx';
import { classes } from '../util.ts';
import { AddEmoji, OwnEmoji } from './ownemoji.tsx';

const WIDE = 320;
const tall = () => (window.matchMedia('(pointer: coarse)').matches ? 360 : 330);

export function EmojiPicker({ opener, label, onChoose, onClose }: { opener: { current: HTMLElement | null }; label: string; onChoose: (emoji: string) => void; onClose: () => void }) {
  const id = useId();
  const panel = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const grid = useRef<HTMLDivElement>(null);
  const [typed, setTyped] = useState('');
  const [marked, setMarked] = useState(0);
  const [aimed, setAimed] = useState(false);
  const where = () => {
    const size = { width: Math.min(WIDE, window.innerWidth - 16), height: Math.min(tall(), window.innerHeight - 16) };
    const at = opener.current?.getBoundingClientRect() ?? { left: 8, top: 8, bottom: 8 };
    return { ...size, ...placed(at, size, { width: window.innerWidth, height: window.innerHeight }) };
  };
  const [place, setPlace] = useState(where);
  const [adding, setAdding] = useState(false);
  // The factory's own are offered under Custom, and the built-in after them, the recent first: one of the factory's
  // own chosen lately is under Custom already.
  const recent = recentEmoji.value.filter((one) => !one.startsWith(':'));
  const own = ownFound(typed);
  const mayAdd = ownMay.value.add;
  const custom = own.length > 0 || (mayAdd && !typed.trim());
  const builtIn = useMemo(() => offeredEmoji(typed, recent), [typed, recent]);
  const names = [...own.map(ownWritten), ...builtIn];
  const at = Math.min(marked, Math.max(0, names.length - 1));
  const take = (emoji: string) => {
    chosenEmoji(emoji);
    onChoose(emoji);
  };

  useEffect(() => {
    input.current?.focus({ preventScroll: true });
    const inside = (target: EventTarget | null) => target instanceof Node && (panel.current?.contains(target) || opener.current?.contains(target));
    const away = (event: Event) => {
      if (!inside(event.target)) onClose();
    };
    const put = (event: Event) => {
      if (event.type === 'scroll' && event.target instanceof Node && panel.current?.contains(event.target)) return;
      setPlace(where());
    };
    window.addEventListener('pointerdown', away, true);
    window.addEventListener('resize', put);
    window.addEventListener('scroll', put, true);
    return () => {
      window.removeEventListener('pointerdown', away, true);
      window.removeEventListener('resize', put);
      window.removeEventListener('scroll', put, true);
    };
  }, []);

  useEffect(() => {
    const box = grid.current;
    const one = box?.querySelector<HTMLElement>('[aria-selected="true"]');
    if (!box || !one) return;
    const top = one.offsetTop - box.offsetTop;
    if (top < box.scrollTop) box.scrollTop = top - 4;
    else if (top + one.offsetHeight > box.scrollTop + box.clientHeight) box.scrollTop = top + one.offsetHeight - box.clientHeight + 4;
  }, [at]);

  const onKey = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      // The picker's alone: a drawer or a composer it was opened over is left as it is; the form back to the emoji.
      event.preventDefault();
      event.stopPropagation();
      if (adding) return setAdding(false);
      onClose();
      return;
    }
    if (adding) return;
    if (event.key === 'Enter') {
      event.preventDefault();
      const name = names[at];
      if (name) take(name);
      return;
    }
    const upOrDown = event.key === 'ArrowDown' || event.key === 'ArrowUp';
    if (!upOrDown && !(aimed && (event.key === 'ArrowLeft' || event.key === 'ArrowRight'))) return;
    event.preventDefault();
    setAimed(true);
    const boxes = [...(grid.current?.querySelectorAll<HTMLElement>('[role="option"]') ?? [])].map((one) => ({ top: one.offsetTop, left: one.offsetLeft }));
    setMarked(movedAmong(boxes, at, event.key));
  };
  const said = (emoji: string) => {
    const mine = ownNamed(emoji);
    if (mine) return `${emoji}  added by ${mine.by_name}`;
    const code = shortcodeOf(emoji);
    return code ? `${calledEmoji(emoji)}  :${code}:` : calledEmoji(emoji);
  };

  // What the keys are at, where it is one of the factory's own the reader may remove.
  const removable = ownNamed(names[at] ?? '')?.may_remove ? ownNamed(names[at]!) : null;
  const remove = async (name: string) => {
    const done = await attempt(() => removeOwnEmoji(name));
    if (!done) return;
    input.current?.focus({ preventScroll: true });
    const trash = done.trash;
    toast(`:${name}: ${movedSaid(done.kept ?? null)}`, false, trash ? () => void attempt(() => restore(trash)) : undefined);
  };
  const option = (name: string, index: number) => {
    const mine = name.startsWith(':') ? ownNamed(name) : null;
    return (
      <button
        key={name}
        id={`${id}-${index}`}
        type="button"
        role="option"
        class={classes('iconpick-one emoji', mine && 'own', !mine && index - own.length < recent.length && !typed.trim() && 'recent')}
        aria-selected={index === at}
        aria-label={mine ? name : calledEmoji(name)}
        title={said(name)}
        data-emoji={name}
        tabIndex={-1}
        onMouseDown={(event) => event.preventDefault()}
        onClick={() => take(name)}
      >
        {mine ? <OwnEmoji own={mine} written={name} /> : name}
      </button>
    );
  };

  return createPortal(
    <div ref={panel} onKeyDown={(event) => {
        if (adding && event.key === 'Escape') onKey(event);
        else if (panel.current) tabRound(event, panel.current);
      }} class={classes('iconpick emojipick', adding && 'adding')} role="dialog" aria-label={label} style={`left:${place.left}px;top:${place.top}px;width:${place.width}px;height:${place.height}px`}>
      {adding ? (
        <AddEmoji
          onAdded={(one) => {
            setAdding(false);
            setTyped(one.name);
            setMarked(0);
            requestAnimationFrame(() => input.current?.focus({ preventScroll: true }));
          }}
          onCancel={() => {
            setAdding(false);
            requestAnimationFrame(() => input.current?.focus({ preventScroll: true }));
          }}
        />
      ) : (
        <>
          <input
            ref={input}
            class="iconpick-filter"
            type="text"
            role="combobox"
            aria-label="Find an emoji"
            aria-expanded="true"
            aria-autocomplete="list"
            aria-controls={`${id}-emoji`}
            aria-activedescendant={names[at] ? `${id}-${at}` : undefined}
            placeholder="Find an emoji"
            autocomplete="off"
            spellcheck={false}
            value={typed}
            onInput={(event) => {
              setTyped(event.currentTarget.value);
              setMarked(0);
              setAimed(false);
              if (grid.current) grid.current.scrollTop = 0;
            }}
            onKeyDown={onKey}
          />
          <div ref={grid} id={`${id}-emoji`} class="iconpick-grid" role="listbox" aria-label="Emoji">
            {custom && (
              <div class="iconpick-head" role="presentation">
                <span>Custom</span>
                {mayAdd && (
                  <button type="button" class="ghost iconpick-add" onMouseDown={(event) => event.preventDefault()} onClick={() => setAdding(true)}>
                    Add emoji
                  </button>
                )}
              </div>
            )}
            {own.map((one, index) => option(ownWritten(one), index))}
            {custom && own.length === 0 && <div class="iconpick-none faint iconpick-few">None yet: add the first.</div>}
            {custom && builtIn.length > 0 && (
              <div class="iconpick-head" role="presentation">
                <span>Emoji</span>
              </div>
            )}
            {builtIn.map((name, index) => option(name, own.length + index))}
            {names.length === 0 && <div class="iconpick-none faint">No emoji is called that, or found by it.</div>}
          </div>
          <div class="iconpick-foot">
            <span class="grow truncate" aria-live="polite">
              {names[at] ? said(names[at]) : ''}
            </span>
            {removable ? (
              <button type="button" class="ghost iconpick-remove" onMouseDown={(event) => event.preventDefault()} onClick={() => void remove(removable.name)} title={`Remove :${removable.name}: into the Trash`}>
                Remove
              </button>
            ) : (
              <span class="faint">{names.length === 1 ? '1 emoji' : `${names.length} emoji`}</span>
            )}
          </div>
        </>
      )}
    </div>,
    document.body,
  );
}
