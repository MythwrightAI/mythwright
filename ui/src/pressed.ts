// What a switch of a view shows while what it was pressed for is on its way.
//
// A view's switches (the columns it shows, what a board's cards say) are
// drawn from the view as the page last heard of it, and a press asks for
// the view to be saved with the change. Until that is answered, the view
// as heard of still says the switch is as it was, and whatever redraws the
// switch in that time draws it back so: the answer to the press before,
// or the tables read again after that one. On a busy machine a switch
// pressed a moment after another went off again for as long as its own
// save took, a click that seemed to do nothing, and a check that pressed
// it was told so (card 743). So a press is held until it is answered, and
// drawn over the view as heard of.

/** The presses not yet answered, by the name of the switch: what each asked for, and which press it was. */
export type Presses = ReadonlyMap<string, { on: boolean; nth: number }>;

/** The presses with one more: a switch pressed again before the first was answered shows what it was pressed for last. */
export function pressed(presses: Presses, name: string, on: boolean, nth: number): Presses {
  return new Map(presses).set(name, { on, nth });
}

/**
 * The presses once press `nth` of switch `name` was answered, saved or refused: the view as heard of says from then
 * what it shows. A later press of the same switch is still on its way, and stays.
 */
export function answered(presses: Presses, name: string, nth: number): Presses {
  if (presses.get(name)?.nth !== nth) return presses;
  const left = new Map(presses);
  left.delete(name);
  return left;
}

/** Each switch as it is drawn: as it was last pressed while that is on its way, else as the view says. */
export function shownWith<T extends { field: { name: string }; shown: boolean }>(lines: T[], presses: Presses): T[] {
  if (presses.size === 0) return lines;
  return lines.map((line) => {
    const press = presses.get(line.field.name);
    return press === undefined || press.on === line.shown ? line : { ...line, shown: press.on };
  });
}
