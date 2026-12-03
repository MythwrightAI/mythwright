// What one person wrote in one thing in one sitting is one line of a
// history (card 853): the saves of a document's words, made as it is typed,
// came to many lines (`adam changed its body` eight times over thirteen
// minutes). Every history the client draws (a row's own, Activity's for a
// workspace or the factory, a table's Analytics) folds them so: a change of
// a long field (said `changed its <field>`, as `kernel::became` says one
// whose words are too long to say) by the same somebody to the same record,
// each no further from the next than a sitting allows (`SITTING_MS`, as a
// page's revisions fold a sitting: `kernel::topics::folds`), lines of other
// things between them or not. The folded line stands where the newest of
// them stood, said `wrote in its body · 8 saves over 13 min`; opened, it
// shows each save, and what the whole sitting changed. Nothing kept is
// lost: it is only shown together. Plain values, with cases
// (`sittings.test.ts`).

/** How far apart two saves of one sitting may be: as `kernel::topics::SITTING_MS`. */
export const SITTING_MS = 10 * 60 * 1000;

/** A line of a history, as far as folding goes: when it was, its place, what it says, and who it says did it first. */
export interface Foldable {
  ts: number;
  seq: number;
  said: string;
  /** Who did it, by the name its words begin with (`Ada changed its body`), where they do. */
  who?: string;
}

/** What a line says was done, without who did it before it: `changed its body`. */
export function done(line: Foldable): string {
  const said = line.said.trim();
  return line.who && said.startsWith(`${line.who} `) ? said.slice(line.who.length + 1) : said;
}

/** A line as it is drawn: one line, or the newest of a sitting's saves with every save of it, the newest first. */
export interface Folded<T> {
  line: T;
  saves: T[];
}

/** Whether a line says a long field was written: `changed its body`, with no `from` and `to`. */
export function writes(said: string): boolean {
  return /^changed its [a-z][a-z0-9 _-]*$/i.test(said.trim()) && !/ from .* to /.test(said);
}

/**
 * `lines`, the newest first, with each sitting's saves folded into its newest: `whose` says what a line is of and by
 * whom (its record and actor), or nothing for a line that never folds; only lines that write fold.
 */
export function folded<T extends Foldable>(lines: T[], whose: (line: T) => string | null): Folded<T>[] {
  const out: Folded<T>[] = [];
  // The sitting each record and somebody are in, as far back as it has been read, by what is folded and what it says.
  const open = new Map<string, Folded<T>>();
  for (const line of lines) {
    const who = writes(done(line)) ? whose(line) : null;
    if (who === null) {
      out.push({ line, saves: [line] });
      continue;
    }
    const key = `${who}\u0000${done(line)}`;
    const sitting = open.get(key);
    const oldest = sitting?.saves.at(-1);
    if (sitting && oldest && oldest.ts - line.ts <= SITTING_MS) {
      sitting.saves.push(line);
      continue;
    }
    const fresh = { line, saves: [line] };
    open.set(key, fresh);
    out.push(fresh);
  }
  return out;
}

/** How long a sitting took, in words: `13 min`, `under a minute`, `2 h 5 min`. */
export function lasted(ms: number): string {
  const minutes = Math.round(ms / 60000);
  if (minutes < 1) return 'under a minute';
  if (minutes < 60) return `${minutes} min`;
  const hours = Math.floor(minutes / 60);
  return minutes % 60 ? `${hours} h ${minutes % 60} min` : `${hours} h`;
}

/** What a folded line says: `Ada wrote in its body · 8 saves over 13 min`, who first where its words begin so; a line alone says what it said. */
export function sittingSaid<T extends Foldable>(one: Folded<T>): string {
  if (one.saves.length < 2) return one.line.said;
  const field = done(one.line).replace(/^changed its /i, '');
  const by = one.line.who && one.line.said.trim().startsWith(`${one.line.who} `) ? `${one.line.who} ` : '';
  const span = one.saves[0]!.ts - one.saves.at(-1)!.ts;
  const took = lasted(span);
  return `${by}wrote in its ${field} · ${one.saves.length} saves ${took === 'under a minute' ? 'in' : 'over'} ${took}`;
}
