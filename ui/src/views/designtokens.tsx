// The tokens of a project's Design page's Library (card 811), read first
// and changed on demand, as Figma's variables are: each group the file has
// (Colours, Spacing, Fonts, Type styles, …) a section with a small
// heading, each token one line of its name within its group, its value in
// light and its value in dark, headed once. A value is drawn as what it is
// (a swatch and its hex, a bar and its length, a type style's sample in
// itself and its few words, a shadow, a curve) and a reference as a chip
// naming the token it points at; dark is said only where it differs from
// light. A value pressed opens its editor (`designtokenedit.tsx`). A group
// ends in a quiet Add; each line's ⋯ renames it in place, copies its
// reference or removes it.
//
// The samples are drawn with the tokens' own variables, put on the panel
// under a prefix of their own (`--dt-`), so that a token called what one
// of the client's variables is called changes nothing of the client.

import { useRef, useState } from 'preact/hooks';
import type { Token, Tokens } from '../designtokens.ts';
import { cssName, tokensCss } from '../designtokens.ts';
import type { Json } from '../designvalues.ts';
import { isMapping, reference } from '../designvalues.ts';
import { fieldOf, isRadius, resolved } from '../designlib.ts';
import { badName, groupsOf, newName, parentOf, referenceName, renamed, shadowSummary, shortName, typeSummary, withoutToken, withToken } from '../designedits.ts';
import { toast } from '../store.ts';
import { More } from './grouped.tsx';
import { copy } from './pagehead.tsx';
import { TokenEdit } from './designtokenedit.tsx';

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

/** A cubic Bézier drawn as its curve, small. */
function Curve({ value }: { value: Json | null }) {
  if (!Array.isArray(value) || value.length !== 4) return null;
  const [x1, y1, x2, y2] = value.map(Number) as [number, number, number, number];
  return (
    <svg class="dt-curve" viewBox="-0.1 -0.1 1.2 1.2" width="18" height="18" aria-hidden="true">
      <path d={`M0 1C${x1} ${1 - y1} ${x2} ${1 - y2} 1 0`} fill="none" stroke="currentColor" stroke-width="0.09" />
    </svg>
  );
}

/** A value as the line shows it: its sample, and its words or the chip of the token it refers to. */
function Shown({ token, tokens, said, mode }: { token: Token; tokens: Tokens; said: Json | undefined; mode: string }) {
  const to = typeof said === 'string' ? reference(said) : null;
  const words = to !== null ? <span class="dt-ref" title={`{${to}}`}>{referenceName(to, token.path)}</span> : <span class="dt-text">{fieldOf(said)}</span>;
  const value = resolved(tokens, token.path, mode);
  switch (token.type) {
    case 'color':
      return (
        <>
          <span class="dt-swatch" style={{ background: variable(token) }} />
          {words}
        </>
      );
    case 'dimension':
      return (
        <>
          {isRadius(token) ? <span class="dt-corner" style={{ borderTopLeftRadius: variable(token) }} /> : /^(breakpoint|screen|width)/.test(token.path) ? null : <span class="dt-bar" style={{ width: `min(${variable(token)}, 96px)` }} />}
          {words}
        </>
      );
    case 'fontFamily':
      return to !== null ? words : <span class="dt-text" style={{ fontFamily: variable(token) }}>{Array.isArray(said) ? said.join(', ') : fieldOf(said)}</span>;
    case 'fontWeight':
      return to !== null ? words : <span class="dt-text" style={{ fontWeight: variable(token) }}>{fieldOf(said)}</span>;
    case 'typography':
      return (
        <span class="dt-type">
          <span class="dt-type-sample" style={{ fontFamily: variable(token, '-font-family'), fontSize: variable(token, '-font-size'), fontWeight: variable(token, '-font-weight'), lineHeight: variable(token, '-line-height'), letterSpacing: variable(token, '-letter-spacing') }}>
            {shortName(token.path).replace(/^./, (first) => first.toUpperCase())}
          </span>
          <span class="dt-type-says">{typeSummary(tokens, said ?? value ?? undefined, mode)}</span>
        </span>
      );
    case 'shadow':
      return (
        <>
          <span class="dt-shadow" style={{ boxShadow: variable(token) }} />
          <span class="dt-text">{shadowSummary(tokens, said, mode)}</span>
        </>
      );
    case 'cubicBezier':
      return (
        <>
          <Curve value={value} />
          {to !== null ? words : <span class="dt-text">{Array.isArray(said) ? said.join(', ') : fieldOf(said)}</span>}
        </>
      );
    default:
      return words;
  }
}

/** What a token added to a group is first called: a name none has, in the group within it its last token is in (`weight.new` of Fonts). */
function addedName(raw: Record<string, Json>, last: string): string {
  const parent = parentOf(last);
  const within = parent.split('.').slice(1).join('.');
  return `${within ? `${within}.` : ''}${newName(raw, parent)}`;
}

export interface TokensPanelProps {
  /** The tokens as they are written now, being changed. */
  raw: Record<string, Json>;
  /** The tokens as they last checked: what is listed and drawn. */
  tokens: Tokens;
  /** Whether whoever reads the page may change them. */
  writes: boolean;
  /** Why what is being changed does not check, here or as the daemon said: none where it does. */
  wrong: string | null;
  busy: boolean;
  /** A value changed in its editor: the token at `path` is to be `value` in `mode` (taken away from the mode where null). */
  onSet: (path: string, mode: string, value: Json | null) => void;
  /** What is being changed written: whether it was. */
  onSave: () => Promise<boolean>;
  /** What is being changed put back as it was written. */
  onCancel: () => void;
  /** The tokens written whole as `next` (a token added, renamed or removed): why not, where they were not. */
  onWrite: (next: Record<string, Json>) => Promise<string | null>;
}

export function TokensPanel({ raw, tokens, writes, wrong, busy, onSet, onSave, onCancel, onWrite }: TokensPanelProps) {
  const css = tokensCss(tokens, { light: '.design-tokens [data-mode]', dark: '.design-tokens [data-mode="dark"]', system: null, prefix: PREFIX });
  const [editing, setEditing] = useState<{ path: string; mode: string; written: Json | undefined } | null>(null);
  const opener = useRef<HTMLElement | null>(null);
  // A token being renamed, or added to a group: its name being written, and why it was not taken.
  const [naming, setNaming] = useState<{ path: string; adding: boolean; refused: string | null } | null>(null);
  const settled = useRef(false);

  const open = (path: string, mode: string, from: HTMLElement) => {
    opener.current = from;
    setEditing({ path, mode, written: writtenIn(writtenAt(raw, path), mode) });
  };
  const close = () => {
    setEditing(null);
    onCancel();
  };
  const named = async (token: { path: string; adding: boolean }, name: string) => {
    if (settled.current) return;
    settled.current = true;
    const parent = token.adding ? token.path : parentOf(token.path);
    const leaf = name.trim();
    if (!token.adding && leaf === token.path.split('.').at(-1)) return setNaming(null);
    // Added with a dotted name, it goes in that group within the group (`size.xl` of Fonts).
    const into = token.adding && leaf.includes('.') ? `${token.path.split('.')[0]}.${leaf.slice(0, leaf.lastIndexOf('.'))}` : parent;
    const own = token.adding && leaf.includes('.') ? leaf.slice(leaf.lastIndexOf('.') + 1) : leaf;
    const bad = badName(raw, into, own);
    if (bad) return (settled.current = false), setNaming({ ...token, refused: bad });
    let next: Record<string, Json>;
    if (token.adding) {
      // A new token is its group's last one again, to be changed: what its type takes, and nothing to be made up.
      const last = [...tokens.tokens.values()].filter((one) => parentOf(one.path) === into).at(-1) ?? [...tokens.tokens.values()].filter((one) => one.path.startsWith(`${token.path}.`)).at(-1);
      next = withToken(raw, into, own, structuredClone(writtenIn(writtenAt(raw, last?.path ?? ''), 'light') ?? '') as Json);
    } else next = renamed(raw, token.path, own);
    const refused = await onWrite(next);
    if (refused) return (settled.current = false), setNaming({ ...token, refused });
    setNaming(null);
  };
  const remove = async (path: string) => {
    const was = raw;
    const refused = await onWrite(withoutToken(raw, path));
    if (refused) return toast(refused, true);
    toast(`Removed ${path}.`, false, () => void onWrite(was).then((again) => again && toast(again, true)));
  };
  const nameField = (token: { path: string; adding: boolean }, start: string) => (
    <span class="dt-naming">
      <input
        class="dt-name-field"
        aria-label={token.adding ? `A new token's name in ${token.path}` : `${token.path}'s name`}
        defaultValue={start}
        spellcheck={false}
        autocomplete="off"
        ref={(field) => void (field && document.activeElement !== field && !field.dataset.taken && ((field.dataset.taken = '1'), field.focus(), field.select()))}
        onKeyDown={(event) => {
          if (event.key === 'Enter') void named(token, event.currentTarget.value);
          if (event.key === 'Escape') ((settled.current = true), setNaming(null));
        }}
        onFocusOut={(event) => void named(token, event.currentTarget.value)}
      />
      {naming?.refused && (
        <span class="design-wrong dt-refused" role="alert">
          {naming.refused}
        </span>
      )}
    </span>
  );

  const editedToken = editing ? tokens.tokens.get(editing.path) : undefined;
  return (
    <div class="design-tokens">
      <style>{css}</style>
      {groupsOf(raw, tokens).map((group, at) => (
        <section key={group.name} class="dt-group" aria-label={group.heading} data-group={group.name}>
          {/* The modes are headed once, on the first group's line. */}
          <div class="dt-row dt-head">
            <h3 class="dt-heading">{group.heading}</h3>
            {at === 0 && (
              <>
                <span class="dt-mode">Light</span>
                <span class="dt-mode">Dark</span>
              </>
            )}
          </div>
          {group.tokens.map((token) => {
            const written = writtenAt(raw, token.path);
            const short = shortName(token.path);
            const deeper = short.includes('.') ? short.slice(0, short.lastIndexOf('.') + 1) : '';
            return (
              <div key={token.path} class="dt-row" data-token={token.path}>
                {naming && !naming.adding && naming.path === token.path ? (
                  nameField(naming, token.path.split('.').at(-1)!)
                ) : (
                  <span class="dt-name" title={`${token.path}${token.description ? `: ${token.description}` : ''}`}>
                    {deeper && <span class="faint">{deeper}</span>}
                    {short.slice(deeper.length)}
                  </span>
                )}
                {MODES.map((mode) => {
                  const said = writtenIn(written, mode);
                  const differs = mode === 'light' || said !== undefined;
                  const inner = differs ? <Shown token={token} tokens={tokens} said={said} mode={mode} /> : <span class="dt-same">—</span>;
                  const label = `${token.path} in ${mode}${differs ? '' : ', as light'}`;
                  return writes ? (
                    <button key={mode} type="button" class="dt-value" data-mode={mode} aria-label={label} aria-haspopup="dialog" aria-expanded={editing?.path === token.path && editing.mode === mode} onClick={(event) => open(token.path, mode, event.currentTarget)}>
                      {inner}
                    </button>
                  ) : (
                    <span key={mode} class="dt-value" data-mode={mode} aria-label={label}>
                      {inner}
                    </span>
                  );
                })}
                <span class="dt-more">
                  <More
                    label={`${token.path}: more`}
                    items={() => [
                      ...(writes ? [{ label: 'Rename', act: () => ((settled.current = false), setNaming({ path: token.path, adding: false, refused: null })) }] : []),
                      { label: 'Copy reference', hint: `{${token.path}}`, act: () => void copy(`{${token.path}}`, `Copied {${token.path}}.`) },
                      ...(writes ? [{ label: 'Remove', look: 'grave' as const, apart: true, act: () => void remove(token.path) }] : []),
                    ]}
                  />
                </span>
              </div>
            );
          })}
          {writes &&
            (naming?.adding && naming.path === group.name ? (
              <div class="dt-row dt-adding">{nameField(naming, addedName(raw, group.tokens.at(-1)!.path))}</div>
            ) : (
              <button type="button" class="ghost dt-add" onClick={() => ((settled.current = false), setNaming({ path: group.name, adding: true, refused: null }))}>
                + Add
              </button>
            ))}
        </section>
      ))}
      {editing && editedToken && (
        <TokenEdit
          key={`${editing.path}:${editing.mode}`}
          token={editedToken}
          mode={editing.mode}
          written={editing.written}
          light={writtenIn(writtenAt(raw, editing.path), 'light')}
          tokens={tokens}
          opener={opener}
          wrong={wrong}
          busy={busy}
          onChange={(value) => onSet(editing.path, editing.mode, value)}
          onSave={() =>
            void onSave().then((done) => {
              if (!done) return;
              setEditing(null);
              opener.current?.focus({ preventScroll: true });
            })
          }
          onCancel={close}
        />
      )}
    </div>
  );
}
