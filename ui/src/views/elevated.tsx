// Elevated access in the client (`elevate.ts`, `people::elevated`): the
// dialog that asks somebody to confirm it's them when something they did
// was refused for want of it, the quiet line at the foot of the side panel
// while it lasts, with End; and in Settings how long it lasts and the
// record of it, a plain table.
//
// Everything here is drawn in the page's neutral colours: elevation is a
// state somebody is in for a few minutes, not an alarm.

import { toClipboard } from '../clipboard.ts';
import { useEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { spaceAsked } from '../spaced.ts';
import { asking, elevating, elevation as routes, endedSaid, indicated, lasts, now, provedSaid } from '../elevate.ts';
import type { KeptElevation } from '../elevate.ts';
import type { Asked } from '../elevate.ts';
import { attempt, me, meta, refreshChannels, toast } from '../store.ts';
import { Modal, useEvents } from '../ui.tsx';
import { when } from '../util.ts';
import { Cardable } from './cardable.tsx';

/** What this session holds and until when, read again: after it began or ended, here or from a terminal. */
async function readAgain(): Promise<void> {
  const read = await api.me().catch(() => null);
  if (!read) return;
  const was = !!me.value?.elevation;
  me.value = read;
  // What is listed is what may be read: kept channels one is not in come and go with it.
  if (was !== !!read.elevation) await refreshChannels().catch(() => {});
}

// A refusal for want of elevated access waits here on the person; another
// asked meanwhile waits on the same answer.
let waiting: Promise<boolean> | null = null;
elevating.confirm = (said: string, why: string) => {
  if (waiting) return waiting;
  waiting = new Promise<boolean>((settle) => {
    asking.value = {
      said,
      why,
      settle: (confirmed) => {
        asking.value = null;
        waiting = null;
        settle(confirmed);
      },
    };
  });
  return waiting;
};

/** Elevates this session now, without anything refused first: what reading a kept channel one is not in asks. */
export async function elevateNow(): Promise<void> {
  if (lasts(me.value?.elevation, Date.now())) return;
  if (await elevating.confirm('', 'asked from the page')) toast('Elevated access confirmed.');
}

/** Mounted once, beside the page: the dialog where something waits on it, and the page's clock moved on while elevated. */
export function ElevationAsk() {
  const elevation = me.value?.elevation;
  // Heard from wherever it began or ended (a terminal answering a code, its minutes running out).
  useEvents(['identity.elevation.began', 'identity.elevation.ended'], () => void readAgain(), []);
  useEffect(() => {
    if (!elevation) return;
    now.value = Date.now();
    const tick = window.setInterval(() => (now.value = Date.now()), 15_000);
    // Read again as its minutes run out, which is when the daemon ends it.
    const ends = window.setTimeout(() => void readAgain(), Math.max(0, elevation.until - Date.now()) + 500);
    return () => {
      window.clearInterval(tick);
      window.clearTimeout(ends);
    };
  }, [elevation?.id, elevation?.until]);
  const asked = asking.value;
  return asked ? <Confirm asked={asked} /> : null;
}

function Confirm({ asked }: { asked: Asked }) {
  const hasPassword = !!me.value?.password;
  const [how, setHow] = useState<'password' | 'terminal'>(hasPassword ? 'password' : 'terminal');
  const [password, setPassword] = useState('');
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  const [code, setCode] = useState<{ code: string; cli: string } | null>(null);
  const box = useRef<HTMLInputElement>(null);
  const cancel = () => asked.settle(false);
  useEffect(() => {
    if (how === 'password') box.current?.focus();
  }, [how]);
  // A code for a terminal on this machine to answer, asked once the terminal is the way chosen.
  useEffect(() => {
    if (how !== 'terminal' || code) return;
    void routes
      .asked(asked.why)
      .then((made) => setCode({ code: made.code, cli: made.cli }))
      .catch((err) => setWrong(err instanceof Error ? err.message : String(err)));
  }, [how]);
  // Answered from the terminal: this page's session is elevated, which the event that says so brings.
  useEffect(() => {
    if (lasts(me.value?.elevation, Date.now())) asked.settle(true);
  }, [me.value?.elevation?.id]);
  const confirm = async (event: Event) => {
    event.preventDefault();
    if (!password) return;
    setBusy(true);
    setWrong('');
    try {
      await routes.withPassword({ password, why: asked.why });
      await readAgain();
      asked.settle(true);
    } catch (err) {
      setWrong(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };
  const [lasting, setLasting] = useState<number | null>(null);
  useEffect(() => {
    void routes
      .minutes()
      .then((said) => setLasting(said.minutes))
      .catch(() => {});
  }, []);
  const minutes = lasting === null ? 'a few minutes' : `${lasting} minute${lasting === 1 ? '' : 's'}`;
  const command = code ? `${code.cli} elevate ${code.code}` : '';
  return (
    <Modal onClose={cancel} class="elevate-ask">
      <form class="stack" onSubmit={(event) => void confirm(event)}>
        <h2>Confirm it's you</h2>
        <p class="muted">
          This needs elevated access, which lasts {minutes} once you confirm.
        </p>
        {how === 'password' ? (
          <label class="field">
            <span>Password</span>
            <input ref={box} type="password" autocomplete="current-password" value={password} onInput={(event) => setPassword(event.currentTarget.value)} />
          </label>
        ) : (
          <div class="stack elevate-terminal">
            <span class="muted">In a terminal on this machine, run:</span>
            {code ? (
              <code class="code-box" onClick={() => void toClipboard(command).then(() => toast('Copied.'), () => toast('It could not be copied here: select it and copy it.', true))}>
                {command}
              </code>
            ) : (
              <span class="faint">Asking for a code…</span>
            )}
            <span class="faint">This waits here until it is done.</span>
          </div>
        )}
        {wrong && <p class="error-text">{wrong}</p>}
        <div class="row modal-foot">
          {hasPassword && (
            <button type="button" class="ghost" onClick={() => setHow(how === 'password' ? 'terminal' : 'password')}>
              {how === 'password' ? 'Use a terminal instead' : 'Use your password'}
            </button>
          )}
          <span class="grow" />
          <button type="button" onClick={cancel}>
            Cancel
          </button>
          {how === 'password' && (
            <button type="submit" disabled={busy || !password}>
              Confirm
            </button>
          )}
        </div>
      </form>
    </Modal>
  );
}

/** The quiet line at the foot of the side panel while elevated: how long is left, and End. */
export function Elevated() {
  const elevation = me.value?.elevation;
  const at = now.value;
  if (!lasts(elevation, at)) return null;
  const end = async () => {
    if ((await attempt(() => routes.end())) === undefined) return;
    await readAgain();
  };
  return (
    <div class="elevated-line" role="status" title={`Elevated access, confirmed by ${provedSaid(elevation.proved)}; it ends ${when(elevation.until)}`}>
      <span class="grow truncate">{indicated(elevation.until, at)}</span>
      <button class="ghost elevated-end" onClick={() => void end()}>
        End
      </button>
    </div>
  );
}

/** Settings: how long elevated access lasts, and the record of it, a plain table. */
export function ElevationPanel() {
  const who = me.value!;
  const admin = who.principal.scopes.includes('admin');
  const [minutes, setMinutes] = useState<{ minutes: number; fewest: number; most: number } | null>(null);
  const [kept, setKept] = useState<KeptElevation[] | null>(null);
  const [all, setAll] = useState(admin);
  const space = spaceAsked();
  const read = () => {
    void routes
      .minutes()
      .then(setMinutes)
      .catch(() => {});
    // What was done of the current workspace's projects and of none (card 1058): the daemon answers those alone.
    void routes
      .record(all, space)
      .then((said) => setKept(said.elevations))
      .catch(() => setKept([]));
  };
  useEffect(read, [all, space]);
  useEvents(['identity.elevation.began', 'identity.elevation.ended', 'identity.elevation.minutes'], read, [all, space]);
  const say = async (asked: number) => {
    if (!minutes || asked === minutes.minutes) return;
    if ((await attempt(() => routes.sayMinutes(asked))) !== undefined) read();
  };
  return (
    <div class="panel elevation-panel">
      <div class="panel-head">
        <h2 class="grow">Elevated access</h2>
        {admin && (
          <label class="row">
            <input type="checkbox" checked={all} onChange={(event) => setAll(event.currentTarget.checked)} />
            <span class="muted">Everyone's</span>
          </label>
        )}
      </div>
      <div class="stack" style="padding:14px">
        <p class="muted">
          Deleting for good, changing what somebody holds, letting an agent past its wall and reading a kept channel you are not in each ask you to confirm
          it's you first. It lasts a few minutes, and a key, an agent or a blueprint never holds it. From a terminal on this machine,{' '}
          <code>{meta.value?.cli} elevate</code>.
        </p>
        {minutes && (
          <label class="row">
            <span>Lasts</span>
            <select disabled={!admin} value={String(minutes.minutes)} onChange={(event) => void say(Number(event.currentTarget.value))}>
              {[1, 2, 5, 10, 15, 30, 60]
                .filter((one) => one >= minutes.fewest && one <= minutes.most)
                .concat([minutes.minutes])
                .filter((one, at, list) => list.indexOf(one) === at)
                .sort((a, b) => a - b)
                .map((one) => (
                  <option key={one} value={String(one)}>
                    {one} minute{one === 1 ? '' : 's'}
                  </option>
                ))}
            </select>
          </label>
        )}
        <h3>Audit log</h3>
        {kept && kept.length === 0 && <p class="faint">Nobody has been elevated yet.</p>}
        {kept && kept.length > 0 && (
          <Cardable at={640}>
            <table class="audit-log">
              <thead>
                <tr>
                  <th>When</th>
                  <th>Who</th>
                  <th>Confirmed by</th>
                  <th>Ended</th>
                  <th>What was done</th>
                </tr>
              </thead>
              <tbody>
                {kept.map((one) => (
                  <tr key={one.id}>
                    <td>{when(one.began)}</td>
                    <td>{one.name}</td>
                    <td>{provedSaid(one.proved)}</td>
                    <td>{one.ended ? endedSaid(one.how) : 'still elevated'}</td>
                    <td>
                      {one.did.length === 0 ? (
                        <span class="faint">{one.why ?? 'nothing'}</span>
                      ) : (
                        one.did.map((did, at) => (
                          <div key={at} class="audit-did">
                            <code>
                              {did.method} {did.path}
                            </code>{' '}
                            <span class="faint">{did.status}</span>
                          </div>
                        ))
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </Cardable>
        )}
      </div>
    </div>
  );
}
