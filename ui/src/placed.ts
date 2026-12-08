// Where a table's column is put among its columns once somebody carries one of its properties to another line
// (card 1138, as Notion moves a database's properties): said to the daemon as just after another column or before
// them all (`studio::added`, `typed::placed`), with the order the reader sees them in, which is what that is said of.
// One order for the table, for everybody: the properties of its rows and documents, Edit properties, a row's form
// and a view that says no order of its own all stand in it. Nothing here draws anything.

/** Where a column is put: just after another, or before every other. */
export type Spot = { after: string } | { first: true };

/**
 * Where the column `name`, carried to the `to`th place among the lines that are drawn (`shown`, itself among them),
 * stands among every column as they stand (`standing`): after the line drawn before it there, or where it is put
 * before the first line drawn, just after what stands before that one among them all, else first. Nothing, where it is
 * where it was.
 */
export function spotOf(standing: string[], shown: string[], name: string, to: number): Spot | null {
  const rest = shown.filter((one) => one !== name);
  const at = Math.max(0, Math.min(rest.length, to));
  const next = [...rest.slice(0, at), name, ...rest.slice(at)];
  if (next.join('\n') === shown.join('\n')) return null;
  if (at > 0) return { after: rest[at - 1]! };
  const whole = standing.filter((one) => one !== name);
  const before = whole.indexOf(rest[0] ?? '');
  return before > 0 ? { after: whole[before - 1]! } : { first: true };
}

/** The lines drawn as they would stand with `name` carried to the `to`th place among them, while it is carried. */
export function carriedTo(shown: string[], name: string, to: number): string[] {
  const rest = shown.filter((one) => one !== name);
  const at = Math.max(0, Math.min(rest.length, to));
  return [...rest.slice(0, at), name, ...rest.slice(at)];
}
