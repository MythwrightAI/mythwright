// The keys the client answers to, in a panel over the page: asked for with
// Ctrl (or ⌘), Shift and `/`. Drawn from the keymap (`keymapkept.ts`), the
// person's own keys and a package's among the client's, so it is never out
// of date: each context, and each command bound there with its keys; then
// the keys a box answers as it is typed in, which are no commands.

import { BOX_KEYS } from '../commandspecs.ts';
import { CLIENT_COMMANDS } from '../commandlist.ts';
import { CONTEXT_NAMES, CONTEXTS } from '../commands.ts';
import { shortcutsOpen } from '../store.ts';
import { Modal } from '../ui.tsx';
import { boundTo, KeyCaps } from './keycaps.tsx';

export function Shortcuts() {
  const sections = CONTEXTS.map((context) => ({
    title: CONTEXT_NAMES[context],
    rows: CLIENT_COMMANDS.map((command) => ({ does: command.name, keys: boundTo(command.id).filter((one) => one.context === context).map((one) => one.keys) })).filter((row) => row.keys.length > 0),
  }));
  return (
    <Modal wide onClose={() => (shortcutsOpen.value = false)}>
      <div class="shortcuts-head">Keyboard shortcuts</div>
      <div class="shortcuts">
        {[...sections, ...BOX_KEYS.map((section) => ({ title: section.title, rows: section.rows.map((row) => ({ does: row.does, keys: [row.keys] })) }))]
          .filter((section) => section.rows.length > 0)
          .map((section) => (
            <section key={section.title}>
              <h3>{section.title}</h3>
              {section.rows.map((row) => (
                <div key={row.does} class="shortcut">
                  <span>{row.does}</span>
                  <span class="keys-all">
                    {row.keys.map((keys) => (
                      <KeyCaps key={keys} keys={keys} />
                    ))}
                  </span>
                </div>
              ))}
            </section>
          ))}
      </div>
      <div class="palette-foot">
        <span class="grow">Keys held together are side by side. Settings › Keys changes them; Ctrl Shift P lists every command.</span>
        <span class="kbd">Esc</span>
        <span>close</span>
      </div>
    </Modal>
  );
}
