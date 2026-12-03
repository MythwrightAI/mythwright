// The right of a design canvas: what can be put in (frames, texts,
// pictures, and the library's components as instances), and the inspector
// of what is selected, built from what each style property takes
// (`PROPERTIES`): layout, spacing, size, position, type, fill, border and
// effects. A field offers the tokens of its type, and what it would be
// set to is checked as the daemon checks it (`styleWrong`) before
// anything is written: refused, the field says why in its sentence. A
// colour of its own, not a token, is let through with a word that it is
// one. Each change is an edit of the screen (`designedit.tsx`), saved at
// once and undone with the rest. A node inside an instance is inspected as
// it is drawn, and what is changed of it is an override of the instance,
// each field marked where it is one and given its Reset
// (`designinstance.tsx`).

import { useRef, useState } from 'preact/hooks';
import { nodeAt } from '../designcomponents.ts';
import type { Written } from '../designedit.ts';
import { BLANKS, instanceOf, pathTo, placeOf, withName, withStyleThere } from '../designedit.ts';
import type { Breakpoint } from '../designbreakpoints.ts';
import { below, breakpointsOf, isBase, styleAt } from '../designbreakpoints.ts';
import { breakpointOfKey, fileKeyOf } from '../designscreen.ts';
import type { Style } from '../designtree.ts';
import { innerNode, innerOf, isInner, withPropAt, withStyleAt } from '../designinstance.ts';
import { resolved } from '../designlib.ts';
import type { Library } from '../designrender.ts';
import type { Tokens } from '../designtokens.ts';
import type { Takes } from '../designtree.ts';
import { PROPERTIES, styleWrong } from '../designtree.ts';
import type { Json, TokenType } from '../designvalues.ts';
import { isMapping, reference } from '../designvalues.ts';
import type { Editor } from './designedit.tsx';
import { InstancePanel, Overridden, SlotField } from './designinstance.tsx';
import { PrototypePanel } from './designprotopanel.tsx';
import type { Flow, Page } from '../designscreen.ts';
import { signs } from './signs.tsx';

/** The inspector's parts, each its title and the properties it sets, in order: two in a list side by side, as Figma has them. */
const PARTS: [string, (string | [string, string])[]][] = [
  ['Layout', ['display', 'flex-direction', 'flex-wrap', ['gap', 'grid-template-columns'], 'align-items', 'justify-content']],
  ['Spacing', [['padding', 'margin']]],
  ['Position', ['position', ['left', 'top']]],
  ['Type', ['typography', 'color', ['font-size', 'font-weight'], 'text-align']],
  ['Fill', ['background']],
  ['Border', [['border-width', 'border-radius'], 'border-style', 'border-color']],
  ['Effects', ['box-shadow', 'opacity']],
];

/** What a property's field is called beside it, in its part, and whole (what reads the page out says, and its Reset). */
const WORDS: Record<string, [string, string]> = {
  display: ['Layout', 'Layout'],
  'flex-direction': ['Direction', 'Direction'],
  'flex-wrap': ['Wrap', 'Wrap'],
  gap: ['Gap', 'Gap'],
  'grid-template-columns': ['Columns', 'Columns'],
  'align-items': ['Align', 'Align items'],
  'justify-content': ['Justify', 'Justify'],
  padding: ['Padding', 'Padding'],
  margin: ['Margin', 'Margin'],
  position: ['Position', 'Position'],
  left: ['X', 'Left'],
  top: ['Y', 'Top'],
  typography: ['Style', 'Type style'],
  color: ['Colour', 'Text colour'],
  'font-size': ['Size', 'Font size'],
  'font-weight': ['Weight', 'Font weight'],
  'text-align': ['Align', 'Text align'],
  background: ['Colour', 'Fill'],
  'border-width': ['Width', 'Border width'],
  'border-radius': ['Radius', 'Corner radius'],
  'border-style': ['Style', 'Border style'],
  'border-color': ['Colour', 'Border colour'],
  'box-shadow': ['Shadow', 'Shadow'],
  opacity: ['Opacity', 'Opacity'],
  width: ['Width', 'Width'],
  height: ['Height', 'Height'],
};
const wordsOf = (property: string): [string, string] => WORDS[property] ?? [property, property];

/**
 * Does `work` as a field's value is changed from outside it (another
 * node selected, an undo, an agent's edit), and never as it is first
 * drawn: what is typed into a field just drawn is not put back.
 */
function useChanged(work: () => void, key: string): void {
  const was = useRef(key);
  if (was.current !== key) {
    was.current = key;
    work();
  }
}

const numeric = (takes: Takes | undefined): boolean => !!takes && 'tokens' in takes && takes.tokens.some((type) => type === 'number' || type === 'dimension' || type === 'fontWeight');
const typesOf = (takes: Takes | undefined): TokenType[] => (takes && 'tokens' in takes ? takes.tokens : takes && 'typography' in takes ? ['typography'] : []);
const listOf = (types: TokenType[]): string => `design-tokens-${types.join('-')}`;

interface FieldProps {
  editor: Editor;
  screen: string;
  id: string;
  property: string;
  value: Json | undefined;
  tokens: Tokens | null;
  writes: boolean;
  /** Whether it is an override of the instance the node is inside, or said at the breakpoint edited. */
  overridden?: boolean;
  /** The breakpoint edited, where it is not the base: what is changed is said there. */
  at?: string | null;
}

/** `property` of the node `id` set (null: taken away) where it is edited: at a breakpoint, or as its own style or an override. */
const styled = (editor: Editor, screen: string, id: string, at: string | null | undefined, property: string, value: Json | null) =>
  editor.apply(screen, (was) => (at ? withStyleThere(was, id, at, property, value) : withStyleAt(was, id, property, value)), [id]);

/** One style property's field: words to choose from, or a value with the tokens of its type offered. */
function StyleField({ editor, screen, id, property, value, tokens, writes, overridden, at }: FieldProps) {
  const takes = PROPERTIES[property];
  // An opacity is shown and typed as a percentage, and written as the number from 0 to 1 it is.
  const percent = property === 'opacity';
  const shown = value === undefined || value === null ? '' : percent && typeof value === 'number' ? String(Math.round(value * 1000) / 10) : String(value);
  const [text, setText] = useState(shown);
  const [wrong, setWrong] = useState<string | null>(null);
  useChanged(() => {
    setText(shown);
    setWrong(null);
  }, `${id}\u0000${shown}`);
  const commit = (said: string) => {
    const trimmed = said.trim();
    // As it is: nothing to write, and what was said of what was tried stands.
    if (trimmed === shown.trim()) return;
    const number = /^-?[0-9]+(\.[0-9]+)?%?$/.test(trimmed) ? Number(trimmed.replace('%', '')) : null;
    const next: Json | null = trimmed === '' ? null : percent && number !== null ? number / 100 : numeric(takes) && number !== null ? number : trimmed;
    if (next !== null) {
      const why = styleWrong(id, property, next, { props: [], tokens });
      if (why) return setWrong(why);
    }
    setWrong(null);
    styled(editor, screen, id, at, property, next);
  };
  const [word, label] = wordsOf(property);
  const colour = takes && 'tokens' in takes && takes.tokens.includes('color');
  const literal = colour && shown !== '' && !shown.includes('{') && shown !== 'transparent';
  let input;
  if (takes && 'words' in takes) {
    input = (
      <select aria-label={label} value={shown} disabled={!writes} onChange={(event) => commit(event.currentTarget.value)}>
        <option value="">—</option>
        {takes.words.map((word) => (
          <option key={word} value={word}>
            {word}
          </option>
        ))}
      </select>
    );
  } else if (takes && 'typography' in takes) {
    const names = [...(tokens?.tokens.values() ?? [])].filter((token) => token.type === 'typography').map((token) => `{${token.path}}`);
    input = (
      <select aria-label={label} value={shown} disabled={!writes} onChange={(event) => commit(event.currentTarget.value)}>
        <option value="">—</option>
        {names.map((name) => (
          <option key={name} value={name}>
            {name.slice(1, -1)}
          </option>
        ))}
      </select>
    );
  } else {
    input = (
      <input
        aria-label={label}
        value={text}
        list={typesOf(takes).length ? listOf(typesOf(takes)) : undefined}
        readOnly={!writes}
        spellcheck={false}
        onInput={(event) => setText(event.currentTarget.value)}
        onChange={(event) => commit(event.currentTarget.value)}
        onKeyDown={(event) => {
          event.stopPropagation();
          if (event.key === 'Enter') commit(event.currentTarget.value);
          if (event.key === 'Escape') setText(shown);
        }}
      />
    );
  }
  return (
    <div class="inspect-field" data-property={property} data-overridden={overridden ? 'true' : undefined}>
      <label>
        <span class="inspect-label">{word}</span>
        <span class={`inspect-control${colour ? ' inspect-coloured' : ''}${percent ? ' inspect-percent' : ''}`}>
          {colour && <span class="inspect-swatch" style={{ background: String((reference(shown) && tokens ? resolved(tokens, reference(shown)!, 'light') : shown) ?? '') }} />}
          {input}
        </span>
      </label>
      {wrong && (
        <p class="inspect-wrong" role="alert">
          {wrong}
        </p>
      )}
      {!wrong && literal && <p class="inspect-warn">A colour of its own, not a token: a token keeps it the same wherever it is used.</p>}
      {overridden && <Overridden label={label} writes={writes} onReset={() => styled(editor, screen, id, at, property, null)} />}
    </div>
  );
}

/** Width or height: as wide as what is in it, as wide as its parent, or so many pixels. */
function SizeField({ editor, screen, id, property, value, writes, overridden, at }: Omit<FieldProps, 'tokens'>) {
  const said = value === undefined || value === null ? '' : String(value);
  const mode = said === '' ? 'hug' : said === '100%' ? 'fill' : 'fixed';
  const [text, setText] = useState(said);
  useChanged(() => setText(said), `${id}\u0000${said}`);
  const set = (next: Json | null) => styled(editor, screen, id, at, property, next);
  return (
    <div class="inspect-field inspect-size" data-property={property} data-overridden={overridden ? 'true' : undefined}>
      <label>
        <span class="inspect-label">{wordsOf(property)[0]}</span>
        <select aria-label={`${wordsOf(property)[1]}, how`} value={mode} disabled={!writes} onChange={(event) => set(event.currentTarget.value === 'hug' ? null : event.currentTarget.value === 'fill' ? '100%' : '120px')}>
          <option value="hug">Hug</option>
          <option value="fill">Fill</option>
          <option value="fixed">Fixed</option>
        </select>
        {mode === 'fixed' && (
          <input
            aria-label={wordsOf(property)[1]}
            value={text}
            readOnly={!writes}
            onInput={(event) => setText(event.currentTarget.value)}
            onChange={(event) => set(/^[0-9]+(\.[0-9]+)?$/.test(event.currentTarget.value.trim()) ? `${event.currentTarget.value.trim()}px` : event.currentTarget.value.trim() || null)}
            onKeyDown={(event) => event.stopPropagation()}
          />
        )}
      </label>
      {overridden && <Overridden label={wordsOf(property)[1]} writes={writes} onReset={() => set(null)} />}
    </div>
  );
}

/** A prop of the node: its text, a picture's address, an instance's props. */
function PropField({ editor, screen, id, prop, value, writes, label, overridden }: { editor: Editor; screen: string; id: string; prop: string; value: string; writes: boolean; label: string; overridden?: boolean }) {
  const [text, setText] = useState(value);
  useChanged(() => setText(value), `${id}\u0000${value}`);
  return (
    <div class="inspect-field" data-prop={prop} data-overridden={overridden ? 'true' : undefined}>
      <label>
        <span class="inspect-label">{label}</span>
        <input aria-label={label} value={text} readOnly={!writes} onInput={(event) => setText(event.currentTarget.value)} onChange={(event) => { const said = event.currentTarget.value; editor.apply(screen, (was) => (prop === 'name' ? withName(was, id, said) : withPropAt(was, id, prop, said)), [id]); }} onKeyDown={(event) => event.stopPropagation()} />
      </label>
      {overridden && <Overridden label={label} writes={writes} onReset={() => editor.apply(screen, (was) => withPropAt(was, id, prop, null), [id])} />}
    </div>
  );
}

export interface SideProps {
  editor: Editor;
  texts: Record<string, string>;
  library: Library;
  writes: boolean;
  /** Which tab is shown: what a node looks like, or what it does as the design is played. */
  mode: 'design' | 'prototype';
  onMode: (mode: 'design' | 'prototype') => void;
  page: Page | null;
  onFlows: (flows: Flow[]) => void;
  onPlay: (flow: string) => void;
}

/** What can be put in, and the inspector of what is selected. */
export function CanvasSide({ editor, texts, library, writes, mode, onMode, page, onFlows, onPlay }: SideProps) {
  const chosen = editor.selection.value;
  const refused = editor.refused.value;
  let screen: Written | null = null;
  try {
    screen = chosen ? (JSON.parse(texts[chosen.screen] ?? '') as Written) : null;
  } catch {
    screen = null;
  }
  const id = chosen?.nodes.length === 1 ? chosen.nodes[0]! : null;
  const node = screen && id ? nodeAt(screen, id, library.components) : null;
  // The breakpoint edited: a screen's frame at a breakpoint edits what it says there; its own frame, and the widest, the style itself.
  const breakpoints = breakpointsOf(library.tokens);
  const editing = chosen && breakpoints.length ? (breakpointOfKey(chosen.screen) ?? breakpoints.at(-1)!.name) : null;
  const there = id && !isInner(id) && !isBase(breakpoints, editing) ? editing : null;
  const atAll = (isMapping(node?.at) ? node.at : {}) as Record<string, Style>;
  const atHere = there && isMapping(atAll[there]) ? atAll[there]! : {};
  const style = isMapping(node?.style) ? (styleAt(node.style as Style, atAll, breakpoints, there) as Record<string, Json>) : {};
  const props = isMapping(node?.props) ? node.props : {};
  // Inside an instance: what of it is overridden, and the instance it is inside.
  const inner = screen && id && isInner(id) ? innerNode(screen, id, library.components) : null;
  const over = inner?.override ?? {};
  const overStyle = isMapping(over.style) ? over.style : {};
  const owner = id && isInner(id) && screen ? pathTo(screen.root, innerOf(id).owner)?.at(-1) : null;
  const parent = screen && id && !isInner(id) ? pathTo(screen.root, placeOf(screen, id)?.parent ?? '')?.at(-1) : null;
  const tokens = library.tokens;
  const types: TokenType[][] = [['color'], ['dimension'], ['fontFamily'], ['fontWeight'], ['shadow'], ['number', 'dimension'], ['number']];
  return (
    <aside class="canvas-side" aria-label="Insert and inspect">
      {types.map((list) => (
        <datalist key={listOf(list)} id={listOf(list)}>
          {[...(tokens?.tokens.values() ?? [])].filter((token) => list.includes(token.type)).map((token) => (
            <option key={token.path} value={`{${token.path}}`} />
          ))}
        </datalist>
      ))}
      <div class="design-switch canvas-side-tabs" role="tablist" aria-label="Inspect">
        {(['design', 'prototype'] as const).map((one) => (
          <button key={one} type="button" role="tab" aria-selected={mode === one} title={one === 'prototype' ? 'Show the prototype (Alt+P)' : undefined} onClick={() => onMode(one)}>
            {one === 'design' ? 'Design' : 'Prototype'}
          </button>
        ))}
      </div>
      {mode === 'prototype' && <PrototypePanel editor={editor} texts={texts} library={library} writes={writes} page={page} onFlows={onFlows} onPlay={onPlay} />}
      {mode === 'design' && writes && (
        <section class="canvas-insert" aria-label="Insert">
          <h3>Insert</h3>
          <div class="canvas-insert-list">
            <button type="button" title="Put in a frame (Alt+F)" onClick={() => editor.insert(BLANKS.frame)}>
              <span class="canvas-insert-mark" aria-hidden="true">{signs.frame()}</span>
              <span class="canvas-insert-name">Frame</span>
            </button>
            <button type="button" title="Put in a text (Alt+T)" onClick={() => editor.insert(BLANKS.text)}>
              <span class="canvas-insert-mark" aria-hidden="true">T</span>
              <span class="canvas-insert-name">Text</span>
            </button>
            <button type="button" title="Put in an image (Alt+I)" onClick={() => editor.insert(BLANKS.image)}>
              <span class="canvas-insert-mark" aria-hidden="true">▨</span>
              <span class="canvas-insert-name">Image</span>
            </button>
            {[...library.components.values()].map((component) => (
              <button key={component.name} type="button" data-insert-component={component.name} title={`Put in a ${component.title ?? component.name}`} onClick={() => editor.insert(instanceOf(component.name, component.title ?? component.name))}>
                <span class="canvas-insert-mark" aria-hidden="true">◇</span>
                <span class="canvas-insert-name">{component.title ?? component.name}</span>
              </button>
            ))}
          </div>
        </section>
      )}
      {mode === 'design' && <section class="canvas-inspector" aria-label="Inspector">
        <h3>{node ? (typeof node.name === 'string' ? node.name : String(node.id)) : chosen ? `${chosen.nodes.length} selected` : 'Nothing selected'}</h3>
        {refused && (
          <p class="inspect-wrong" role="alert">
            {refused}
          </p>
        )}
        {!node && !chosen && <p class="muted">Select a node on a frame to see and change it here. Enter goes inside it, Shift+Enter to its parent.</p>}
        {node && chosen && id && (
          <>
            {!inner && <PropField editor={editor} screen={chosen.screen} id={id} prop="name" value={typeof node.name === 'string' ? node.name : ''} writes={writes} label="Name" key={`name-${id}`} />}
            <p class="faint inspect-kind">
              {String(node.kind)} · {id}
            </p>
            {editing !== null && <BreakpointSaid breakpoints={breakpoints} editing={editing} there={there} inner={!!inner} frame={fileKeyOf(chosen.screen)} />}
            {inner && (
              <p class="inspect-inside">
                Inside {typeof owner?.name === 'string' ? owner.name : innerOf(id).owner}, an instance of {inner.component}: what is changed here is its override.
              </p>
            )}
            {parent?.kind === 'instance' && <SlotField editor={editor} screen={chosen.screen} id={id} node={node} parent={parent} library={library} writes={writes} />}
            {node.kind === 'text' && <PropField editor={editor} screen={chosen.screen} id={id} prop="text" value={typeof props.text === 'string' ? props.text : ''} writes={writes} label="Text" overridden={'text' in over} />}
            {node.kind === 'image' && <PropField editor={editor} screen={chosen.screen} id={id} prop="src" value={typeof props.src === 'string' ? props.src : ''} writes={writes} label="Picture" overridden={'src' in over} />}
            {node.kind === 'instance' && <InstancePanel editor={editor} screen={chosen.screen} id={id} node={node} library={library} writes={writes} owned={!inner} />}
            <div class="inspect-part">
              <h4>Size</h4>
              {['width', 'height'].map((property) => (
                <SizeField key={property} editor={editor} screen={chosen.screen} id={id} property={property} value={style[property]} writes={writes} overridden={property in overStyle || property in atHere} at={there} />
              ))}
            </div>
            {PARTS.filter(([title]) => title !== 'Layout' || node.kind === 'frame' || node.kind === 'slot').map(([title, list]) => (
              <div class="inspect-part" key={title}>
                <h4>{title}</h4>
                {list
                  .filter((one) => title !== 'Position' || one === 'position' || style.position === 'absolute' || style.position === 'relative')
                  .map((one) => {
                    const field = (property: string) => (
                      <StyleField key={property} editor={editor} screen={chosen.screen} id={id} property={property} value={style[property]} tokens={tokens} writes={writes} overridden={property in overStyle || property in atHere} at={there} />
                    );
                    return typeof one === 'string' ? (
                      field(one)
                    ) : (
                      <div key={one.join()} class="inspect-pair">
                        {one.map(field)}
                      </div>
                    );
                  })}
              </div>
            ))}
          </>
        )}
      </section>}
    </aside>
  );
}

/** Which breakpoint is edited, and what a change there reaches. */
function BreakpointSaid({ breakpoints, editing, there, inner, frame }: { breakpoints: Breakpoint[]; editing: string; there: string | null; inner: boolean; frame: string }) {
  const upTo = there ? below(breakpoints, there) : null;
  return (
    <p class="inspect-breakpoint" data-breakpoint={editing} data-base={there ? undefined : 'true'}>
      Editing <strong>{editing}</strong>
      {there
        ? `: what is changed here is said at ${editing}, under ${upTo ?? 0} pixels wide, and narrower unless they say otherwise. Fields marked are ${editing}'s own.`
        : inner
          ? ': an override inside an instance is for every width.'
          : `: the style of ${frame} itself, at every width a narrower breakpoint says nothing of.`}
    </p>
  );
}
