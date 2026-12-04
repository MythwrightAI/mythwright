// An environment's Builder, in its drawer's Source and builder part
// (`envrun.tsx`): a picker of the project's blueprints that take a branch,
// each by its name and what it says it does, and New…, which opens a small
// builder under it: a shape chosen (a command, a service on a port, a
// static site, a container image), its few fields, a name, and Make it,
// which has the daemon write it as a blueprint of the project's own, load
// it as any is loaded, and say it is this environment's builder. What is
// worked out is `envbuilders.ts`.
//
// The builders are read as the drawer opens, and again as a blueprint is
// loaded, made current or taken away anywhere: nothing polls.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { type Builders, type Chosen, type Shape, builderSaid, draftOf, formRefused, nameFor, nameRefused } from '../envbuilders.ts';
import { coalesce } from '../events.ts';
import { toast } from '../store.ts';
import { useEvents, useFocus } from '../ui.tsx';
import { classes } from '../util.ts';

/** Where a project's builders are asked for. */
const buildersOf = (project: string) => `/projects/${encodeURIComponent(project)}/builders`;

/** The project's builders and the shapes New offers: read once, and again as a blueprint is loaded or taken away. */
export function useBuilders(project: string): [Builders | null, () => void] {
  const [read, setRead] = useState<Builders | null>(null);
  const asked = useRef(0);
  const again = useMemo(() => {
    const now = () => {
      const mine = (asked.current += 1);
      void call<Builders>('GET', buildersOf(project)).then(
        (got) => mine === asked.current && setRead(got),
        () => mine === asked.current && setRead({ builders: [], shapes: [] }),
      );
    };
    return { now, soon: coalesce(now, 150) };
  }, [project]);
  useEffect(() => again.now(), [again]);
  useEvents(['blueprint.loaded', 'blueprint.current', 'blueprint.removed'], () => again.soon(), [again], again.soon);
  return [read, again.now];
}

/** The picker: the builders there are, the one chosen first, one said and missing kept as a line that says so. */
export function BuilderPick({ builders, chosen, may, onPick }: { builders: Builders | null; chosen: Chosen; may: boolean; onPick: (name: string | null) => void }) {
  const listed = builders?.builders ?? [];
  const value = chosen.kind === 'none' ? '' : chosen.kind === 'missing' ? chosen.name : chosen.builder.name;
  return (
    <select aria-label="Builder" class="envs-builder-pick" disabled={!may || !builders} value={value} onChange={(event) => onPick(event.currentTarget.value || null)}>
      <option value="">{listed.length === 0 ? 'No builder yet' : 'Choose a builder…'}</option>
      {chosen.kind === 'missing' && <option value={chosen.name}>{chosen.name} · not here</option>}
      {listed.map((one) => (
        <option key={one.name} value={one.name}>
          {builderSaid(one)}
        </option>
      ))}
    </select>
  );
}

/** New: a shape, its fields and a name; made, it is the environment's builder. */
export function NewBuilder({ project, environment, builders, onMade, onClose }: { project: string; environment: string; builders: Builders; onMade: (name: string) => void; onClose: () => void }) {
  const [shape, setShape] = useState<Shape | null>(builders.shapes[0] ?? null);
  const [said, setSaid] = useState<Record<string, string>>(() => (builders.shapes[0] ? draftOf(builders.shapes[0]) : {}));
  const [name, setName] = useState(() => (builders.shapes[0] ? nameFor(builders.shapes[0], builders.builders) : ''));
  const [named, setNamed] = useState(false);
  const [busy, setBusy] = useState(false);
  const first = useFocus<HTMLInputElement>();
  if (!shape) return null;
  const choose = (one: Shape) => {
    setShape(one);
    setSaid(draftOf(one));
    // A name nobody typed follows the shape.
    if (!named) setName(nameFor(one, builders.builders));
  };
  const wrong = formRefused(shape, said) ?? nameRefused(name, builders.builders);
  const make = async (event: Event) => {
    event.preventDefault();
    if (wrong || busy) return;
    setBusy(true);
    try {
      const fields = Object.fromEntries(shape.fields.map((field) => [field.name, (said[field.name] ?? '').trim()]));
      await call('POST', `/projects/${encodeURIComponent(project)}/builders`, { shape: shape.shape, name, fields, environment });
      toast(`${name} is made, and is how ${environment} is built.`);
      onMade(name);
    } catch (err) {
      toast(err instanceof Error ? err.message : String(err), true);
    } finally {
      setBusy(false);
    }
  };
  return (
    <form class="envs-newbuilder" aria-label="New builder" onSubmit={(event) => void make(event)} onKeyDown={(event) => event.key === 'Escape' && (event.stopPropagation(), onClose())}>
      <fieldset class="envs-shapes">
        <legend>What it does</legend>
        {builders.shapes.map((one, at) => (
          <label key={one.shape} class={classes('envs-shape', one.shape === shape.shape && 'chosen')} data-shape={one.shape}>
            <input ref={at === 0 ? first : undefined} type="radio" name={`shape-${environment}`} value={one.shape} checked={one.shape === shape.shape} onChange={() => choose(one)} />
            <span class="envs-shape-said">
              <strong>{one.title}</strong>
              <span class="faint">{one.sentence}</span>
            </span>
          </label>
        ))}
      </fieldset>
      {shape.fields.map((field) => (
        <label key={`${shape.shape}:${field.name}`} class="envs-field" data-field={field.name}>
          <span>
            {field.label}
            {!field.required && <span class="faint"> (if wanted)</span>}
          </span>
          <input
            value={said[field.name] ?? ''}
            placeholder={field.placeholder}
            inputMode={field.kind === 'number' ? 'numeric' : undefined}
            spellcheck={false}
            autocomplete="off"
            onInput={(event) => setSaid({ ...said, [field.name]: event.currentTarget.value })}
          />
          <span class="faint">{field.sentence}</span>
        </label>
      ))}
      <label class="envs-field" data-field="name">
        <span>Name</span>
        <input
          value={name}
          spellcheck={false}
          autocomplete="off"
          onInput={(event) => {
            setNamed(true);
            setName(event.currentTarget.value);
          }}
        />
        <span class="faint">Kept as a blueprint of the resource group's own, which you can read and change.</span>
      </label>
      {wrong && <p class="faint envs-newbuilder-wrong">{wrong}</p>}
      <div class="row envs-foot">
        <button type="button" onClick={onClose}>
          Cancel
        </button>
        <button type="submit" disabled={wrong !== null || busy}>
          {busy ? 'Making…' : 'Make it'}
        </button>
      </div>
    </form>
  );
}
