// What an agent at work is doing, as a bar where it is said to be at work:
// its line among a channel's members and its About (`planbar.ts` says what
// the bar is of). A segment pointed at, or reached by the keyboard, shows
// its task's words and where it stands; the bar as a whole is said as how
// many are done of how many and the one being done. With no plan the bar
// is a thin one that moves along, and says what the agent last did.
//
// On a member's line the whole line is pressed to read about them, and
// nothing in it can be reached by the keyboard by itself: there the bar
// is said with the line, and pointing still shows each task. Where the
// bar stands alone (`reach`), each segment is reached by the keyboard.

import { useState } from 'preact/hooks';
import { nowDoing, planSaid, segmentSaid, segmentsOf } from '../planbar.ts';
import type { PlanTask, Segment } from '../planbar.ts';
import { Floating } from './offered.tsx';

const STANDS: Record<Segment['is'], string> = { done: 'Done', current: 'Being done now', pending: 'Not begun' };

/** The card a pointed or focused part of the bar shows, over it. */
function Tip({ at, words, stands }: { at: HTMLElement; words: string; stands: string }) {
  return (
    <Floating
      beside={() => {
        const box = at.getBoundingClientRect();
        return { left: box.left - 6, above: box.top - 6, below: box.bottom + 6, first: 'over' };
      }}
      class="plan-tip"
      role="tooltip"
      label={stands}
    >
      <span class="plan-tip-words">{words}</span>
      <span class="plan-tip-stands">{stands}</span>
    </Floating>
  );
}

export function PlanBar({ plan, doing, reach }: { plan?: PlanTask[] | undefined; doing: string; reach?: boolean }) {
  const [pointed, setPointed] = useState<{ at: HTMLElement; n: number } | null>(null);
  const segments = plan && plan.length > 0 ? segmentsOf(plan) : null;
  // Shown while pointed at or focused, and put away as either ends.
  const showing = (n: number) => ({
    onMouseEnter: (event: MouseEvent) => setPointed({ at: event.currentTarget as HTMLElement, n }),
    onMouseLeave: () => setPointed(null),
    onFocusIn: (event: FocusEvent) => setPointed({ at: event.currentTarget as HTMLElement, n }),
    onFocusOut: () => setPointed(null),
  });
  if (!segments) {
    const said = nowDoing(doing);
    return (
      <span class="plan-bar plan-working" role="img" aria-label={said} tabIndex={reach ? 0 : undefined} {...showing(-1)}>
        <i />
        {pointed && <Tip at={pointed.at} words={said} stands="Working · no steps listed" />}
      </span>
    );
  }
  const shown = pointed && pointed.n >= 0 ? segments[pointed.n] : undefined;
  return (
    <span class="plan-bar" role={reach ? 'group' : 'img'} aria-label={planSaid(segments)} data-tasks={segments.length}>
      {segments.map((segment, n) => (
        <span
          key={n}
          class={`plan-segment ${segment.is}`}
          data-is={segment.is}
          role={reach ? 'img' : undefined}
          aria-label={reach ? segmentSaid(segment, n, segments.length) : undefined}
          aria-hidden={reach ? undefined : 'true'}
          tabIndex={reach ? 0 : undefined}
          {...showing(n)}
        />
      ))}
      {shown && pointed && <Tip at={pointed.at} words={shown.words} stands={`${STANDS[shown.is]} · ${pointed.n + 1} of ${segments.length}`} />}
    </span>
  );
}
