// Trusting a project, and taking that back, for whoever manages the
// factory (`trusting.ts`), behind one question that says what it does,
// drawn once by the frame (`TrustAsked`). It is asked from the gear of
// the project's page (`ProjectActs`), from the project's menu in the side
// panel (`trustLines`), and from the mark that says a project is not
// trusted in its row there (`TrustMark`), which is a button for whoever
// may trust it and a plain mark for anybody else, saying who may.
//
// The daemon trusts it and says so (`project.trusted`,
// `project.untrusted`), and every page follows that by reading the
// projects again (`store.ts`): the mark that says a project is not
// trusted, here and in the side panel, goes or comes back with nothing
// read by hand. What the daemon refuses is said in its own sentence where
// it was asked, and the question stays.

import { signal } from '@preact/signals';
import { useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { Project } from '../api.ts';
import { me, projects, toast } from '../store.ts';
import { trusting, type Trusting } from '../trusting.ts';
import { Modal } from '../ui.tsx';
import { PageActs } from './pagehead.tsx';
import type { Lines } from './pagehead.tsx';
import type { Offered } from './rowmenu.tsx';
import { signs } from './signs.tsx';

/** Trusts a project, or takes that back. */
const trust = (id: string, trusted: boolean) => call<unknown>('POST', `/projects/${encodeURIComponent(id)}/trust`, { trusted });

/** The project being asked about, and what is asked, until it is answered or put away. */
const trustAsked = signal<{ id: string; asked: Trusting } | null>(null);

/** What trusting `project`, or taking that back, is for whoever reads the page: nothing for whoever may not. */
const offeredFor = (project: Pick<Project, 'name' | 'trusted'>) => trusting(project, me.value?.principal.scopes ?? []);

/** The line of a project's menu that trusts it or takes that back, for whoever may. */
export function trustLines(project: Project): Offered[] {
  const offered = offeredFor(project);
  return offered ? [{ label: offered.line, mark: signs.shield(), act: () => (trustAsked.value = { id: project.id, asked: offered }) }] : [];
}

/**
 * The mark that says a project is not trusted, at the end of its row in the side panel: for whoever may trust it, a
 * button that asks the question; for anybody else a plain mark, whose words say who may.
 */
export function TrustMark({ project }: { project: string }) {
  const found = projects.value.find((one) => one.id === project);
  if (!found || found.trusted !== false) return null;
  const offered = offeredFor(found);
  if (!offered) {
    const why = `${found.name} was made of a folder that was already there, and is not trusted. Only somebody who manages this factory may trust it.`;
    return (
      <span class="badge plain warning not-trusted brief" title={why} aria-label={why}>
        not trusted
      </span>
    );
  }
  return (
    <button
      type="button"
      class="badge plain warning not-trusted brief trust-mark"
      title={`${found.name} is not trusted. Trust it…`}
      aria-label={`${found.name} is not trusted. Trust it…`}
      onClick={() => (trustAsked.value = { id: found.id, asked: offered })}
    >
      not trusted
    </button>
  );
}

/** `more` is what else the page's gear has, before the line that trusts. */
export function ProjectActs({ id, more }: { id: string; more?: () => Lines }) {
  const project = projects.value.find((one) => one.id === id);
  const lines = (): Lines => [...(more?.() ?? []), ...(project ? trustLines(project) : [])];
  return <PageActs tab={{ kind: 'project', id }} menu={lines} last />;
}

/** The question, while it is asked: drawn once, by the frame. */
export function TrustAsked() {
  const now = trustAsked.value;
  if (!now) return null;
  return <Asked key={`${now.id}/${now.asked.to}`} id={now.id} asked={now.asked} onClose={() => (trustAsked.value = null)} />;
}

function Asked({ id, asked, onClose }: { id: string; asked: Trusting; onClose: () => void }) {
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const yes = async () => {
    if (busy) return;
    setBusy(true);
    setError('');
    try {
      await trust(id, asked.to);
      toast(asked.done);
      onClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };
  return (
    <Modal onClose={onClose}>
      <div class="stack trust-asked" data-to={asked.to ? 'trusted' : 'untrusted'}>
        <h2>{asked.asks}</h2>
        <p style="margin:0">{asked.says}</p>
        {error && <p class="error-text">{error}</p>}
        <div class="row modal-foot">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button type="button" class="primary" disabled={busy} onClick={() => void yes()}>
            {asked.button}
          </button>
        </div>
      </div>
    </Modal>
  );
}
