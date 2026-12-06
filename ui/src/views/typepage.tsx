// A resource type's own page (card 865, G4), at its address as a resource (`/resource/type:<name>`): what it is, its
// version and what keeps its tables, the fields and views it declares and its buttons, and Use in a project,
// which shows what it comes to first (`typeused.tsx`). Followed as the types are (`typeskept.ts`).

import { useState } from 'preact/hooks';
import { collections, openTab, projects } from '../store.ts';
import { typesKept, typesOnce } from '../typeskept.ts';
import { fieldsOf, typeOf } from '../typesof.ts';
import type { Typed } from '../typesof.ts';
import { Empty } from '../ui.tsx';
import { kindSign } from './signs.tsx';
import { mayUse, useTypeIn } from './typeused.tsx';

export function TypePage({ name }: { name: string }) {
  const kept = typesOnce();
  const one = (typesKept.value ?? kept ?? []).find((type) => type.name === name);
  const [group, setGroup] = useState('');
  if (kept === null) return <Empty title="Reading the types…" />;
  if (!one) return <Empty title={`There is no type ${name}`}>It may have been taken away. A type is saved from a table's settings, Save as type.</Empty>;
  // The tables of it the client has read: those of the groups it has open.
  const used = Object.values(collections.value)
    .flat()
    .filter((table) => typeOf(table.owner) === name);
  const fields = fieldsOf(one);
  return (
    <div class="page type-page">
      <div class="view-head">
        <span aria-hidden="true">{kindSign('type', 16)}</span>
        <h1 class="truncate">{one.name}</h1>
        <span class="faint">Type · version {one.version}</span>
      </div>
      <div class="stack" style="padding:16px 20px">
        {one.says && <p>{one.says}</p>}
        <p class="faint">{one.blueprint ? `Its tables are kept by ${one.blueprint}, run as whoever used or last updated the type in their project.` : 'Nothing keeps its tables: people write their rows.'}</p>
        <h2>Properties</h2>
        <ul class="type-fields">
          {fields.map((field) => (
            <li key={field.name}>
              <strong>{field.name}</strong> <span class="faint">{field.kind}{field.required ? ', needed' : ''}</span>
            </li>
          ))}
        </ul>
        {Object.keys(one.actions ?? {}).length > 0 && (
          <>
            <h2>Buttons</h2>
            <p class="faint">{Object.keys(one.actions ?? {}).join(', ')}</p>
          </>
        )}
        {Object.keys(one.views ?? {}).length > 0 && (
          <>
            <h2>Views</h2>
            <p class="faint">{Object.keys(one.views ?? {}).join(', ')}</p>
          </>
        )}
        {used.length > 0 && (
          <>
            <h2>Its tables</h2>
            <ul class="type-tables">
              {used.map((table) => (
                <li key={table.project}>
                  <button type="button" class="ghost" onClick={() => openTab({ kind: 'table', project: table.project, name: table.name })}>
                    {projects.value.find((project) => project.id === table.project)?.name ?? table.project}
                  </button>{' '}
                  <span class="faint">version {(table as Typed).type_version ?? '?'}</span>
                </li>
              ))}
            </ul>
          </>
        )}
        {mayUse(one) && (
          <form
            class="row type-use"
            onSubmit={(event) => {
              event.preventDefault();
              if (group) useTypeIn(group, name);
            }}
          >
            <select aria-label="Project" value={group} onChange={(event) => setGroup(event.currentTarget.value)}>
              <option value="">Choose a project</option>
              {projects.value.map((project) => (
                <option key={project.id} value={project.id}>
                  {project.name}
                </option>
              ))}
            </select>
            <button type="submit" disabled={group === ''}>
              Use in it…
            </button>
          </form>
        )}
      </div>
    </div>
  );
}
