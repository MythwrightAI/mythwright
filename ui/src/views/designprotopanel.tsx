// The inspector's Prototype tab (D5): what the selected node does as the
// design is played, each interaction a row of fields (its trigger, what it
// does and to what, its transition), added, changed and removed there; and
// the flows of the page, each a name and the screen it starts at, played
// from here. A node inside an instance is given its interactions as an
// override of it. Each change is an edit of the screen's file through the
// editor's `apply`, checked as the daemon checks it (a screen gone to that
// the project has not is refused in its sentence), saved and undone with
// the rest; a flow is the canvas's file changed.

import { useRef, useState } from 'preact/hooks';
import type { Written } from '../designedit.ts';
import { idsIn } from '../designedit.ts';
import { changed, interactionsAt, withInteractions } from '../designinteract.ts';
import type { Interaction, Transition } from '../designprototype.ts';
import { ACTIONS, DIRECTIONS, EASINGS, KEYS, MOVING, POSITIONS, TRANSITIONS, TRIGGERS } from '../designprototype.ts';
import type { Library } from '../designrender.ts';
import type { Flow, Page } from '../designscreen.ts';
import { componentOfKey } from '../designscreen.ts';
import type { Json } from '../designvalues.ts';
import { isMapping } from '../designvalues.ts';
import type { Editor } from './designedit.tsx';

const TRIGGER_SAID: Record<string, string> = { tap: 'On tap', hover: 'While hovering', press: 'While pressing', after: 'After a delay', key: 'On a key' };
const ACTION_SAID: Record<string, string> = { navigate: 'Navigate to', overlay: 'Open overlay', close: 'Close overlay', back: 'Back', scroll: 'Scroll to', swap: 'Change to', link: 'Open link' };
const TRANSITION_SAID: Record<string, string> = { instant: 'Instant', dissolve: 'Dissolve', 'move-in': 'Move in', 'move-out': 'Move out', push: 'Push', 'slide-in': 'Slide in', 'slide-out': 'Slide out', smart: 'Smart animate' };

/** A field written in and kept as it is let go (Enter, or leaving it). */
function Typed({ label, value, list, writes, onSet }: { label: string; value: string; list?: string; writes: boolean; onSet: (value: string) => void }) {
  const [text, setText] = useState(value);
  // What is shown follows the file as it changes from elsewhere (an undo, an agent), never what is being typed.
  const was = useRef(value);
  if (was.current !== value) {
    was.current = value;
    if (text !== value) setText(value);
  }
  return (
    <input
      aria-label={label}
      value={text}
      list={list}
      readOnly={!writes}
      spellcheck={false}
      onInput={(event) => setText(event.currentTarget.value)}
      onChange={(event) => event.currentTarget.value !== value && onSet(event.currentTarget.value)}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (event.key === 'Enter' && event.currentTarget.value !== value) onSet(event.currentTarget.value);
        if (event.key === 'Escape') setText(value);
      }}
    />
  );
}

function Choose({ label, value, options, writes, said, onSet }: { label: string; value: string; options: readonly string[]; writes: boolean; said?: Record<string, string>; onSet: (value: string) => void }) {
  return (
    <select aria-label={label} value={value} disabled={!writes} onChange={(event) => onSet(event.currentTarget.value)} onKeyDown={(event) => event.stopPropagation()}>
      {options.map((one) => (
        <option key={one} value={one}>
          {said?.[one] ?? (one === '' ? '—' : one)}
        </option>
      ))}
    </select>
  );
}

const row = (label: string, field: preact.ComponentChildren) => (
  <div class="inspect-field">
    <label>
      <span class="inspect-label">{label}</span>
      {field}
    </label>
  </div>
);

/** A time as a field shows it, and what is written back: whole milliseconds as a number, a duration or a token as it is. */
const timeShown = (value: Json | undefined): string => (value === undefined || value === null ? '' : String(value));
const timeRead = (text: string): Json | undefined => (text.trim() === '' ? undefined : /^[0-9]+$/.test(text.trim()) ? Number(text.trim()) : text.trim());
const easingShown = (value: Json | undefined): string => (value === undefined ? '' : Array.isArray(value) ? JSON.stringify(value) : String(value));
const easingRead = (text: string): Json | undefined => {
  const trimmed = text.trim();
  if (trimmed === '') return undefined;
  if (trimmed.startsWith('[')) {
    try {
      return JSON.parse(trimmed) as Json;
    } catch {
      return trimmed;
    }
  }
  return trimmed;
};

export interface ProtoProps {
  editor: Editor;
  texts: Record<string, string>;
  library: Library;
  writes: boolean;
  page: Page | null;
  onFlows: (flows: Flow[]) => void;
  onPlay: (flow: string) => void;
}

/** The Prototype tab: the selected node's interactions, and the page's flows. */
export function PrototypePanel({ editor, texts, library, writes, page, onFlows, onPlay }: ProtoProps) {
  const chosen = editor.selection.value;
  const refused = editor.refused.value;
  let screen: Written | null = null;
  try {
    screen = chosen ? (JSON.parse(texts[chosen.screen] ?? '') as Written) : null;
  } catch {
    screen = null;
  }
  const id = chosen?.nodes.length === 1 ? chosen.nodes[0]! : null;
  const list = screen && id ? interactionsAt(screen, id) : [];
  const screens = Object.keys(texts).filter((name) => componentOfKey(name) === null).sort();
  const onPage = (page?.frames ?? []).map((frame) => frame.screen).filter((name) => componentOfKey(name) === null);
  const ids = screen ? idsIn(screen.root) : [];
  const component = chosen ? componentOfKey(chosen.screen) : null;
  // What a swap may change to: the variants of the component the node is of, or is in.
  const variantsFor = (): string[] => {
    const raw = component !== null ? library.components.get(component) : null;
    if (raw) return raw.variants.map((one) => one.name);
    const top = id && screen ? (id.includes('/') ? id.split('/')[0]! : id) : null;
    const instance = top && screen ? findNode(screen.root, top) : null;
    const of = instance && isMapping(instance.props) && typeof instance.props.component === 'string' ? library.components.get(instance.props.component) : null;
    return of?.variants.map((one) => one.name) ?? [];
  };
  const variants = variantsFor();
  const tokensOf = (type: string) => [...(library.tokens?.tokens.values() ?? [])].filter((token) => token.type === type).map((token) => `{${token.path}}`);
  const set = (next: Interaction[]) => {
    if (!chosen || !id) return;
    editor.apply(chosen.screen, (was) => withInteractions(was, id, next), [id]);
  };
  const first = { screen: onPage.find((one) => one !== chosen?.screen) ?? screens[0] ?? null, node: ids[0] ?? null, variant: variants[0] ?? null };
  const change = (at: number, key: keyof Interaction, value: Json | undefined) => set(list.map((one, n) => (n === at ? changed(one, key, value, first) : one)));
  const changeTransition = (at: number, key: keyof Transition, value: Json | undefined) =>
    set(
      list.map((one, n) => {
        if (n !== at) return one;
        const next = { ...(one.transition ?? { type: 'dissolve' }), [key]: value } as Record<string, Json | undefined>;
        if (value === undefined || value === '') delete next[key];
        if (key === 'type' && !MOVING.includes(String(next.type))) delete next.direction;
        return { ...one, transition: next as unknown as Transition };
      }),
    );
  return (
    <section class="canvas-inspector canvas-prototype" aria-label="Prototype">
      <datalist id="proto-screens">
        {screens.map((name) => (
          <option key={name} value={name} />
        ))}
      </datalist>
      <datalist id="proto-nodes">
        {ids.map((one) => (
          <option key={one} value={one} />
        ))}
      </datalist>
      <datalist id="proto-durations">
        {tokensOf('duration').map((one) => (
          <option key={one} value={one} />
        ))}
      </datalist>
      <datalist id="proto-easings">
        {[...tokensOf('cubicBezier'), ...EASINGS].map((one) => (
          <option key={one} value={one} />
        ))}
      </datalist>
      <datalist id="proto-keys">
        {KEYS.map((one) => (
          <option key={one} value={one} />
        ))}
      </datalist>
      <h3>Interactions</h3>
      {refused && (
        <p class="inspect-wrong" role="alert">
          {refused}
        </p>
      )}
      {!id && <p class="muted">Select a node on a frame to say what it does as the design is played.</p>}
      {id && (
        <ol class="proto-list">
          {list.map((one, at) => (
            <li key={at} class="proto-one" data-interaction={at}>
              {row('Trigger', <Choose label="Trigger" value={one.on} options={TRIGGERS} said={TRIGGER_SAID} writes={writes} onSet={(value) => change(at, 'on', value)} />)}
              {one.on === 'after' && row('Delay', <Typed label="Delay" value={timeShown(one.delay)} list="proto-durations" writes={writes} onSet={(value) => change(at, 'delay', timeRead(value))} />)}
              {one.on === 'key' && row('Key', <Typed label="Key" value={one.key ?? ''} list="proto-keys" writes={writes} onSet={(value) => change(at, 'key', value)} />)}
              {row('Action', <Choose label="Action" value={one.do} options={ACTIONS} said={ACTION_SAID} writes={writes} onSet={(value) => change(at, 'do', value)} />)}
              {(one.do === 'navigate' || one.do === 'overlay') && row('Destination', <Typed label="Destination" value={one.to ?? ''} list="proto-screens" writes={writes} onSet={(value) => change(at, 'to', value)} />)}
              {one.do === 'scroll' && row('Node', <Typed label="Scroll to" value={one.to ?? ''} list="proto-nodes" writes={writes} onSet={(value) => change(at, 'to', value)} />)}
              {one.do === 'swap' && row('Variant', <Choose label="Variant" value={one.variant ?? ''} options={variants.includes(one.variant ?? '') ? variants : [one.variant ?? '', ...variants]} writes={writes} onSet={(value) => change(at, 'variant', value)} />)}
              {one.do === 'link' && row('Address', <Typed label="Address" value={one.url ?? ''} writes={writes} onSet={(value) => change(at, 'url', value)} />)}
              {one.do === 'overlay' && (
                <>
                  {row('Position', <Choose label="Position" value={one.position ?? 'centre'} options={POSITIONS} said={{ centre: 'Centred', anchored: 'Under the node' }} writes={writes} onSet={(value) => change(at, 'position', value)} />)}
                  {row('Backdrop', <Typed label="Backdrop" value={one.backdrop ?? ''} list="design-tokens-color" writes={writes} onSet={(value) => change(at, 'backdrop', value || undefined)} />)}
                  <div class="inspect-field">
                    <label>
                      <span class="inspect-label">Close outside</span>
                      <input type="checkbox" aria-label="Close when the backdrop is pressed" checked={one.closeOutside !== false} disabled={!writes} onChange={(event) => change(at, 'closeOutside', event.currentTarget.checked ? undefined : false)} />
                    </label>
                  </div>
                </>
              )}
              {['navigate', 'overlay', 'close', 'back'].includes(one.do) && (
                <>
                  {row('Animation', <Choose label="Animation" value={one.transition?.type ?? 'instant'} options={TRANSITIONS} said={TRANSITION_SAID} writes={writes} onSet={(value) => changeTransition(at, 'type', value)} />)}
                  {one.transition && MOVING.includes(one.transition.type) && row('Direction', <Choose label="Direction" value={one.transition.direction ?? 'left'} options={DIRECTIONS} writes={writes} onSet={(value) => changeTransition(at, 'direction', value)} />)}
                  {one.transition && one.transition.type !== 'instant' && (
                    <>
                      {row('Duration', <Typed label="Duration" value={timeShown(one.transition.duration)} list="proto-durations" writes={writes} onSet={(value) => changeTransition(at, 'duration', timeRead(value))} />)}
                      {row('Easing', <Typed label="Easing" value={easingShown(one.transition.easing)} list="proto-easings" writes={writes} onSet={(value) => changeTransition(at, 'easing', easingRead(value))} />)}
                    </>
                  )}
                </>
              )}
              {writes && (
                <button type="button" class="proto-remove" onClick={() => set(list.filter((_, n) => n !== at))}>
                  Remove interaction
                </button>
              )}
            </li>
          ))}
        </ol>
      )}
      {id && writes && (
        <button type="button" class="proto-add" title="Add an interaction to the selected node (Alt+A)" onClick={() => set([...list, changed({ on: 'tap', do: 'back' }, 'do', 'navigate', first)])}>
          + Interaction
        </button>
      )}
      <h3>Flows</h3>
      <FlowsList page={page} writes={writes} texts={texts} onFlows={onFlows} onPlay={onPlay} selected={chosen?.screen ?? null} />
    </section>
  );
}

function findNode(node: unknown, id: string): Record<string, Json> | null {
  if (!isMapping(node)) return null;
  if (node.id === id) return node;
  for (const child of Array.isArray(node.children) ? node.children : []) {
    const found = findNode(child, id);
    if (found) return found;
  }
  return null;
}

/** The page's flows: each named, starting at a screen of the page, played from here. */
function FlowsList({ page, writes, texts, onFlows, onPlay, selected }: { page: Page | null; writes: boolean; texts: Record<string, string>; onFlows: (flows: Flow[]) => void; onPlay: (flow: string) => void; selected: string | null }) {
  const flows = page?.flows ?? [];
  const onPage = (page?.frames ?? []).map((frame) => frame.screen).filter((name) => componentOfKey(name) === null);
  const titleOf = (name: string) => {
    try {
      const title = (JSON.parse(texts[name] ?? '') as { title?: unknown }).title;
      return typeof title === 'string' ? title : name;
    } catch {
      return name;
    }
  };
  const set = (at: number, flow: Flow) => onFlows(flows.map((one, n) => (n === at ? flow : one)));
  const start = selected && onPage.includes(selected) ? selected : onPage[0];
  return (
    <div class="proto-flows">
      {flows.length === 0 && <p class="muted">No flows on this page. A flow is where Play starts: a screen of the page, named.</p>}
      <ul class="proto-list">
        {flows.map((flow, at) => (
          <li key={`${at}-${flow.name}`} class="proto-flow" data-flow={flow.name}>
            {row('Name', <Typed label="Flow name" value={flow.name} writes={writes} onSet={(value) => value.trim() && set(at, { ...flow, name: value.trim() })} />)}
            {row('Starts at', <Choose label="Starts at" value={flow.start} options={onPage} said={Object.fromEntries(onPage.map((name) => [name, titleOf(name)]))} writes={writes} onSet={(value) => set(at, { ...flow, start: value })} />)}
            <div class="proto-flow-acts">
              <button type="button" class="primary" onClick={() => onPlay(flow.name)}>
                ▶ Play
              </button>
              {writes && (
                <button type="button" onClick={() => onFlows(flows.filter((_, n) => n !== at))}>
                  Remove
                </button>
              )}
            </div>
          </li>
        ))}
      </ul>
      {writes && start && (
        <button type="button" class="proto-add" title="Make the selected frame the start of a flow (Alt+S)" onClick={() => onFlows([...flows, { name: unusedFlow(flows), start }])}>
          + Flow from {titleOf(start)}
        </button>
      )}
    </div>
  );
}

/** A name for a new flow that no flow of the page has. */
export function unusedFlow(flows: readonly Flow[]): string {
  for (let n = 1; ; n += 1) if (!flows.some((one) => one.name === `Flow ${n}`)) return `Flow ${n}`;
}
