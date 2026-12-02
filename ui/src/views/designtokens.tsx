// The Tokens panel of a project's Design page: every token under what it
// is (colours, type, spacing and radii, shadows, breakpoints), each with
// its value in light and in dark side by side, a field each, and drawn as
// what it is: a swatch, a line of type, a bar, a corner, a shadow. A field
// changed changes what is written at once, which the page checks and
// draws everything again with (`design.tsx`); nothing is saved until Save.
//
// The samples are drawn with the tokens' own variables, put on the panel
// under a prefix of their own (`--dt-`), so that a token called what one
// of the client's variables is called changes nothing of the client.

import type { Token, Tokens } from '../designtokens.ts';
import { cssName, SHADOW, tokensCss, TYPOGRAPHY } from '../designtokens.ts';
import type { Json } from '../designvalues.ts';
import { isMapping } from '../designvalues.ts';
import { fieldOf, isRadius, resolved, SECTIONS, sectionOf, valueOf } from '../designlib.ts';
import type { Section } from '../designlib.ts';

const PREFIX = '--dt-';
const MODES = ['light', 'dark'] as const;

/** The token at `path` of what is written, as it is written. */
function writtenAt(raw: Record<string, Json>, path: string): Record<string, Json> | null {
  let at: Json | undefined = raw;
  for (const name of path.split('.')) at = isMapping(at) ? at[name] : undefined;
  return isMapping(at) ? at : null;
}

/** What a token is written as in `mode`: its `$value` in light, its mode's value in another, nothing where it says none. */
function writtenIn(token: Record<string, Json> | null, mode: string): Json | undefined {
  if (!token) return undefined;
  if (mode === 'light') return token.$value;
  const extensions = token.$extensions;
  const modes = isMapping(extensions) ? extensions.modes : undefined;
  return isMapping(modes) ? modes[mode] : undefined;
}

const variable = (token: Token, more = ''): string => `var(${cssName(token.path, PREFIX)}${more})`;

/** What a token is drawn as beside its fields. */
function Sample({ token, section }: { token: Token; section: Section }) {
  switch (section) {
    case 'Colours':
      return <span class="design-swatch" style={{ background: variable(token) }} />;
    case 'Type':
      if (token.type === 'typography')
        return (
          <span class="design-type" style={{ fontFamily: variable(token, '-font-family'), fontSize: variable(token, '-font-size'), fontWeight: variable(token, '-font-weight'), lineHeight: variable(token, '-line-height'), letterSpacing: variable(token, '-letter-spacing') }}>
            Ag
          </span>
        );
      if (token.type === 'fontFamily') return <span class="design-type" style={{ fontFamily: variable(token) }}>Ag</span>;
      if (token.type === 'fontWeight') return <span class="design-type" style={{ fontWeight: variable(token) }}>Ag</span>;
      return <span class="design-type" style={{ fontSize: variable(token) }}>Ag</span>;
    case 'Spacing and radii':
      return isRadius(token) ? <span class="design-corner" style={{ borderTopLeftRadius: variable(token) }} /> : <span class="design-bar" style={{ width: variable(token) }} />;
    case 'Shadows':
      return <span class="design-shadow" style={{ boxShadow: variable(token) }} />;
    default:
      return null;
  }
}

/**
 * A shadow's or a typography's fields, each its own field offering the
 * tokens of its type: what was one line of JSON. In a mode it says
 * nothing in, each field shows the first mode's value faintly, and the
 * first typed makes the mode's value a copy of it with that changed.
 */
function Composite({ token, mode, said, light, onSet, writes }: { token: Token; mode: string; said: Json | undefined; light: Json | undefined; onSet: TokensPanelProps['onSet']; writes: boolean }) {
  const fields = token.type === 'shadow' ? SHADOW : TYPOGRAPHY;
  const own = isMapping(said) ? said : null;
  const base = isMapping(light) ? light : {};
  return (
    <span class="design-composite">
      {fields.map(([name, type]) => (
        <label key={name} class="design-sub">
          <span>{name}</span>
          <input
            aria-label={`${token.path} ${name} in ${mode}`}
            value={own ? fieldOf(own[name]) : ''}
            placeholder={own ? '' : fieldOf(base[name])}
            list={`design-tokens-${type}`}
            readOnly={!writes}
            spellcheck={false}
            onInput={(event) => {
              const text = event.currentTarget.value;
              const next: Record<string, Json> = { ...(own ?? base) };
              if (text.trim() === '') delete next[name];
              else next[name] = valueOf(text, name === 'lineHeight' ? 'number' : type);
              onSet(token.path, mode, next);
            }}
          />
        </label>
      ))}
    </span>
  );
}

export interface TokensPanelProps {
  /** The tokens as they are written now, being changed. */
  raw: Record<string, Json>;
  /** The tokens as they last checked: what is listed and drawn. */
  tokens: Tokens;
  /** A field changed: the token at `path` is to be `value` in `mode` (taken away from the mode where null). */
  onSet: (path: string, mode: string, value: Json | null) => void;
  /** Whether whoever reads the page may change them. */
  writes: boolean;
}

export function TokensPanel({ raw, tokens, onSet, writes }: TokensPanelProps) {
  const all = [...tokens.tokens.values()];
  const css = tokensCss(tokens, { light: '.design-tokens [data-mode]', dark: '.design-tokens [data-mode="dark"]', system: null, prefix: PREFIX });
  return (
    <div class="design-tokens">
      <style>{css}</style>
      {(['color', 'dimension', 'fontFamily', 'fontWeight', 'number'] as const).map((type) => (
        <datalist key={type} id={`design-tokens-${type}`}>
          {all.filter((one) => one.type === type).map((one) => (
            <option key={one.path} value={`{${one.path}}`} />
          ))}
        </datalist>
      ))}
      {SECTIONS.map((section) => {
        const listed = all.filter((token) => sectionOf(token) === section);
        if (!listed.length) return null;
        return (
          <section key={section} class="design-section" aria-label={section}>
            <div class="design-row design-row-head">
              <h3>{section}</h3>
              <span>Light</span>
              <span>Dark</span>
            </div>
            {listed.map((token) => {
              const written = writtenAt(raw, token.path);
              return (
                <div key={token.path} class="design-row" data-token={token.path}>
                  <span class="design-name" title={token.description}>
                    {token.path}
                  </span>
                  {MODES.map((mode) => {
                    const said = writtenIn(written, mode);
                    const hex = token.type === 'color' ? resolved(tokens, token.path, mode) : null;
                    return (
                      <span key={mode} class="design-cell" data-mode={mode}>
                        {/* A colour written as a hex is its own picker; any other is drawn and typed. */}
                        <span class="design-sample">
                          {typeof hex === 'string' && /^#[0-9a-fA-F]{6}$/.test(hex) && writes ? (
                            <input type="color" class="design-swatch design-pick" style={{ background: variable(token) }} aria-label={`${token.path} in ${mode}, picked`} value={hex} onInput={(event) => onSet(token.path, mode, event.currentTarget.value)} />
                          ) : (
                            <Sample token={token} section={section} />
                          )}
                        </span>
                        {(token.type === 'shadow' || token.type === 'typography') && !Array.isArray(said) && !Array.isArray(writtenIn(written, 'light')) ? (
                          <Composite token={token} mode={mode} said={said} light={writtenIn(written, 'light')} onSet={onSet} writes={writes} />
                        ) : (
                        <input
                          class="design-value"
                          aria-label={`${token.path} in ${mode}`}
                          value={fieldOf(said)}
                          placeholder={mode === 'light' ? '' : 'as light'}
                          readOnly={!writes}
                          spellcheck={false}
                          onInput={(event) => {
                            const text = event.currentTarget.value;
                            onSet(token.path, mode, mode !== 'light' && text.trim() === '' ? null : valueOf(text, token.type));
                          }}
                        />
                        )}
                      </span>
                    );
                  })}
                </div>
              );
            })}
          </section>
        );
      })}
    </div>
  );
}
