// The work of one project stopped, and started again (decision 0048): a line
// of the project's menu, the confirmation it asks where something is at work
// (`StopAsked`, mounted once by `app.tsx`), and what its page and its board
// say at their heads while it is stopped, with Start beside it.

import { signal } from '@preact/signals';
import { useLayoutEffect, useRef } from 'preact/hooks';
import type { Project } from '../api.ts';
import { attempt, me, meta, projects, toast } from '../store.ts';
import { covers } from '../holds.ts';
import { Modal } from '../ui.tsx';
import { when } from '../util.ts';
import type { AtWork, How } from '../workstopped.ts';
import { askedSaid, asksFirst, standing, startWork, stopWork, stoppedSaid } from '../workstopped.ts';
import type { Offered } from './rowmenu.tsx';
import { kindSign, signs } from './signs.tsx';

const holds = (scope: string): boolean => covers(me.value?.principal.scopes ?? [], scope, meta.value?.scopes ?? []);

/** The question being asked, and what answers it: a choice, or nothing for Cancel. */
const asking = signal<{ name: string; now: AtWork; answer: (how: How | null) => void } | null>(null);

function asked(name: string, now: AtWork): Promise<How | null> {
  return new Promise((resolve) => {
    asking.value?.answer(null);
    asking.value = {
      name,
      now,
      answer: (how) => {
        asking.value = null;
        resolve(how);
      },
    };
  });
}

const stop = async (project: Project) => {
  const now = await attempt(() => standing(project.id));
  if (!now) return;
  const how = asksFirst(now.at_work) ? await asked(project.name, now.at_work) : 'terminate';
  if (!how) return;
  const said = await attempt(() => stopWork(project.id, how));
  if (said) toast(said.said ?? `The work of ${project.name} is being stopped. ${how === 'safe' ? 'What is at work finishes first.' : 'What it has in hand is kept.'}`);
};

const start = async (project: Project) => {
  const said = await attempt(() => startWork(project.id));
  if (said) toast(`The work of ${project.name} goes on.`);
};

/** Stop work, or Start work, for whoever may. */
export const workLines = (project: Project): Offered[] => {
  if (project.stopped) return holds('projects:start') ? [{ label: 'Start work', mark: <span class="glyph">{kindSign('run')}</span>, act: () => void start(project) }] : [];
  return holds('projects:stop') ? [{ label: 'Stop work', mark: signs.stop(), act: () => void stop(project) }] : [];
};

/** The confirmation, while one is asked: terminate, safe stop, or Cancel by Escape. */
export function StopAsked() {
  const now = asking.value;
  const safe = useRef<HTMLButtonElement>(null);
  // The keyboard on the gentler choice, so that Enter never cuts anything.
  useLayoutEffect(() => safe.current?.focus({ preventScroll: true }), [now]);
  if (!now) return null;
  const { title, lines } = askedSaid(now.name, now.now);
  return (
    <Modal onClose={() => now.answer(null)}>
      <div class="stack stop-asked" role="alertdialog" aria-label={title}>
        <h2>{title}</h2>
        {lines.map((line) => (
          <p key={line}>{line}</p>
        ))}
        <p class="muted">Either way nothing new begins, and Start goes on from where it was.</p>
        <div class="row modal-foot">
          <button type="button" onClick={() => now.answer(null)}>
            Cancel
          </button>
          <button type="button" class="danger" onClick={() => now.answer('terminate')}>
            Terminate all processes
          </button>
          <button type="button" class="primary" ref={safe} onClick={() => now.answer('safe')}>
            Safe stop (let agents finish their last task)
          </button>
        </div>
      </div>
    </Modal>
  );
}

/** What the head of a page of a project says while its work is stopped; nothing while it goes on. */
export function WorkIsStopped({ project }: { project: string }) {
  const one = projects.value.find((each) => each.id === project);
  if (!one?.stopped) return null;
  return (
    <span class="work-stopped" role="status">
      <span>{stoppedSaid(one.stopped, (ms) => when(ms))}</span>
      {holds('projects:start') && (
        <button type="button" onClick={() => void start(one)}>
          Start
        </button>
      )}
    </span>
  );
}
