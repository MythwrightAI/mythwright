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

import { createPortal } from 'preact';
import { useEffect, useId, useMemo, useRef, useState } from 'preact/hooks';
import { calledEmoji } from '../emoji.ts';
import { moved, placed } from '../icons.ts';
import { chosenEmoji, offeredEmoji, recentEmoji, shortcodeOf } from '../reactions.ts';
import { tabRound } from '../ui.tsx';
import { classes } from '../util.ts';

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
  const recent = recentEmoji.value;
  const names = useMemo(() => offeredEmoji(typed, recent), [typed, recent]);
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
    if (event.key === 'Escape') {
      // The picker's alone: a drawer or a composer it was opened over is left as it is.
      event.preventDefault();
      event.stopPropagation();
      onClose();
      return;
    }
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
    setMarked(moved(at, event.key, columns(), names.length));
  };
  const said = (emoji: string) => {
    const code = shortcodeOf(emoji);
    return code ? `${calledEmoji(emoji)}  :${code}:` : calledEmoji(emoji);
  };

  return createPortal(
    <div ref={panel} onKeyDown={(event) => panel.current && tabRound(event, panel.current)} class="iconpick emojipick" role="dialog" aria-label={label} style={`left:${place.left}px;top:${place.top}px;width:${place.width}px;height:${place.height}px`}>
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
        {names.map((name, index) => (
          <button
            key={name}
            id={`${id}-${index}`}
            type="button"
            role="option"
            class={classes('iconpick-one emoji', index < recent.length && !typed.trim() && 'recent')}
            aria-selected={index === at}
            aria-label={calledEmoji(name)}
            title={said(name)}
            data-emoji={name}
            tabIndex={-1}
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => take(name)}
          >
            {name}
          </button>
        ))}
        {names.length === 0 && <div class="iconpick-none faint">No emoji is called that, or found by it.</div>}
      </div>
      <div class="iconpick-foot">
        <span class="grow truncate" aria-live="polite">
          {names[at] ? said(names[at]) : ''}
        </span>
        <span class="faint">{names.length === 1 ? '1 emoji' : `${names.length} emoji`}</span>
      </div>
    </div>,
    document.body,
  );
}
