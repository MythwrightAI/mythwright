// The inspector's Border: which side is edited, as Figma's per-side
// stroke (All, Top, Right, Bottom, Left: a row of marks beside the title,
// each side that says something of its own marked), then its Width beside
// the Radius, its Style and its Colour, in the rows every part has. All
// edits `border-width`, `border-style` and `border-color`; a side its own
// longhands (`border-bottom-width` …), each field showing what every side
// is where the side says nothing itself. A side said in CSS's shorthand
// (`border-bottom: 1px solid {color.border}`, as an agent writes it) is
// shown in its fields, and the first edit of one says the side as its
// three longhands (`sideWrites`).

import { useState } from 'preact/hooks';
import type { Role, Side } from '../designborder.ts';
import { longhandOf, shorthandOf, SIDES, sideSays, sideSaysAny, sideWrites } from '../designborder.ts';
import { withStyleThere } from '../designedit.ts';
import { withStyleAt } from '../designinstance.ts';
import type { Tokens } from '../designtokens.ts';
import type { Json } from '../designvalues.ts';
import type { Editor } from './designedit.tsx';
import { StyleField } from './designfields.tsx';

interface BorderProps {
  editor: Editor;
  screen: string;
  id: string;
  /** The node's style where it is edited (at the breakpoint, or as drawn inside its instance). */
  style: Record<string, Json>;
  tokens: Tokens | null;
  writes: boolean;
  /** What is said where it is edited: the instance's override of it, or the breakpoint's own. */
  said: Record<string, Json>;
  at: string | null;
}

const NAMES: Record<Side | 'all', string> = { all: 'All sides', top: 'Top', right: 'Right', bottom: 'Bottom', left: 'Left' };
const CHOICES: (Side | 'all')[] = ['all', ...SIDES];

/** A square with the side it stands for drawn strong, the rest faint; every side strong for All. */
function SideMark({ side }: { side: Side | 'all' }) {
  const ends: Record<Side, [number, number, number, number]> = { top: [3, 3, 13, 3], right: [13, 3, 13, 13], bottom: [3, 13, 13, 13], left: [3, 3, 3, 13] };
  return (
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <rect x="3" y="3" width="10" height="10" rx="1" fill="none" stroke="currentColor" stroke-width={side === 'all' ? 1.6 : 1} opacity={side === 'all' ? 1 : 0.35} stroke-dasharray={side === 'all' ? undefined : '2 1.5'} />
      {side !== 'all' && <line x1={ends[side][0]} y1={ends[side][1]} x2={ends[side][2]} y2={ends[side][3]} stroke="currentColor" stroke-width="2" stroke-linecap="round" />}
    </svg>
  );
}

/** The Border part of the inspector: the side edited, and its width, radius, style and colour. */
export function BorderPart({ editor, screen, id, style, tokens, writes, said, at }: BorderProps) {
  const [chosen, choose] = useState<Side | 'all'>('all');
  const side: Side | null = chosen === 'all' ? null : chosen;
  const put = (changes: [string, Json | null][]) =>
    editor.apply(screen, (was) => changes.reduce((now, [property, value]) => (at ? withStyleThere(now, id, at, property, value) : withStyleAt(now, id, property, value)), was), [id]);
  const field = (role: Role) => {
    const property = longhandOf(side, role);
    const fallback = side ? sideSays(style, null, role, tokens) : undefined;
    return (
      <StyleField
        key={property}
        editor={editor}
        screen={screen}
        id={id}
        property={property}
        value={sideSays(style, side, role, tokens)}
        tokens={tokens}
        writes={writes}
        overridden={property in said || shorthandOf(side) in said}
        at={at}
        put={(value) => put(sideWrites(style, side, role, value, tokens))}
        fallback={fallback === undefined ? undefined : String(fallback)}
      />
    );
  };
  const move = (by: number, from: HTMLElement) => {
    const next = CHOICES[(CHOICES.indexOf(chosen) + by + CHOICES.length) % CHOICES.length]!;
    choose(next);
    (from.parentElement?.querySelector(`[data-side="${next}"]`) as HTMLElement | null)?.focus();
  };
  return (
    <div class="inspect-part inspect-border" data-side-edited={chosen}>
      <div class="inspect-head">
        <h4>Border</h4>
        <div class="inspect-sides" role="radiogroup" aria-label="Border sides">
          {CHOICES.map((one) => (
            <button
              key={one}
              type="button"
              role="radio"
              data-side={one}
              aria-checked={chosen === one}
              aria-label={NAMES[one]}
              title={one === 'all' ? 'Edit the border of every side' : `Edit the ${one} border alone`}
              tabIndex={chosen === one ? 0 : -1}
              data-said={sideSaysAny(style, one === 'all' ? null : one) ? 'true' : undefined}
              onClick={() => choose(one)}
              onKeyDown={(event) => {
                if (event.key === 'ArrowRight' || event.key === 'ArrowDown') move(1, event.currentTarget);
                else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') move(-1, event.currentTarget);
                else return;
                event.preventDefault();
                event.stopPropagation();
              }}
            >
              <SideMark side={one} />
            </button>
          ))}
        </div>
      </div>
      <div class="inspect-pair">
        {field('width')}
        <StyleField key="border-radius" editor={editor} screen={screen} id={id} property="border-radius" value={style['border-radius']} tokens={tokens} writes={writes} overridden={'border-radius' in said} at={at} />
      </div>
      {field('style')}
      {field('color')}
    </div>
  );
}
