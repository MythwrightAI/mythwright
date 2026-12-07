// What is drawn of something taken off a message and of a file of a
// project that went (`unattached.ts`, card 1067): Remove from this message,
// in the message's menu (`TakeOffMenu`, among its actions) and on each line
// of the Tools panel's Media and Files (`RemoveFromMessage`); the lines a
// message keeps of what was taken off it (`TakenOff`); and where a file
// that went is, with Restore for whoever may give it back (`GoneNote`).

import { useEffect, useRef, useState } from 'preact/hooks';
import type { Attachment, Message } from '../api.ts';
import { goneSaid, seenOf } from '../posted.ts';
import { attempt, channels, me, toast } from '../store.ts';
import { restore } from '../trash.ts';
import type { Removed } from '../unattached.ts';
import { filesMoved, mayUnattach, removedSaid, unattach, unattachedSaid } from '../unattached.ts';
import { classes, when } from '../util.ts';
import { Popover } from './popover.tsx';
import { signs } from './signs.tsx';
import { saidDeleted } from './trash.tsx';

/** Whether whoever is signed in may take something off `message`. */
export function mayTakeOff(message: Pick<Message, 'channel' | 'author'>): boolean {
  const who = me.value;
  const channel = channels.value.find((one) => one.id === message.channel);
  return mayUnattach(channel, message, who ? { actor: who.actor, scopes: who.principal.scopes } : null);
}

/** Takes `one` off `message`, and says so: a file of a project stays where it is; a copy is in the Trash, with Undo. */
export async function takeOff(message: string, one: Attachment): Promise<void> {
  const done = await attempt(() => unattach(message, one.id));
  if (!done) return;
  if (one.file) toast(unattachedSaid({ name: one.name, file: one.file }));
  else saidDeleted(done, one.name);
}

/**
 * Something attached as the reader may see it now: a file of a project is read for them where the daemon has not
 * said yet what it is (one that came by what was said of it), and again as files go into the Trash and come back.
 */
export function useSeen(one: Attachment): Attachment {
  const [seen, setSeen] = useState<Attachment>(one);
  const moved = filesMoved.value;
  const first = useRef(moved);
  useEffect(() => {
    setSeen(one);
    if (!one.file || (one.file.state && moved === first.current)) return;
    let stale = false;
    seenOf(one.id).then(
      (now) => !stale && setSeen(now),
      () => {},
    );
    return () => {
      stale = true;
    };
  }, [one.id, one.file?.project, one.file?.path, one.file?.state, moved]);
  return seen;
}

/** Restore, for a file of a project that is in the Trash, where the reader may give it back: nothing otherwise. */
export function Restore({ one }: { one: Attachment }) {
  const [busy, setBusy] = useState(false);
  const file = one.file;
  if (!file?.trash || !file.restores) return null;
  const back = async () => {
    setBusy(true);
    const given = await attempt(() => restore(file.trash!));
    setBusy(false);
    if (given) toast(given.said ?? `${one.name} is back where it was.`);
  };
  return (
    <button class="ghost link gone-restore" disabled={busy} title={`Give ${file.path} back to ${file.project} from the Trash`} onClick={() => void back()}>
      Restore
    </button>
  );
}

/** Where a file of a project that went is, and Restore where it is in the Trash and the reader may give it back. */
export function GoneNote({ one }: { one: Attachment }) {
  if (!one.file) return null;
  return (
    <span class="gone-note">
      <span class="faint">{goneSaid(one.file)}</span>
      <Restore one={one} />
    </span>
  );
}

/** Remove from this message, on a line of the Tools panel: for whoever may change the message. */
export function RemoveFromMessage({ message, one }: { message: Message; one: Attachment }) {
  if (!mayTakeOff(message)) return null;
  return (
    <button
      class="ghost icon unattach"
      aria-label={`Remove ${one.name} from this message`}
      title={one.file ? 'Remove from this message: the file stays in its project' : 'Remove from this message: it goes to the Trash'}
      onClick={(event) => {
        event.stopPropagation();
        void takeOff(message.id, one);
      }}
    >
      {signs.cross()}
    </button>
  );
}

/** What a message keeps of what was taken off it, a line each: what, by whom and when. */
export function TakenOff({ removed }: { removed: Removed[] }) {
  if (removed.length === 0) return null;
  return (
    <div class="taken-off">
      {removed.map((one) => (
        <div key={one.id} class="taken-off-line faint">
          {signs.cross()} {removedSaid(one)} · {when(one.at)}
        </div>
      ))}
    </div>
  );
}

/** Among a message's actions, for whoever may change it while it carries something: a menu of Remove from this message, a line for each. */
export function TakeOffMenu({ message, used }: { message: Message; used?: () => void }) {
  const opener = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const attached = message.attachments ?? [];
  if (attached.length === 0 || !mayTakeOff(message)) return null;
  return (
    <>
      <button ref={opener} class={classes('ghost icon', open && 'on')} data-act="more" aria-label="More actions" aria-haspopup="menu" aria-expanded={open} title="More actions" onClick={() => setOpen(!open)}>
        {signs.dots()}
      </button>
      {open && (
        <Popover opener={opener} label="What can be done with this message" class="message-menu" onClose={() => setOpen(false)}>
          <div role="menu" aria-label="What can be done with this message">
            {attached.map((one) => (
              <button
                key={one.id}
                role="menuitem"
                class="ghost message-menu-line"
                onClick={() => {
                  setOpen(false);
                  used?.();
                  void takeOff(message.id, one);
                }}
              >
                {signs.cross()}
                <span class="message-menu-words">
                  <span>Remove from this message</span>
                  <span class="faint truncate">{one.name}</span>
                </span>
              </button>
            ))}
          </div>
        </Popover>
      )}
    </>
  );
}
