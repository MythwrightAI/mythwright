// The fields of a design canvas's inspector (`designinspector.tsx`), each
// built from what its style property takes (`PROPERTIES`): words to choose
// from, a typography token, or a value offering the tokens of its type,
// checked as the daemon checks it (`styleWrong`) before anything is
// written; a size as Hug, Fill or Fixed; a prop of the node. Each says
// its whole name to what reads the page out and in its Reset.

import type { ComponentChildren } from 'preact';
import { useRef, useState } from 'preact/hooks';
import { withName, withStyleThere } from '../designedit.ts';
import { withPropAt, withStyleAt } from '../designinstance.ts';
import { resolved } from '../designlib.ts';
import { CORNERS, ROLES, SIDES } from '../designborder.ts';
import type { Tokens } from '../designtokens.ts';
import type { Takes } from '../designtree.ts';
import { PROPERTIES, styleWrong } from '../designtree.ts';
import type { Json, TokenType } from '../designvalues.ts';
import { reference } from '../designvalues.ts';
import type { Editor } from './designedit.tsx';
import { Overridden } from './designinstance.tsx';
/** What a property's field is called beside it, in its part, and whole (what reads the page out says, and its Reset). */
const WORDS: Record<string, [string, string]> = {
  // A side's border is said as Width, Style and Colour as every side's is, and whole as the side's (Bottom border width).
  ...Object.fromEntries(
    SIDES.flatMap((side) => ROLES.map((role) => [`border-${side}-${role}`, [role === 'color' ? 'Colour' : role === 'width' ? 'Width' : 'Style', `${side[0]!.toUpperCase()}${side.slice(1)} border ${role === 'color' ? 'colour' : role}`]])),
  ),
  // A corner's radius, whole as the corner's (Top left corner radius); beside it a mark of the corner (`designborderpart.tsx`).
  ...Object.fromEntries(CORNERS.map((corner) => [`border-${corner}-radius`, [corner.replace('-', ' '), `${corner[0]!.toUpperCase()}${corner.slice(1).replace('-', ' ')} corner radius`]])),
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
export const wordsOf = (property: string): [string, string] => WORDS[property] ?? [property, property];

/**
 * Does `work` as a field's value is changed from outside it (another
 * node selected, an undo, an agent's edit), and never as it is first
 * drawn: what is typed into a field just drawn is not put back.
 */
export function useChanged(work: () => void, key: string): void {
  const was = useRef(key);
  if (was.current !== key) {
    was.current = key;
    work();
  }
}

const numeric = (takes: Takes | undefined): boolean => !!takes && 'tokens' in takes && takes.tokens.some((type) => type === 'number' || type === 'dimension' || type === 'fontWeight');
const typesOf = (takes: Takes | undefined): TokenType[] => (takes && 'tokens' in takes ? takes.tokens : takes && 'typography' in takes ? ['typography'] : []);
export const listOf = (types: TokenType[]): string => `design-tokens-${types.join('-')}`;

export interface FieldProps {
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
  /** What is written as it is set (null: taken away), where it is more than the property itself: a side's border said in its shorthand. */
  put?: (value: Json | null) => void;
  /** What it comes to where it says nothing itself: a side's border as every side's is. */
  fallback?: string;
  /** What stands where its label's word is: a corner's mark. */
  mark?: ComponentChildren;
  /** Whether a style wider than the breakpoint edited says it: where taking it away there would lay that back. */
  wider?: boolean;
}

/** `property` of the node `id` set (null: taken away) where it is edited: at a breakpoint, or as its own style or an override. */
export const styled = (editor: Editor, screen: string, id: string, at: string | null | undefined, property: string, value: Json | null) =>
  editor.apply(screen, (was) => (at ? withStyleThere(was, id, at, property, value) : withStyleAt(was, id, property, value)), [id]);

/** One style property's field: words to choose from, or a value with the tokens of its type offered. */
export function StyleField({ editor, screen, id, property, value, tokens, writes, overridden, at, put, fallback, mark }: FieldProps) {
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
    if (put) put(next);
    else styled(editor, screen, id, at, property, next);
  };
  const [word, label] = wordsOf(property);
  const colour = takes && 'tokens' in takes && takes.tokens.includes('color');
  const literal = colour && shown !== '' && !shown.includes('{') && shown !== 'transparent';
  let input;
  if (takes && 'words' in takes) {
    input = (
      <select aria-label={label} value={shown} disabled={!writes} onChange={(event) => commit(event.currentTarget.value)}>
        <option value="">{fallback ? `${fallback} (all sides)` : '—'}</option>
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
        placeholder={fallback}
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
        <span class="inspect-label">{mark ?? word}</span>
        <span class={`inspect-control${colour ? ' inspect-coloured' : ''}${percent ? ' inspect-percent' : ''}`}>
          {colour && <span class="inspect-swatch" style={{ background: String((reference(shown || (fallback ?? '')) && tokens ? resolved(tokens, reference(shown || (fallback ?? ''))!, 'light') : shown || fallback) ?? '') }} />}
          {input}
        </span>
      </label>
      {wrong && (
        <p class="inspect-wrong" role="alert">
          {wrong}
        </p>
      )}
      {!wrong && literal && <p class="inspect-warn">A colour of its own, not a token: a token keeps it the same wherever it is used.</p>}
      {overridden && <Overridden label={label} writes={writes} onReset={() => (put ? put(null) : styled(editor, screen, id, at, property, null))} />}
    </div>
  );
}

/** Width or height: as wide as what is in it, as wide as its parent, or so many pixels. */
export function SizeField({ editor, screen, id, property, value, writes, overridden, at, wider }: Omit<FieldProps, 'tokens'>) {
  const said = value === undefined || value === null ? '' : String(value);
  // `auto` is Hug, as nothing said is: what Hug writes at a breakpoint where a wider style says a size (card 910, C10).
  const mode = said === '' || said === 'auto' ? 'hug' : said === '100%' ? 'fill' : 'fixed';
  const hug = at && wider ? 'auto' : null;
  const [text, setText] = useState(said);
  useChanged(() => setText(said), `${id}\u0000${said}`);
  const set = (next: Json | null) => styled(editor, screen, id, at, property, next);
  return (
    <div class="inspect-field inspect-size" data-property={property} data-overridden={overridden ? 'true' : undefined}>
      <label>
        <span class="inspect-label">{wordsOf(property)[0]}</span>
        <select aria-label={`${wordsOf(property)[1]}, how`} value={mode} disabled={!writes} onChange={(event) => set(event.currentTarget.value === 'hug' ? hug : event.currentTarget.value === 'fill' ? '100%' : '120px')}>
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
export function PropField({ editor, screen, id, prop, value, writes, label, overridden }: { editor: Editor; screen: string; id: string; prop: string; value: string; writes: boolean; label: string; overridden?: boolean }) {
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
