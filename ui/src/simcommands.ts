// Every action on a visual or a simulation being played, by its name as a
// command, with what it is called and the keys the client binds to it: the
// one list of them, taken up whole in the `visual` context
// (`commandspecs.ts`), heard where the keyboard is on the drawer's stage or
// on a page drawn among a page's words, so that each is in the palette and
// rebound in System › Hotkeys. Each tells the frame by the protocol
// (`simproto.ts`), through `simframes.ts`.

import type { CanvasCommand } from './canvascommands.ts';
import { fullSim, holderAt, leaveStage, openStop, SCRUB, scrubSim, speedSim, tellSim } from './simframes.ts';

const c = (id: string, title: string, ...keys: string[]): CanvasCommand => ({ id, title, keys });

export const SIM_COMMANDS: CanvasCommand[] = [
  c('visual.toggle', 'Play or pause the visual', 'space'),
  c('visual.step', 'One step of the visual, paused', '.'),
  c('visual.back', 'Scrub the visual back', 'h', 'left'),
  c('visual.forward', 'Scrub the visual forward', 'l', 'right'),
  c('visual.slow', 'Play the visual at its slowest', '1'),
  c('visual.middle', 'Play the visual at its middle speed', '2'),
  c('visual.fast', 'Play the visual at its fastest', '3'),
  c('visual.next-step', 'The next step of its lesson', 'n'),
  c('visual.prev-step', 'The step of its lesson before', 'p'),
  c('visual.restart', 'Play the visual again from its start', 'r'),
  c('visual.full', 'The visual full screen, or back', 'f'),
  c('visual.leave', 'Back to the page', 'escape'),
  c('visual.open', 'Open the visual, or give it the keyboard', 'enter'),
];

/** Does the command `id` on the frame the keyboard is on, or the drawer's stage: whether it did anything. */
export function actOnSim(element: Element | null, id: string): boolean {
  const holder = holderAt(element);
  switch (id) {
    case 'visual.toggle':
      return tellSim(holder, 'toggle');
    case 'visual.step':
      return tellSim(holder, 'step');
    case 'visual.back':
      return scrubSim(holder, -SCRUB);
    case 'visual.forward':
      return scrubSim(holder, SCRUB);
    case 'visual.slow':
      return speedSim(holder, 1);
    case 'visual.middle':
      return speedSim(holder, 2);
    case 'visual.fast':
      return speedSim(holder, 3);
    case 'visual.next-step':
      return tellSim(holder, 'next');
    case 'visual.prev-step':
      return tellSim(holder, 'prev');
    case 'visual.restart':
      return tellSim(holder, 'restart');
    case 'visual.full':
      return fullSim(holder);
    case 'visual.leave':
      return leaveStage(element);
    case 'visual.open':
      return openStop(element);
    default:
      return false;
  }
}
