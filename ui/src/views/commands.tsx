// The palette of commands, over the page: Ctrl (or ⌘), Shift and P, or F1,
// as an editor has it. What is typed finds the commands that apply where
// the keyboard was as it opened, by their names and their ids, each with
// its keys; those run lately come first. Up and Down mark one, Enter runs
// it on what had the keyboard (the words chosen, the card, the page), which
// is given the keyboard back first; Escape gives it back with nothing run.
// It finds commands and nothing else: Search everything (Ctrl and K) finds
// things.

import { useEffect, useRef, useState } from 'preact/hooks';
import { commandsOpen, CLIENT_COMMANDS, madeCommands, runCommand } from '../commandlist.ts';
import type { Command, On } from '../commandlist.ts';
import { filtered } from '../commands.ts';
import { answerOf } from '../answering.ts';
import { ran, recent } from '../keymapkept.ts';
import { toast } from '../store.ts';
import { Modal, useFocus } from '../ui.tsx';
import { boundTo, KeyCaps } from './keycaps.tsx';

/** The commands offered where the keyboard was: those whose context applied there, and that are offered to whoever is signed in. */
function offeredOn(on: On): Command[] {
  return [...CLIENT_COMMANDS, ...madeCommands()].filter((command) => command.id !== 'palette.show' && on.here.has(command.context) && command.offered?.() !== false);
}

/** Gives the keyboard back to what had it as the palette opened. */
function giveBack(on: On): void {
  const box = answerOf(on.el);
  if (box?.focus) box.focus();
  else if (on.el instanceof HTMLElement && on.el.isConnected) on.el.focus();
}

export function Commands() {
  const on = commandsOpen.value!;
  const [text, setText] = useState('');
  const [chosen, setChosen] = useState(0);
  const input = useFocus<HTMLInputElement>();
  const list = useRef<HTMLDivElement>(null);
  const shown = filtered(offeredOn(on), text, recent.value);
  const marked = Math.min(chosen, Math.max(shown.length - 1, 0));
  useEffect(() => list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }), [marked]);

  const close = () => {
    commandsOpen.value = null;
    giveBack(on);
  };
  const run = (command: Command) => {
    commandsOpen.value = null;
    ran(command.id);
    // What it acts on has the keyboard again first, as it had it when the key would have been pressed.
    giveBack(on);
    if (!runCommand(command.id, on)) toast(`${command.name} has nothing to do here.`);
  };
  const onKey = (event: KeyboardEvent) => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      if (shown.length > 0) setChosen((marked + (event.key === 'ArrowDown' ? 1 : -1) + shown.length) % shown.length);
    } else if (event.key === 'Enter' && !event.isComposing) {
      event.preventDefault();
      const command = shown[marked];
      if (command) run(command);
    }
  };

  return (
    <Modal wide class="search-dialog commands-dialog" onClose={close}>
      <input
        ref={input}
        class="palette-input"
        value={text}
        placeholder="Type a command"
        aria-label="Command"
        role="combobox"
        aria-expanded="true"
        aria-controls="command-list"
        aria-activedescendant={shown[marked] ? `command-${shown[marked]!.id}` : undefined}
        onInput={(event) => {
          setText(event.currentTarget.value);
          setChosen(0);
        }}
        onKeyDown={onKey}
      />
      <div class="palette-results command-list" id="command-list" ref={list} role="listbox" aria-label="Commands">
        {shown.length === 0 && <div class="empty hits-none">No command here matches that.</div>}
        {shown.map((command, nth) => {
          const keys = boundTo(command.id).filter((one) => on.here.has(one.context))[0];
          return (
            <button
              key={command.id}
              id={`command-${command.id}`}
              type="button"
              class="command-line"
              role="option"
              tabIndex={-1}
              aria-selected={nth === marked}
              data-command={command.id}
              onMouseMove={() => setChosen(nth)}
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => run(command)}
            >
              <span class="command-name truncate">{command.name}</span>
              <span class="command-id faint truncate">{command.id}</span>
              {keys && <KeyCaps keys={keys.keys} />}
            </button>
          );
        })}
      </div>
      <div class="palette-foot">
        <span class="grow">Commands that apply where the keyboard is. Search everything is Ctrl K.</span>
        <span class="kbd">↵</span>
        <span>run</span>
        <span class="kbd">Esc</span>
        <span>close</span>
      </div>
    </Modal>
  );
}
