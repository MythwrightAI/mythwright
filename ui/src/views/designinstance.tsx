// What the inspector shows of an instance (`docs/working/design.md`,
// *Components and instances*): its component, the variant picked and each
// variant property and prop, each marked where the instance sets it and
// with a Reset; every override of a node inside it, those whose node is
// gone from the component marked unused and kept until reset; and Detach,
// Go to main component and Reset all. Beside it, which slot a node given
// to an instance goes in. Every change is an edit of the frame's file
// (`designinstance.ts`), saved and undone with the rest.

import { resolve, slotsIn, withOverride, withPropAt } from '../designinstance.ts';
import type { Written } from '../designedit.ts';
import { withNode } from '../designedit.ts';
import type { Library } from '../designrender.ts';
import type { Prop } from '../designtree.ts';
import type { Json } from '../designvalues.ts';
import { isMapping } from '../designvalues.ts';
import type { Editor } from './designedit.tsx';
import { kindSign } from './signs.tsx';

type Raw = Record<string, Json>;

/** A field's mark that the instance sets it, with what puts it back as its component has it. */
export function Overridden({ label, onReset, writes }: { label: string; onReset: () => void; writes: boolean }) {
  return (
    <span class="inspect-over">
      <span class="inspect-over-mark">Overridden</span>
      {writes && (
        <button type="button" class="link" aria-label={`Reset ${label}`} onClick={onReset}>
          Reset
        </button>
      )}
    </span>
  );
}

/** One prop of a component as an instance gives it: what it may be, marked where the instance sets it. */
function PropRow({ prop, value, set, writes }: { prop: Prop; value: Json | undefined; set: (value: Json | null) => void; writes: boolean }) {
  const shown = value ?? prop.default;
  let input;
  if (prop.type === 'choice')
    input = (
      <select aria-label={prop.name} value={String(shown)} disabled={!writes} onChange={(event) => set(event.currentTarget.value)}>
        {prop.of.map((one) => (
          <option key={one} value={one}>
            {one}
          </option>
        ))}
      </select>
    );
  else if (prop.type === 'flag') input = <input type="checkbox" aria-label={prop.name} checked={shown === true} disabled={!writes} onChange={(event) => set(event.currentTarget.checked)} />;
  else
    input = (
      <input
        key={String(shown)}
        aria-label={prop.name}
        defaultValue={String(shown ?? '')}
        readOnly={!writes}
        onInput={(event) => set(prop.type === 'number' ? Number(event.currentTarget.value) : event.currentTarget.value)}
        onKeyDown={(event) => event.stopPropagation()}
      />
    );
  return (
    <div class="inspect-field" data-prop={prop.name} data-overridden={value !== undefined ? 'true' : undefined}>
      <label>
        <span class="inspect-label">{prop.name}</span>
        {input}
      </label>
      {value !== undefined && <Overridden label={prop.name} writes={writes} onReset={() => set(null)} />}
    </div>
  );
}

export interface InstanceProps {
  editor: Editor;
  screen: string;
  /** What the instance is selected as: its own id, or its instance's and its path inside. */
  id: string;
  /** The instance as it is drawn: of the frame, or one inside another. */
  node: Raw;
  library: Library;
  writes: boolean;
  /** Where its props are written: its own, or an override of the instance it is inside. */
  owned: boolean;
}

/** An instance's component, variant, props and overrides, and what can be done to it. */
export function InstancePanel({ editor, screen, id, node, library, writes, owned }: InstanceProps) {
  const props = isMapping(node.props) ? node.props : {};
  const name = String(props.component ?? '');
  const component = library.components.get(name);
  if (!component) return <p class="inspect-warn">There is no component called {name} in the library.</p>;
  const given = isMapping(props.props) ? props.props : {};
  const apply = (change: (was: Written) => Written) => editor.apply(screen, change, [id]);
  /** One of its props set, or given back to its variant's (null). */
  const set = (prop: string, value: Json | null) =>
    apply((was) => {
      if (!owned) return withOverride(was, id, (one) => {
        const now = { ...(isMapping(one.props) ? one.props : {}) };
        if (value === null) delete now[prop];
        else now[prop] = value;
        return { ...one, props: now };
      });
      const now = { ...given };
      if (value === null) delete now[prop];
      else now[prop] = value;
      return withPropAt(was, id, 'props', Object.keys(now).length ? now : null);
    });
  const variant = typeof props.variant === 'string' ? props.variant : '';
  const pick = (to: string) =>
    apply((was) => {
      // A variant picked is what its variant properties are: what the instance set of those is given back to it; its words stay its own.
      const set_ = component.variants.find((one) => one.name === to)?.props ?? {};
      const kind = (key: string) => component.props.find((prop) => prop.name === key)?.type;
      const kept = Object.fromEntries(Object.entries(given).filter(([key]) => !(key in set_ && (kind(key) === 'choice' || kind(key) === 'flag'))));
      if (!owned)
        return withOverride(was, id, (one) => {
          const { variant: _was, ...rest } = one;
          return { ...rest, ...(to ? { variant: to } : {}), props: kept };
        });
      return withPropAt(withPropAt(was, id, 'variant', to || null), id, 'props', Object.keys(kept).length ? kept : null);
    });
  const variantProps = component.props.filter((prop) => prop.type === 'choice' || prop.type === 'flag');
  const others = component.props.filter((prop) => prop.type !== 'choice' && prop.type !== 'flag');
  const overrides = owned && isMapping(props.overrides) ? props.overrides : {};
  const drawn = owned ? resolve(node, library.components) : null;
  const unused = new Set(drawn?.unused ?? []);
  return (
    <div class="inspect-part inspect-instance" data-instance-of={name}>
      <h4>
        {kindSign('diamond', 12)} {component.title ?? name}
        {writes && owned && (
          <span class="inspect-acts">
            <button type="button" class="link" title="Go to the main component (Alt+G)" onClick={() => editor.act('design.go-to-main', false)}>
              Go to main component
            </button>
            <button type="button" class="link" title="Detach the instance into plain nodes (Ctrl+Alt+B)" onClick={() => editor.act('design.detach', false)}>
              Detach
            </button>
          </span>
        )}
      </h4>
      {component.variants.length > 0 && (
        <div class="inspect-field" data-prop="variant" data-overridden={variant ? 'true' : undefined}>
          <label>
            <span class="inspect-label">Variant</span>
            <select aria-label="Variant" value={variant} disabled={!writes} onChange={(event) => pick(event.currentTarget.value)}>
              <option value="">—</option>
              {component.variants.map((one) => (
                <option key={one.name} value={one.name}>
                  {one.name}
                </option>
              ))}
            </select>
          </label>
        </div>
      )}
      {variantProps.map((prop) => (
        <PropRow key={prop.name} prop={prop} value={given[prop.name]} set={(value) => set(prop.name, value)} writes={writes} />
      ))}
      {others.length > 0 && <h5 class="inspect-sub">Properties</h5>}
      {others.map((prop) => (
        <PropRow key={prop.name} prop={prop} value={given[prop.name]} set={(value) => set(prop.name, value)} writes={writes} />
      ))}
      {Object.keys(overrides).length > 0 && (
        <>
          <h5 class="inspect-sub">Overrides</h5>
          <ul class="inspect-overrides">
            {Object.keys(overrides)
              .sort()
              .map((path) => (
                <li key={path} data-override={path} data-unused={unused.has(path) ? 'true' : undefined}>
                  <code>{path}</code> {Object.keys(isMapping(overrides[path]) ? overrides[path] : {}).join(', ')}
                  {unused.has(path) && <span class="inspect-unused"> unused: no node of {name} is at this path now</span>}
                  {writes && (
                    <button type="button" class="link" aria-label={`Reset the override of ${path}`} onClick={() => apply((was) => withOverride(was, `${id}/${path}`, () => ({})))}>
                      Reset
                    </button>
                  )}
                </li>
              ))}
          </ul>
        </>
      )}
      {drawn && drawn.unplaced.length > 0 && <p class="inspect-warn">Given to no slot of {name}: {drawn.unplaced.join(', ')}. Say which slot each goes in.</p>}
      {writes && owned && (Object.keys(overrides).length > 0 || Object.keys(given).length > 0) && (
        <button type="button" class="inspect-reset-all" title="Reset every override (Alt+R)" onClick={() => editor.act('design.reset-overrides', false)}>
          Reset all
        </button>
      )}
    </div>
  );
}

/** Which slot of its instance's component a node given to it goes in: the first where it says none. */
export function SlotField({ editor, screen, id, node, parent, library, writes }: { editor: Editor; screen: string; id: string; node: Raw; parent: Raw; library: Library; writes: boolean }) {
  const name = String((isMapping(parent.props) ? parent.props.component : '') ?? '');
  const component = library.components.get(name);
  const slots = component ? slotsIn(component.root) : [];
  if (!slots.length) return <p class="inspect-warn">{name} has no slot: what is given to it is not drawn.</p>;
  const said = typeof node.slot === 'string' ? node.slot : '';
  const set = (to: string) =>
    editor.apply(
      screen,
      (was) =>
        withNode(was, id, (one) => {
          const { slot: _was, ...rest } = one;
          return to ? { ...rest, slot: to } : rest;
        }),
      [id],
    );
  return (
    <div class="inspect-field" data-prop="slot">
      <label>
        <span class="inspect-label">Slot</span>
        <select aria-label="Slot" value={said} disabled={!writes} onChange={(event) => set(event.currentTarget.value)}>
          <option value="">{`${slots[0]} (the first)`}</option>
          {slots.map((one) => (
            <option key={one} value={one}>
              {one}
            </option>
          ))}
        </select>
      </label>
      {said && !slots.includes(said) && <p class="inspect-warn">{name} has no slot called {said}: it is not drawn.</p>}
    </div>
  );
}
