// A field of a row read and never written: what a row's form shows of a
// row of a table people do not write (`byhand.ts`), whose rows are what
// happened. Its name, and its value as words: a choice as its chip, a
// row or a page it names as a link to it, an address as a link, a long
// text as text, a file's path with the way to open it. Nothing to write
// in, no toolbar, no box drawn as if it could be changed.

import { heading, said } from '../table.ts';
import type { Field, Named } from '../table.ts';
import { opensFile } from '../machinefile.ts';
import { readAs } from '../readfield.ts';
import { OpenFile } from './machinefile.tsx';
import { RelationLinks } from './relation.tsx';
import { Shown } from './table.tsx';
import type { Person } from './table.tsx';

/** One field of a row, read. */
export function ReadField({ project, field, value, people, others }: { project?: string; field: Field; value: unknown; people: Person[]; others?: Named }) {
  const name = heading(field);
  const as = readAs(field, value);
  const words = said(value);
  const read =
    as === 'empty' ? (
      <span class="faint">Empty</span>
    ) : as === 'flag' ? (
      <>{value === true ? 'Yes' : 'No'}</>
    ) : as === 'address' ? (
      <a href={words.trim()} target="_blank" rel="noopener noreferrer">
        {words.trim()}
      </a>
    ) : as === 'long' ? (
      <span class="field-read-long">{words}</span>
    ) : (field.kind === 'record' || field.kind === 'records') && project && others ? (
      // What it names, each opened at its Details by a press, the arrow beside each (card 1096).
      <RelationLinks project={project} field={field} value={value} others={others} />
    ) : opensFile(field) ? (
      <span class="field-read-file">
        {words}
        <OpenFile class="field-open-file" link path={words} project={project} label={name} />
      </span>
    ) : (
      <Shown field={field} value={value} people={people} others={others} />
    );
  return (
    <div class="field-read" data-field={field.name} role="group" aria-label={name}>
      <span class="field-read-name" title={name}>
        {name}
      </span>
      <span class="field-read-value">{read}</span>
    </div>
  );
}
