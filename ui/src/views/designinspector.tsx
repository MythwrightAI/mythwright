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

import { nodeAt } from '../designcomponents.ts';
import type { Written } from '../designedit.ts';
import { BLANKS, instanceOf, pathTo, placeOf } from '../designedit.ts';
import type { Breakpoint } from '../designbreakpoints.ts';
import { below, breakpointsOf, isBase, styleAt } from '../designbreakpoints.ts';
import { breakpointOfKey, fileKeyOf } from '../designscreen.ts';
import type { Style } from '../designtree.ts';
import { innerNode, innerOf, isInner } from '../designinstance.ts';
import type { Library } from '../designrender.ts';
import type { Json, TokenType } from '../designvalues.ts';
import { isMapping } from '../designvalues.ts';
import { BorderPart } from './designborderpart.tsx';
import type { Editor } from './designedit.tsx';
import { listOf, PropField, SizeField, StyleField } from './designfields.tsx';
import { notesOf, widerSays } from '../designauto.ts';
import { InstancePanel, SlotField } from './designinstance.tsx';
import { PrototypePanel } from './designprotopanel.tsx';
import type { Flow, Page } from '../designscreen.ts';
import { kindSign, signs } from './signs.tsx';

/** The inspector's parts, each its title and the properties it sets, in order: two in a list side by side, as Figma has them. */
const PARTS: [string, (string | [string, string])[]][] = [
  ['Layout', ['display', 'flex-direction', 'flex-wrap', ['gap', 'grid-template-columns'], 'align-items', 'justify-content']],
  ['Spacing', [['padding', 'margin']]],
  ['Position', ['position', ['left', 'top']]],
  ['Type', ['typography', 'color', ['font-size', 'font-weight'], 'text-align']],
  ['Fill', ['background']],
  // Drawn by `BorderPart`, which edits every side or one (`designborderpart.tsx`).
  ['Border', []],
  ['Effects', ['box-shadow', 'opacity']],
];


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
              <span class="canvas-insert-mark" aria-hidden="true">{kindSign('picture', 15)}</span>
              <span class="canvas-insert-name">Image</span>
            </button>
            {[...library.components.values()].map((component) => (
              <button key={component.name} type="button" data-insert-component={component.name} title={`Put in a ${component.title ?? component.name}`} onClick={() => editor.insert(instanceOf(component.name, component.title ?? component.name))}>
                <span class="canvas-insert-mark" aria-hidden="true">{kindSign('diamond', 15)}</span>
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
                <SizeField key={property} editor={editor} screen={chosen.screen} id={id} property={property} value={style[property]} writes={writes} overridden={property in overStyle || property in atHere} at={there} wider={!!(there && screen && widerSays(screen, id, breakpoints, there, property))} />
              ))}
              {/* What is noted of how it reflows, never refused (card 910, C10). */}
              {notesOf(style as Style, breakpoints).map((note) => (
                <p key={note} class="inspect-warn">
                  {note}
                </p>
              ))}
            </div>
            {PARTS.filter(([title]) => title !== 'Layout' || node.kind === 'frame' || node.kind === 'slot').map(([title, list]) =>
              title === 'Border' ? (
                <BorderPart key={title} editor={editor} screen={chosen.screen} id={id} style={style} tokens={tokens} writes={writes} said={{ ...overStyle, ...atHere }} at={there} />
              ) : (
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
              ),
            )}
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
