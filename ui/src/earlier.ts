// The earlier text of a record's long fields, a press away from the line of its history that says it changed, as a
// wiki page's revisions are (`typed::earlier` in the daemon, which keeps it in the write of the change). A line
// whose event kept a field's earlier text says so (`earlier`, the fields by name); one whose event carried what the
// field was and is (a short value) already says both, and is not offered it. Functions of plain values, with their
// cases (`earlier.test.ts`).

/** As much of a line of history as this reads. */
export interface Lined {
  data?: { earlier?: unknown; was?: unknown } | null;
}

/** The fields whose earlier text a line of history leads to: those its event kept, but for any it said from and to itself. */
export function earlierOf(line: Lined): string[] {
  const kept = Array.isArray(line.data?.earlier) ? line.data.earlier.filter((one): one is string => typeof one === 'string') : [];
  const was = line.data?.was;
  const said = was && typeof was === 'object' ? Object.keys(was) : [];
  return kept.filter((field) => !said.includes(field));
}

/** What a field said before and after a change, as the daemon hands it (`GET /api/records/{id}/earlier/{seq}`). */
export interface Earlier {
  field: string;
  was: string;
  now: string;
}

/** What a field is called where its earlier text is shown: its name in words, its first letter a capital. */
export function fieldCalled(field: string): string {
  const words = field.replaceAll('_', ' ');
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/**
 * What a sitting of saves changed (card 853): of each field, what it said before the first (`first`, as the line of its
 * oldest save was read) and after the last (`last`, its newest's), a field either says, in the order they say them.
 */
export function across(first: Earlier[], last: Earlier[]): Earlier[] {
  const fields = [...new Set([...first.map((one) => one.field), ...last.map((one) => one.field)])];
  return fields.map((field) => ({
    field,
    was: (first.find((one) => one.field === field) ?? last.find((one) => one.field === field))!.was,
    now: (last.find((one) => one.field === field) ?? first.find((one) => one.field === field))!.now,
  }));
}
