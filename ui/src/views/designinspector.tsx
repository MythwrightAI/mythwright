// The right of a design canvas: what can be put in (frames, texts,
// pictures, and the library's components as instances), and the inspector
// of what is selected, built from what each style property takes
// (`PROPERTIES`): layout, spacing, size, position, type, fill, border and
// effects. A field offers the tokens of its type, and what it would be
// set to is checked as the daemon checks it (`styleWrong`) before
// anything is written: refused, the field says why in its sentence. A
// colour of its own, not a token, is let through with a word that it is
// one. Each change is an edit of the screen (`designedit.tsx`), saved at
// once and undone with the rest.

import { useRef, useState } from 'preact/hooks';
import type { Written } from '../designedit.ts';
import { BLANKS, instanceOf, pathTo, withName, withProp, withStyle } from '../designedit.ts';
import { resolved } from '../designlib.ts';
import type { Library } from '../designrender.ts';
import type { Tokens } from '../designtokens.ts';
import type { Takes } from '../designtree.ts';
import { PROPERTIES, styleWrong } from '../designtree.ts';
import type { Json, TokenType } from '../designvalues.ts';
import { isMapping, reference } from '../designvalues.ts';
import type { Editor } from './designedit.tsx';

/** The inspector's parts, each its title and the properties it sets, in order. */
const PARTS: [string, string[]][] = [
  ['Layout', ['display', 'flex-direction', 'flex-wrap', 'gap', 'align-items', 'justify-content', 'grid-template-columns']],
  ['Spacing', ['padding', 'margin']],
  ['Position', ['position', 'left', 'top']],
  ['Type', ['typography', 'color', 'font-size', 'font-weight', 'text-align']],
  ['Fill', ['background']],
  ['Border', ['border-width', 'border-style', 'border-color', 'border-radius']],
  ['Effects', ['box-shadow', 'opacity']],
];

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
}

/** One style property's field: words to choose from, or a value with the tokens of its type offered. */
function StyleField({ editor, screen, id, property, value, tokens, writes }: FieldProps) {
  const takes = PROPERTIES[property];
  const shown = value === undefined || value === null ? '' : String(value);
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
    const next: Json | null = trimmed === '' ? null : numeric(takes) && /^-?[0-9]+(\.[0-9]+)?$/.test(trimmed) ? Number(trimmed) : trimmed;
    if (next !== null) {
      const why = styleWrong(id, property, next, { props: [], tokens });
      if (why) return setWrong(why);
    }
    setWrong(null);
    editor.apply(screen, (was) => withStyle(was, id, property, next), [id]);
  };
  const label = `${property}`;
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
    <div class="inspect-field" data-property={property}>
      <label>
        <span class="inspect-label">{property}</span>
        {colour && <span class="inspect-swatch" style={{ background: String((reference(shown) && tokens ? resolved(tokens, reference(shown)!, 'light') : shown) ?? '') }} />}
        {input}
      </label>
      {wrong && (
        <p class="inspect-wrong" role="alert">
          {wrong}
        </p>
      )}
      {!wrong && literal && <p class="inspect-warn">A colour of its own, not a token: a token keeps it the same wherever it is used.</p>}
    </div>
  );
}

/** Width or height: as wide as what is in it, as wide as its parent, or so many pixels. */
function SizeField({ editor, screen, id, property, value, writes }: Omit<FieldProps, 'tokens'>) {
  const said = value === undefined || value === null ? '' : String(value);
  const mode = said === '' ? 'hug' : said === '100%' ? 'fill' : 'fixed';
  const [text, setText] = useState(said);
  useChanged(() => setText(said), `${id}\u0000${said}`);
  const set = (next: Json | null) => editor.apply(screen, (was) => withStyle(was, id, property, next), [id]);
  return (
    <div class="inspect-field inspect-size" data-property={property}>
      <label>
        <span class="inspect-label">{property}</span>
        <select aria-label={`${property}, how`} value={mode} disabled={!writes} onChange={(event) => set(event.currentTarget.value === 'hug' ? null : event.currentTarget.value === 'fill' ? '100%' : '120px')}>
          <option value="hug">Hug</option>
          <option value="fill">Fill</option>
          <option value="fixed">Fixed</option>
        </select>
        {mode === 'fixed' && (
          <input
            aria-label={property}
            value={text}
            readOnly={!writes}
            onInput={(event) => setText(event.currentTarget.value)}
            onChange={(event) => set(/^[0-9]+(\.[0-9]+)?$/.test(event.currentTarget.value.trim()) ? `${event.currentTarget.value.trim()}px` : event.currentTarget.value.trim() || null)}
            onKeyDown={(event) => event.stopPropagation()}
          />
        )}
      </label>
    </div>
  );
}

/** A prop of the node: its text, a picture's address, an instance's props. */
function PropField({ editor, screen, id, prop, value, writes, label }: { editor: Editor; screen: string; id: string; prop: string; value: string; writes: boolean; label: string }) {
  const [text, setText] = useState(value);
  useChanged(() => setText(value), `${id}\u0000${value}`);
  return (
    <div class="inspect-field">
      <label>
        <span class="inspect-label">{label}</span>
        <input aria-label={label} value={text} readOnly={!writes} onInput={(event) => setText(event.currentTarget.value)} onChange={(event) => { const said = event.currentTarget.value; editor.apply(screen, (was) => (prop === 'name' ? withName(was, id, said) : withProp(was, id, prop, said)), [id]); }} onKeyDown={(event) => event.stopPropagation()} />
      </label>
    </div>
  );
}

export interface SideProps {
  editor: Editor;
  texts: Record<string, string>;
  library: Library;
  writes: boolean;
}

/** What can be put in, and the inspector of what is selected. */
export function CanvasSide({ editor, texts, library, writes }: SideProps) {
  const chosen = editor.selection.value;
  const refused = editor.refused.value;
  let screen: Written | null = null;
  try {
    screen = chosen ? (JSON.parse(texts[chosen.screen] ?? '') as Written) : null;
  } catch {
    screen = null;
  }
  const id = chosen?.nodes.length === 1 ? chosen.nodes[0]! : null;
  const node = screen && id ? pathTo(screen.root, id)?.at(-1) : null;
  const style = isMapping(node?.style) ? node.style : {};
  const props = isMapping(node?.props) ? node.props : {};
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
      {writes && (
        <section class="canvas-insert" aria-label="Insert">
          <h3>Insert</h3>
          <div class="canvas-insert-list">
            <button type="button" title="Put in a frame (Alt+F)" onClick={() => editor.insert(BLANKS.frame)}>
              Frame
            </button>
            <button type="button" title="Put in a text (Alt+T)" onClick={() => editor.insert(BLANKS.text)}>
              Text
            </button>
            <button type="button" title="Put in an image (Alt+I)" onClick={() => editor.insert(BLANKS.image)}>
              Image
            </button>
            {[...library.components.values()].map((component) => (
              <button key={component.name} type="button" data-insert-component={component.name} title={`Put in a ${component.title ?? component.name}`} onClick={() => editor.insert(instanceOf(component.name, component.title ?? component.name))}>
                ◇ {component.title ?? component.name}
              </button>
            ))}
          </div>
        </section>
      )}
      <section class="canvas-inspector" aria-label="Inspector">
        <h3>{node ? (typeof node.name === 'string' ? node.name : String(node.id)) : chosen ? `${chosen.nodes.length} selected` : 'Nothing selected'}</h3>
        {refused && (
          <p class="inspect-wrong" role="alert">
            {refused}
          </p>
        )}
        {!node && !chosen && <p class="muted">Select a node on a frame to see and change it here. Enter goes inside it, Shift+Enter to its parent.</p>}
        {node && chosen && id && (
          <>
            <PropField editor={editor} screen={chosen.screen} id={id} prop="name" value={typeof node.name === 'string' ? node.name : ''} writes={writes} label="Name" key={`name-${id}`} />
            <p class="faint inspect-kind">
              {String(node.kind)} · {id}
            </p>
            {node.kind === 'text' && <PropField editor={editor} screen={chosen.screen} id={id} prop="text" value={typeof props.text === 'string' ? props.text : ''} writes={writes} label="Text" />}
            {node.kind === 'image' && <PropField editor={editor} screen={chosen.screen} id={id} prop="src" value={typeof props.src === 'string' ? props.src : ''} writes={writes} label="Picture" />}
            {node.kind === 'instance' && <InstanceProps editor={editor} screen={chosen.screen} id={id} node={node} library={library} writes={writes} />}
            <div class="inspect-part">
              <h4>Size</h4>
              {['width', 'height'].map((property) => (
                <SizeField key={property} editor={editor} screen={chosen.screen} id={id} property={property} value={style[property]} writes={writes} />
              ))}
            </div>
            {PARTS.filter(([title]) => title !== 'Layout' || node.kind === 'frame' || node.kind === 'slot').map(([title, list]) => (
              <div class="inspect-part" key={title}>
                <h4>{title}</h4>
                {list
                  .filter((property) => title !== 'Position' || property === 'position' || style.position === 'absolute' || style.position === 'relative')
                  .map((property) => (
                    <StyleField key={property} editor={editor} screen={chosen.screen} id={id} property={property} value={style[property]} tokens={tokens} writes={writes} />
                  ))}
              </div>
            ))}
          </>
        )}
      </section>
    </aside>
  );
}

/** An instance's props, each as its component says it may be. */
function InstanceProps({ editor, screen, id, node, library, writes }: { editor: Editor; screen: string; id: string; node: Record<string, Json>; library: Library; writes: boolean }) {
  const props = isMapping(node.props) ? node.props : {};
  const component = library.components.get(String(props.component ?? ''));
  const given = isMapping(props.props) ? props.props : {};
  if (!component) return <p class="inspect-warn">There is no component called {String(props.component ?? '')} in the library.</p>;
  const set = (name: string, value: Json | null) =>
    editor.apply(screen, (was) => {
      const now = { ...given };
      if (value === null) delete now[name];
      else now[name] = value;
      return withProp(was, id, 'props', now);
    }, [id]);
  return (
    <div class="inspect-part">
      <h4>{component.title ?? component.name}</h4>
      {component.props.map((prop) => {
        const value = given[prop.name] ?? prop.default;
        return (
          <div class="inspect-field" key={prop.name}>
            <label>
              <span class="inspect-label">{prop.name}</span>
              {prop.type === 'choice' ? (
                <select aria-label={prop.name} value={String(value)} disabled={!writes} onChange={(event) => set(prop.name, event.currentTarget.value)}>
                  {prop.of.map((one) => (
                    <option key={one} value={one}>
                      {one}
                    </option>
                  ))}
                </select>
              ) : prop.type === 'flag' ? (
                <input type="checkbox" aria-label={prop.name} checked={value === true} disabled={!writes} onChange={(event) => set(prop.name, event.currentTarget.checked)} />
              ) : (
                <input aria-label={prop.name} defaultValue={String(value ?? '')} readOnly={!writes} onChange={(event) => set(prop.name, prop.type === 'number' ? Number(event.currentTarget.value) : event.currentTarget.value)} onKeyDown={(event) => event.stopPropagation()} />
              )}
            </label>
          </div>
        );
      })}
    </div>
  );
}

