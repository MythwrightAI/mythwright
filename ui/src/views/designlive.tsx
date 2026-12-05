// Who else is on a design's canvas, and where (D8): their faces at the
// canvas's head, each in a colour of their own as on a topic's page; their
// pointers on the board with their names, in the board's coordinates so
// that each follows the pan and the zoom; and what each has selected,
// outlined in their colour. A face pressed follows them: the view goes
// where theirs goes until the board is moved by hand.
//
// It goes through the daemon's room of the project's design
// (`topics::designs`, a room of `topics::live`): the page says where it is
// as that changes (its pointer a few times a second at most:
// `POINTER_EVERY_MS`) and every `HERE_EVERY_MS` while it is open, and that
// it went as it goes; and hears the others as they say it
// (`design.live.here`, passed on, never kept).

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import type { Box } from '../snapping.ts';
import type { CanvasPlace } from '../designread.ts';
import { designApi } from '../designread.ts';
import { paced, POINTER_EVERY_MS } from '../designtogether.ts';
import type { Ink } from '../inks.ts';
import { INK_VAR, inksOf } from '../topiclive.ts';
import { me } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { HERE_EVERY_MS } from './topiclive.tsx';
import { useAway } from '../away.ts';

/** Somebody else's page on the canvas, as the daemon says it. */
export interface Other {
  client: string;
  by: string;
  name: string;
  agent: boolean;
  ink: Ink;
  canvas: CanvasPlace;
}

function otherOf(value: unknown): Omit<Other, 'ink'> | null {
  const one = (value ?? {}) as Record<string, unknown>;
  if (typeof one.client !== 'string' || typeof one.by !== 'string') return null;
  const canvas = (typeof one.canvas === 'object' && one.canvas !== null ? one.canvas : {}) as CanvasPlace;
  return { client: one.client, by: one.by, name: typeof one.name === 'string' && one.name ? one.name : one.by, agent: one.agent === true, canvas };
}

/** Who else is on the canvas of `project`, and what says where this page is; nothing is said while `on` is false. */
export function useCanvasLive(project: string, on: boolean) {
  const client = useMemo(() => `c-${Math.random().toString(36).slice(2, 12)}`, []);
  const [all, setAll] = useState<Omit<Other, 'ink'>[]>([]);
  const place = useRef<CanvasPlace>({});
  const last = useRef(0);
  const timer = useRef(0);
  const mine = me.value?.actor ?? '';
  // Drawn again only where somebody else's place changed: a page's own pointer said again and again draws nothing.
  const keep = (here: unknown[]) => {
    const now = here.map(otherOf).filter((one): one is Omit<Other, 'ink'> => one !== null && one.client !== client);
    setAll((was) => (JSON.stringify(was) === JSON.stringify(now) ? was : now));
  };
  const tell = () => {
    last.current = Date.now();
    window.clearTimeout(timer.current);
    timer.current = 0;
    if (on) designApi.here(project, client, place.current).then((said) => keep(said.here), () => undefined);
  };
  // Gone while its tab is away in the desktop window, here again as it shows (`away.ts`).
  const away = useAway();
  useEffect(() => {
    if (!on || away) return;
    tell();
    const every = window.setInterval(tell, HERE_EVERY_MS);
    const gone = () => void designApi.here(project, client, null, true).catch(() => undefined);
    window.addEventListener('pagehide', gone);
    return () => {
      window.clearInterval(every);
      window.clearTimeout(timer.current);
      window.removeEventListener('pagehide', gone);
      gone();
    };
  }, [project, on, away]);
  useEvents(
    'design.live.here',
    (event) => {
      const data = (event.data ?? {}) as Record<string, unknown>;
      if (data.project !== project || data.client === client) return;
      const one = otherOf(data);
      if (!one) return;
      setAll((was) => {
        const rest = was.filter((other) => other.client !== one.client);
        return data.gone === true ? rest : [...rest, one].sort((a, b) => (a.client < b.client ? -1 : 1));
      });
    },
    [project],
  );
  /** Says where this page is now: at once for what is chosen, a few times a second at most for what moves. */
  const say = (now: CanvasPlace, moving = false) => {
    place.current = { ...place.current, ...now };
    if (!moving || paced(last.current, Date.now())) return tell();
    if (!timer.current) timer.current = window.setTimeout(tell, POINTER_EVERY_MS);
  };
  const inks = inksOf([mine, ...all.map((one) => one.by)]);
  const others: Other[] = all.filter((one) => one.by !== mine || one.client !== client).map((one) => ({ ...one, ink: inks.get(one.by)! }));
  return { client, others, say };
}

/** Others' pointers on the page shown, each an arrow and their name in their colour, drawn on the board. */
export function TheirPointers({ others, page }: { others: Other[]; page: string | null }) {
  return (
    <>
      {others
        .filter((one) => one.canvas.pointer && (!one.canvas.page || one.canvas.page === page))
        .map((one) => (
          <div key={one.client} class="live-pointer" data-who={one.name} style={{ '--who': INK_VAR[one.ink], left: `${one.canvas.pointer!.x}px`, top: `${one.canvas.pointer!.y}px` }} aria-hidden="true">
            <svg viewBox="0 0 16 16" width="16" height="16">
              <path d="M1 1 L1 13 L4.5 9.5 L7 15 L9 14 L6.6 8.6 L11.5 8.6 Z" />
            </svg>
            <span class="live-pointer-name">{one.name}</span>
          </div>
        ))}
    </>
  );
}

/** What others have selected on the page shown, outlined in their colour with their name, drawn on the board. */
export function TheirSelections({ others, rectOf, frames }: { others: Other[]; rectOf: (screen: string, id: string) => Box | null; frames: ReadonlySet<string> }) {
  return (
    <>
      {others.flatMap((one) => {
        const chosen = one.canvas.selection;
        if (!chosen || !frames.has(chosen.screen)) return [];
        return chosen.nodes.flatMap((id, nth) => {
          const rect = rectOf(chosen.screen, id);
          return rect
            ? [
                <div key={`${one.client}-${id}`} class="live-selected" data-who={one.name} data-node={id} style={{ '--who': INK_VAR[one.ink], left: `${rect.x}px`, top: `${rect.y}px`, width: `${rect.width}px`, height: `${rect.height}px` }} aria-hidden="true">
                  {nth === 0 && <span class="live-selected-name">{one.name}</span>}
                </div>,
              ]
            : [];
        });
      })}
    </>
  );
}
