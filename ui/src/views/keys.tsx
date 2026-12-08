// System › Hotkeys (System › Hotkeys until cards 1116 and 1118): every command with its keys, and where two are bound to
// the same keys, said. A command's keys are changed by pressing them: the
// keys pressed are bound to it in the context its keys are heard in, and
// the keys it had there are unbound, as an editor's keyboard shortcuts are
// changed. Reset takes the person's own lines for it away, so the client's
// keys hold again. The keymap itself, the person's own lines over the
// client's, may be written as JSON and is checked before it is kept, as the
// daemon checks it (`checkedKeymap`). Everything is kept with the account
// (`keymapkept.ts`) and heard at once.

import { useEffect, useRef, useState } from 'preact/hooks';
import { CLIENT_COMMANDS, madeCommands } from '../commandlist.ts';
import type { Command } from '../commandlist.ts';
import { checkedKeymap, clashes, CONTEXT_NAMES, filtered, portable, pressOf, rebound } from '../commands.ts';
import type { Binding, Clash, Section } from '../commands.ts';
import { keepKeymap, keepVim, keymap, mac, ownKeymap, vimOn, writesKeymap } from '../keymapkept.ts';
import { classes } from '../util.ts';
import { boundTo, KeyChoices, keysSaid } from './keycaps.tsx';

const nameOf = (id: string) => [...CLIENT_COMMANDS, ...madeCommands()].find((one) => one.id === id)?.name ?? id;

/** The person's keymap with `command`'s keys in the context its keys are heard in made `keys`, and nothing else of it bound there. */
export function changedTo(own: Section[], bindings: Binding[], command: Command, keys: string): Section[] {
  const context = command.bindIn ?? command.context;
  let next = own;
  for (const one of bindings) {
    if (one.command !== command.id || one.context !== context) continue;
    // Their own are taken out; the client's and a package's are unbound.
    next = rebound(next, one.context, one.keys, one.layer === 'own' ? undefined : null);
  }
  return rebound(next, context, keys, command.id);
}

/** The person's keymap with nothing of their own for `command`: their lines for it, and those that unbound what was bound to it. */
export function resetOf(own: Section[], unbound: Binding[], command: Command): Section[] {
  let next = own;
  for (const section of own) {
    for (const [keys, bound] of Object.entries(section.bindings)) {
      const unbinds = bound === null && unbound.some((one) => one.command === command.id && one.context === section.context && one.keys === keys);
      if (bound === command.id || unbinds) next = rebound(next, section.context, keys, undefined);
    }
  }
  return next;
}

/** Whether the person changed anything of `command`'s keys. */
const ownFor = (own: Section[], unbound: Binding[], command: Command) => JSON.stringify(resetOf(own, unbound, command)) !== JSON.stringify(own);

/** A clash in words: `Ctrl K, On a page: Search everything and Keyboard shortcuts; Keyboard shortcuts is heard.` */
function clashSaid(clash: Clash): string {
  const who = clash.commands.map(nameOf).join(' and ');
  const heard = clash.heard ? `${nameOf(clash.heard)} is heard.` : `${keysSaid(clash.keys)} waits for the keys that go on from it.`;
  return `${keysSaid(clash.keys)}, ${CONTEXT_NAMES[clash.context].toLowerCase()}: ${who}. ${heard}`;
}

/** The button that waits for keys to be pressed, and binds them. */
function Pressing({ command, onDone }: { command: Command; onDone: () => void }) {
  const box = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    box.current?.focus();
    // Heard before the keymap hears it, so that the keys pressed are bound and nothing they are bound to runs.
    const onKey = (event: KeyboardEvent) => {
      if (document.activeElement !== box.current) return;
      event.preventDefault();
      event.stopPropagation();
      if (event.key === 'Escape') return onDone();
      const press = pressOf(event);
      if (!press) return;
      const { bindings } = keymap.peek();
      void keepKeymap(changedTo(ownKeymap.peek(), bindings, command, portable(press, mac))).then(onDone);
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, []);
  return (
    <button ref={box} type="button" class="keys-pressing" data-takes-keys aria-label={`Press the keys for ${command.name}`} onFocusOut={onDone}>
      Press the keys… <span class="faint">Esc to leave them</span>
    </button>
  );
}

/** The person's own keymap as JSON, checked before it is kept. */
function KeymapWritten({ onClose }: { onClose: () => void }) {
  const [text, setText] = useState(() => JSON.stringify(ownKeymap.peek(), null, 2));
  const [said, setSaid] = useState<string | null>(null);
  const save = async () => {
    let parsed: unknown;
    try {
      parsed = JSON.parse(text);
    } catch (error) {
      return setSaid(`It is not JSON: ${error instanceof Error ? error.message : String(error)}`);
    }
    const checked = checkedKeymap(parsed);
    if ('error' in checked) return setSaid(checked.error);
    setSaid(null);
    if (await keepKeymap(checked.keymap)) onClose();
  };
  return (
    <div class="keys-written stack">
      <label class="faint" for="keymap-json">
        Your own lines over the client's keys: a list of sections, each a <code>context</code> and its <code>bindings</code> of keys to a command's id, or to <code>null</code> to unbind them.
      </label>
      <textarea id="keymap-json" class="keys-json" spellcheck={false} rows={10} value={text} onInput={(event) => setText(event.currentTarget.value)} />
      {said && (
        <p class="keys-refused" role="alert">
          {said}
        </p>
      )}
      <div class="row">
        <button class="primary" onClick={() => void save()}>
          Save keymap
        </button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
}

/** Every command with its keys, in System › Hotkeys. */
export function KeysPanel({ at }: { at?: { current: HTMLDivElement | null } }) {
  const [sought, setSought] = useState('');
  const [pressing, setPressing] = useState<string | null>(null);
  const [writing, setWriting] = useState(false);
  const { bindings, unbound } = keymap.value;
  const own = ownKeymap.value;
  const found = clashes(bindings, mac);
  const clashing = new Set(found.flatMap((clash) => clash.commands));
  // The client's, and those made of what there is (one for each workspace), each of which may be given keys too.
  const every = [...CLIENT_COMMANDS, ...madeCommands()];
  const shown = sought.trim() ? filtered(every, sought, []) : every;
  return (
    <div class="panel keys-panel" ref={at} id="settings-keys">
      <div class="panel-head">
        <h2>Hotkeys</h2>
        <span class="muted grow">every command, and the hotkeys that run it, in every browser</span>
        <button onClick={() => setWriting(!writing)} aria-expanded={writing}>
          Edit as JSON
        </button>
      </div>
      <div class="stack keys-body">
        {!writesKeymap() && <p class="faint">Kept in this page only: keeping keys with your account needs `themes:write`.</p>}
        <div class="keys-vim">
          <label>
            <input type="checkbox" role="switch" class="switch" checked={vimOn.value} onChange={(event) => void keepVim(event.currentTarget.checked)} />
            Vim mode
          </label>
          <span class="faint">
            Normal, Insert and Visual modes in a page and the message box; outside them j and k move the page and <code>:</code> lists the commands. Keys may be bound in its modes: <code>vim_normal</code>, <code>vim_visual</code>, <code>vim_insert</code> and <code>vim</code>.
          </span>
        </div>
        {found.length > 0 && (
          <div class="keys-clashes" role="status" aria-label="Clashes">
            <strong>Clashes</strong>
            {found.map((clash) => (
              <p key={`${clash.context} ${clash.keys} ${clash.commands.join()}`} class="keys-clash">
                {clashSaid(clash)}
              </p>
            ))}
          </div>
        )}
        {writing && <KeymapWritten onClose={() => setWriting(false)} />}
        <input type="search" class="keys-sought" placeholder="Find a command" aria-label="Find a command" value={sought} onInput={(event) => setSought(event.currentTarget.value)} />
        <div class="keys-list" role="list">
          {shown.map((command) => {
            const keys = boundTo(command.id, bindings);
            const changed = ownFor(own, unbound, command);
            return (
              <div key={command.id} class={classes('keys-line', clashing.has(command.id) && 'clashing')} role="listitem" data-command={command.id}>
                <span class="keys-what">
                  <span class="keys-name">{command.name}</span>
                  <span class="faint keys-id">
                    {command.id} · {CONTEXT_NAMES[command.context]}
                  </span>
                </span>
                <span class="keys-bound">
                  {pressing === command.id ? (
                    <Pressing command={command} onDone={() => setPressing(null)} />
                  ) : keys.length > 0 ? (
                    <KeyChoices all={keys.map((one) => one.keys)} />
                  ) : (
                    <span class="faint">no keys</span>
                  )}
                  {clashing.has(command.id) && <span class="badge keys-clash-mark">clash</span>}
                </span>
                <span class="keys-acts">
                  <button type="button" class="ghost" aria-label={`Change the keys of ${command.name}`} onClick={() => setPressing(command.id)}>
                    Change
                  </button>
                  {changed && (
                    <button type="button" class="ghost" aria-label={`Reset the keys of ${command.name}`} onClick={() => void keepKeymap(resetOf(own, unbound, command))}>
                      Reset
                    </button>
                  )}
                </span>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
