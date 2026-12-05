// What a token's value is changed in on the Library of a project's Design
// page (card 811): a small panel over the page, opened from the value it
// changes (`Popover`), as Figma's variable editor is. A value is either
// another token's (chosen by its name) or a value of its own, written in
// the form its type takes: a colour by the browser's picker beside its
// hex, a length as a number and its unit, a weight from its names, a type
// style or a shadow field by field, each of those again a token or a value.
// In dark it may also be the same as in light, which writes nothing.
//
// Each change is handed on as it is made, and the page draws everything
// with it at once and checks it as the daemon does; what does not check is
// said here in its sentence. Enter or Save writes the file, which the
// daemon checks again (its refusal is said here too); Escape or Cancel
// puts back what was written.

import { useRef, useState } from 'preact/hooks';
import type { Token, Tokens } from '../designtokens.ts';
import { SHADOW, TYPOGRAPHY } from '../designtokens.ts';
import type { Json, TokenType } from '../designvalues.ts';
import { isMapping, reference } from '../designvalues.ts';
import { fieldOf, valueOf } from '../designlib.ts';
import { lengthOf, WEIGHT_CHOICES } from '../designedits.ts';
import { Popover } from './popover.tsx';

/** What a composite's fields are called in words. */
const WORDS: Record<string, string> = {
  fontFamily: 'Family',
  fontSize: 'Size',
  fontWeight: 'Weight',
  lineHeight: 'Line height',
  letterSpacing: 'Letter spacing',
  color: 'Colour',
  offsetX: 'X',
  offsetY: 'Y',
  blur: 'Blur',
  spread: 'Spread',
};
const UNITS: Partial<Record<TokenType, string[]>> = { dimension: ['px', 'rem', 'em', '%'], duration: ['ms', 's'] };

/** The tokens a value of `type` may refer to: those of its type, and for a line height those of a length too. */
const offered = (tokens: Tokens, type: TokenType, self: string): Token[] =>
  [...tokens.tokens.values()].filter((one) => one.path !== self && (one.type === type || (type === 'number' && one.type === 'dimension' && /line/i.test(self + one.path))));

/** The six hex digits of a colour the browser's picker can show, where it has them. */
const hexOf = (value: string): string | null => (/^#[0-9a-fA-F]{6}([0-9a-fA-F]{2})?$/.test(value) ? value.slice(0, 7).toLowerCase() : /^#[0-9a-fA-F]{3}$/.test(value) ? `#${[...value.slice(1)].map((one) => one + one).join('')}`.toLowerCase() : null);

/** One value of a type: a token's, chosen by name, or one of its own. */
function ValuePick({ type, value, tokens, self, label, optional, onChange }: { type: TokenType; value: Json | undefined; tokens: Tokens; self: string; label: string; optional?: boolean; onChange: (value: Json | undefined) => void }) {
  const to = typeof value === 'string' ? reference(value) : null;
  const [text, setText] = useState(() => (to === null ? fieldOf(value) : ''));
  const length = lengthOf(to === null ? value : undefined);
  const [unit, setUnit] = useState(length?.unit || UNITS[type]?.[0] || '');
  // Written as a number and a unit where it was one as it was opened, and kept so while it is typed in.
  const [split] = useState(length !== null || to !== null || value === undefined);
  const choices = offered(tokens, type, self);
  const typed = (next: string) => {
    setText(next);
    if (next.trim() === '') return optional ? onChange(undefined) : undefined;
    if (type === 'fontFamily') return onChange(next.includes(',') ? next.split(',').map((one) => one.trim()).filter(Boolean) : next.trim());
    if (type === 'cubicBezier') {
      const numbers = next.split(',').map((one) => Number(one.trim()));
      return onChange(numbers.length === 4 && numbers.every((one) => Number.isFinite(one)) ? numbers : next);
    }
    if (type === 'number') return onChange(/^-?[0-9]*\.?[0-9]+$/.test(next.trim()) ? Number(next.trim()) : next);
    onChange(valueOf(next, type));
  };
  const measured = (number: string, by: string) => {
    setText(number);
    setUnit(by);
    if (number.trim() === '') return optional ? onChange(undefined) : undefined;
    onChange(/^-?[0-9]*\.?[0-9]+$/.test(number.trim()) ? `${number.trim()}${by}` : number);
  };
  return (
    <div class="token-pick">
      <span class="token-pick-label">{label}</span>
      <select
        class="token-pick-from"
        aria-label={`${label}: a token or a value`}
        value={to ?? (value === undefined && optional ? '\u0000none' : '')}
        onChange={(event) => {
          const chosen = event.currentTarget.value;
          if (chosen === '\u0000none') return onChange(undefined);
          if (chosen === '') return typed(text || fieldOf(to ? tokens.tokens.get(to)?.value : value));
          onChange(`{${chosen}}`);
        }}
      >
        {optional && <option value={'\u0000none'}>None</option>}
        <option value="">A value</option>
        {choices.length > 0 && (
          <optgroup label="Tokens">
            {choices.map((one) => (
              <option key={one.path} value={one.path}>
                {one.path}
              </option>
            ))}
          </optgroup>
        )}
      </select>
      {to === null && !(value === undefined && optional) && (
        <span class="token-pick-value">
          {type === 'color' ? (
            <>
              <input type="color" class="token-pick-colour" aria-label={`${label}, picked`} value={hexOf(text) ?? '#000000'} onInput={(event) => typed(event.currentTarget.value + (/^#[0-9a-fA-F]{8}$/.test(text) ? text.slice(7) : ''))} />
              <input type="text" aria-label={label === 'Value' ? 'Hex' : `${label} hex`} value={text} spellcheck={false} autocomplete="off" onInput={(event) => typed(event.currentTarget.value)} />
            </>
          ) : UNITS[type] && split ? (
            <>
              <input type="text" inputMode="decimal" aria-label={label} value={text.replace(/(px|rem|em|%|ms|s)$/, '')} spellcheck={false} autocomplete="off" onInput={(event) => measured(event.currentTarget.value, unit)} />
              <select class="token-pick-unit" aria-label={`${label} unit`} value={unit} onChange={(event) => measured(text.replace(/(px|rem|em|%|ms|s)$/, ''), event.currentTarget.value)}>
                {[...(unit === '' ? [''] : []), ...UNITS[type]!].map((one) => (
                  <option key={one} value={one}>
                    {one || 'none'}
                  </option>
                ))}
              </select>
            </>
          ) : type === 'fontWeight' ? (
            <select aria-label={label} value={String(value ?? '')} onChange={(event) => onChange(/^[0-9]+$/.test(event.currentTarget.value) ? Number(event.currentTarget.value) : event.currentTarget.value)}>
              {typeof value === 'string' && <option value={value}>{value}</option>}
              {WEIGHT_CHOICES.map(([n, word]) => (
                <option key={n} value={String(n)}>
                  {n} {word}
                </option>
              ))}
            </select>
          ) : (
            <input type="text" aria-label={label} value={type === 'cubicBezier' && Array.isArray(value) ? value.join(', ') : type === 'fontFamily' && Array.isArray(value) ? value.join(', ') : text} spellcheck={false} autocomplete="off" onInput={(event) => typed(event.currentTarget.value)} />
          )}
        </span>
      )}
    </div>
  );
}

export interface TokenEditProps {
  token: Token;
  mode: string;
  /** What the token is written as in this mode: nothing in a mode it says nothing in. */
  written: Json | undefined;
  /** What it is written as in light, which another mode starts from. */
  light: Json | undefined;
  tokens: Tokens;
  opener: { current: HTMLElement | null };
  /** Why what is being written does not check, here or as the daemon said: none where it does. */
  wrong: string | null;
  busy: boolean;
  onChange: (value: Json | null) => void;
  onSave: () => void;
  onCancel: () => void;
}

export function TokenEdit({ token, mode, written, light, tokens, opener, wrong, busy, onChange, onSave, onCancel }: TokenEditProps) {
  const [value, setValue] = useState<Json | undefined>(written);
  const [same, setSame] = useState(mode !== 'light' && written === undefined);
  const changed = useRef(false);
  const change = (next: Json | undefined) => {
    changed.current = true;
    setValue(next);
    onChange(next === undefined ? null : next);
  };
  const composite = (token.type === 'typography' || token.type === 'shadow') && !Array.isArray(same ? light : value);
  const fields = token.type === 'shadow' ? SHADOW : TYPOGRAPHY;
  const whole = isMapping(value) ? value : isMapping(light) ? light : {};
  const keyed = (event: KeyboardEvent) => {
    if (event.key !== 'Enter' || event.target instanceof HTMLButtonElement || event.target instanceof HTMLTextAreaElement) return;
    event.preventDefault();
    if (!wrong && !busy) onSave();
  };
  return (
    <Popover opener={opener} label={`${token.path} in ${mode}`} class="token-edit" width={composite ? 340 : 300} onClose={onCancel}>
      <div onKeyDown={keyed}>
        <div class="token-edit-head">
          <code title={token.path}>{token.path}</code>
          <span class="faint">{mode === 'light' ? 'Light' : mode === 'dark' ? 'Dark' : mode}</span>
        </div>
        {token.description && <p class="token-edit-about faint">{token.description}</p>}
        {mode !== 'light' && (
          <label class="token-edit-same">
            <input
              type="checkbox"
              checked={same}
              onChange={(event) => {
                const on = event.currentTarget.checked;
                setSame(on);
                change(on ? undefined : structuredClone(light ?? null) ?? undefined);
              }}
            />
            Same as light
          </label>
        )}
        {!same &&
          (composite ? (
            <div class="token-edit-fields">
              {fields.map(([name, type, needed]) => (
                <ValuePick
                  key={name}
                  type={name === 'lineHeight' ? 'number' : type}
                  value={whole[name]}
                  tokens={tokens}
                  self={`${token.path}.${name}`}
                  label={WORDS[name] ?? name}
                  optional={!needed}
                  onChange={(next) => {
                    const made: Record<string, Json> = { ...whole };
                    if (next === undefined) delete made[name];
                    else made[name] = next;
                    change(made);
                  }}
                />
              ))}
            </div>
          ) : token.type === 'typography' || token.type === 'shadow' ? (
            <textarea class="token-edit-json" aria-label="Value" spellcheck={false} value={fieldOf(value)} onInput={(event) => change(valueOf(event.currentTarget.value, token.type))} />
          ) : (
            <ValuePick type={token.type} value={value} tokens={tokens} self={token.path} label="Value" onChange={(next) => next !== undefined && change(next)} />
          ))}
        {wrong && (
          <p class="design-wrong token-edit-wrong" role="alert">
            {wrong}
          </p>
        )}
        <div class="token-edit-foot">
          <span class="faint grow">Enter saves, Escape puts it back.</span>
          <button type="button" class="ghost" onClick={() => (onCancel(), opener.current?.focus({ preventScroll: true }))}>
            Cancel
          </button>
          <button type="button" class="token-edit-save" disabled={busy || !!wrong} title={wrong ?? undefined} onClick={onSave}>
            Save
          </button>
        </div>
      </div>
    </Popover>
  );
}
