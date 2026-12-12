// A board's hierarchy of card types in its Settings (card 1032): which types a card of each type may be part of. Each
// type says its own in its form (Part of, a toggle for each type), and its row says it under its name; over the list,
// the hierarchy the factory offers is taken with one press (tasks part of features, bugs and issues), and every type
// let be part of anything again with another. A type that says none may be part of anything, as every board starts.
// The daemon holds a card to it wherever it is changed (`work::nested`), and says the rule where it refuses one.

import { useEffect, useState } from 'preact/hooks';
import { kindOf } from '../kinds.ts';
import { hierarchyChosen, hierarchyOf } from '../kindsapi.ts';
import type { Hierarchy, Kinds } from '../kindsapi.ts';
import { parentsOfKind } from '../kindviews.ts';
import type { Row } from '../table.ts';

/** `Feature`, `Feature or Bug`, `Feature, Bug or Issue`, as the daemon says a rule. */
export const either = (names: string[]) => (names.length < 2 ? (names[0] ?? '') : `${names.slice(0, -1).join(', ')} or ${names[names.length - 1]}`);

/** What a type's row says of what it may be part of: nothing where it may be part of anything. */
export function partOfSaid(row: Row, kinds: Row[]): string {
  const titles = parentsOfKind(row).flatMap((id) => kinds.filter((one) => one.id === id).map((one) => kindOf(one).title));
  return titles.length === 0 ? '' : `Part of ${either(titles)}`;
}

/** The form's Part of: a toggle for each of the board's types, pressed for each a card of this type may be part of. */
export function PartOfField({ kinds, chosen, onChange }: { kinds: Row[]; chosen: string[]; onChange: (next: string[]) => void }) {
  if (kinds.length === 0) return null;
  return (
    <div class="type-field" role="group" aria-label="Part of">
      <span>
        Part of <span class="faint">(none chosen: anything)</span>
      </span>
      <span class="type-parents">
        {kinds.map((row) => {
          const on = chosen.includes(row.id);
          const { title, tag } = kindOf(row);
          return (
            <button key={row.id} type="button" role="checkbox" aria-checked={on} data-parent={row.id} class={on ? `tag tag-${tag} type-parent` : 'tag type-parent type-parent-off'} onClick={() => onChange(on ? chosen.filter((one) => one !== row.id) : [...chosen, row.id])}>
              {on && (
                <span class="type-parent-on" aria-hidden="true">
                  ✓
                </span>
              )}
              {title}
            </button>
          );
        })}
      </span>
    </div>
  );
}

/** The hierarchy offered, over the list of types: taken with one press, and every type let be anything again. */
export function HierarchyOffered({ project, read, doing }: { project: string; read: Kinds | null; doing: (asked: () => Promise<unknown>) => Promise<boolean> }) {
  const [tree, setTree] = useState<Hierarchy | null>(null);
  // Read again as the types are, which they are on every change of one.
  useEffect(() => void hierarchyOf(project).then(setTree, () => setTree(null)), [project, read]);
  if (!tree || tree.kinds.length === 0) return null;
  const ruled = tree.kinds.filter((kind) => kind.titles.length > 0);
  return (
    <div class="card-tree" aria-label="Hierarchy">
      <div class="layout-heading" role="heading" aria-level={4}>
        Hierarchy
      </div>
      <p class="faint card-tree-says">
        {ruled.length === 0 ? 'Any card may be part of any other. Say what each type may be part of in its form, or take this:' : ruled.map((kind) => `${kind.title} is part of only ${either(kind.titles)}`).join('. ') + '.'}
      </p>
      <div class="row card-tree-acts">
        {tree.presets
          .filter((preset) => !preset.chosen)
          .map((preset) => (
            <button key={preset.name} type="button" class="type-preset" data-preset={preset.name} onClick={() => void doing(() => hierarchyChosen(project, preset.name))}>
              {preset.title}
            </button>
          ))}
        {ruled.length > 0 && (
          <button type="button" class="ghost" data-preset="none" title="Every type may be part of anything again" onClick={() => void doing(() => hierarchyChosen(project, 'none'))}>
            No hierarchy
          </button>
        )}
      </div>
    </div>
  );
}
