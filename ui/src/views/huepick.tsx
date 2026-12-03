// Choosing the colour an option of a choice is drawn in (`hues.ts`): a
// button beside the option with its colour's swatch, and, pressed, the
// colours each on a line of their own in its place, its name beside its
// swatch and the one it is drawn in ticked, as Notion's option menu has
// them. Drawn where the option is (a column's options, a cell's dropdown),
// so that nothing more floats over what already floats.

import { colour } from '../pills.ts';
import { HUE_NAMES, HUES } from '../hues.ts';
import type { Hue } from '../hues.ts';

/** Keeps the caret where it is, where the pick is drawn in something that closes as the caret leaves it (a cell's dropdown). */
const keep = (event: MouseEvent) => event.preventDefault();

/** The button that opens the colours of `option`, with the swatch of the one it is drawn in. */
export function HueOpen({ option, hue, held, onOpen }: { option: string; hue: Hue | null; held?: boolean; onOpen: () => void }) {
  return (
    <button
      type="button"
      class="ghost icon hue-open"
      aria-label={`Colour of ${option}`}
      title="Choose the colour it is drawn in"
      onMouseDown={held ? keep : undefined}
      onClick={(event) => {
        event.stopPropagation();
        onOpen();
      }}
    >
      <span class={`hue-swatch ${hue ? `hue-${hue}` : `tag-${colour(option)}`}`} aria-hidden="true" />
    </button>
  );
}

/** The colours `option` may be drawn in, the one it is ticked; a press chooses one. */
export function HuePick({ option, hue, held, onPick }: { option: string; hue: Hue | null; held?: boolean; onPick: (hue: Hue) => void }) {
  return (
    <div class="hue-pick" role="radiogroup" aria-label={`Colour of ${option}`}>
      <div class="hue-pick-head" aria-hidden="true">
        Colour of {option}
      </div>
      {HUES.map((one) => (
        <button key={one} type="button" role="radio" class="hue-choice" data-hue={one} aria-checked={one === hue} onMouseDown={held ? keep : undefined} onClick={() => onPick(one)}>
          <span class={`hue-swatch hue-${one}`} aria-hidden="true" />
          {HUE_NAMES[one]}
        </button>
      ))}
    </div>
  );
}
