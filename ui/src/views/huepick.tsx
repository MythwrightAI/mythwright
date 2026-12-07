// Choosing the colour an option of a choice is drawn in (`hues.ts`): a
// button beside the option with its colour's swatch, and, pressed, the
// colours each on a line of their own in its place, its name beside its
// swatch and the one it is drawn in ticked, as Notion's option menu has
// them. Drawn where the option is (a column's options, a cell's dropdown),
// so that nothing more floats over what already floats. Where the table
// declares a colour of the option and somebody chose another, As declared
// comes first, with the declared colour's swatch: it lets the chosen one go
// (`null`), and the option is drawn as declared again.

import { colour } from '../pills.ts';
import { HUE_NAMES, HUES } from '../hues.ts';
import type { Hue } from '../hues.ts';

/** Keeps the caret where it is, where the pick is drawn in something that closes as the caret leaves it (a cell's dropdown). */
const keep = (event: MouseEvent) => event.preventDefault();

/** The button that opens the colours of `option`, with the swatch of the one it is drawn in. */
export function HueOpen({ option, hue, held, described, onOpen }: { option: string; hue: Hue | null; held?: boolean; described?: boolean; onOpen: () => void }) {
  return (
    <button
      type="button"
      class="ghost icon hue-open"
      aria-label={`Colour of ${option}`}
      // Where it opens what the option means too (`describing.tsx`), it says so.
      title={described ? 'Choose the colour it is drawn in, and say what it means' : 'Choose the colour it is drawn in'}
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

/** The colours `option` may be drawn in, the one it is ticked; a press chooses one, or As declared (`null`) where `declared` is one to go back to. */
export function HuePick({ option, hue, declared, held, onPick }: { option: string; hue: Hue | null; declared?: Hue | null; held?: boolean; onPick: (hue: Hue | null) => void }) {
  return (
    <div class="hue-pick" role="radiogroup" aria-label={`Colour of ${option}`}>
      <div class="hue-pick-head" aria-hidden="true">
        Colour of {option}
      </div>
      {declared && (
        <button type="button" role="radio" class="hue-choice hue-declared" data-hue="declared" aria-checked={false} title={`Drawn in ${HUE_NAMES[declared]}, as the table declares it`} onMouseDown={held ? keep : undefined} onClick={() => onPick(null)}>
          <span class={`hue-swatch hue-${declared}`} aria-hidden="true" />
          As declared
        </button>
      )}
      {HUES.map((one) => (
        <button key={one} type="button" role="radio" class="hue-choice" data-hue={one} aria-checked={one === hue} onMouseDown={held ? keep : undefined} onClick={() => onPick(one)}>
          <span class={`hue-swatch hue-${one}`} aria-hidden="true" />
          {HUE_NAMES[one]}
        </button>
      ))}
    </div>
  );
}
