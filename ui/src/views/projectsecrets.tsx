// A project's secrets, always reached from the project (card 939; the owner, 2026-12-04, on a project's page: "i dont
// see a place to put the key"). A project keeps its secrets per environment (`docs/working/projects.md`): the line
// Secrets of its gear and of its menu in the side panel opens its Environments page with an environment in the drawer
// at its Secrets (`envdrawer.tsx`). Where it has none, it says so and makes one, `dev` unless named otherwise, in one
// step, then opens it there. No second store: an environment's secrets are sealed and never read back, set only by
// whoever holds `environments:secrets` (`docs/working/security.md`, *Secrets*).

import { showSettings } from '../settingsshown.ts';
import { signal } from '@preact/signals';
import { useEffect, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import { environmentsOf, readEnvironments } from '../envsheld.ts';
import { mayOf, nameRefused } from '../projectenvs.ts';
import { me, openTab, projects } from '../store.ts';
import { Modal } from '../ui.tsx';
import { asking, openEnvironment, openedEnvironment } from './envdrawer.tsx';
import type { OpenedAt } from './envdrawer.tsx';
import type { Offered } from './grouped.tsx';
import { managesSecrets } from './secrets.tsx';
import { signs } from './signs.tsx';
import { active, tabs } from '../store.ts';
import { tabKey } from '../tab.ts';

/** A project with no environment asked to make its first, to keep secrets in; and whether a secret is then to be set. */
const firstAsked = signal<{ project: string; at: OpenedAt } | null>(null);

/** The environment its secrets are opened in: `dev` where it has one, else the first. */
const chosenOf = (names: string[]): string | undefined => (names.includes('dev') ? 'dev' : names[0]);

/** Opens a project's secrets: its Environments page, an environment at its Secrets; where it has none, asks to make one. */
export async function openProjectSecrets(project: string, at: OpenedAt = 'secrets'): Promise<void> {
  if (environmentsOf.peek()[project] === undefined) await readEnvironments(project);
  const chosen = chosenOf((environmentsOf.peek()[project] ?? []).map((one) => one.name));
  if (!chosen) {
    firstAsked.value = { project, at };
    return;
  }
  openTab({ kind: 'environments', project });
  openEnvironment(project, chosen, at);
}

/** The factory's Secrets page asked to begin with "Add a secret" (the palette's Add a secret, `secrets.tsx`). */
export const factoryAdding = signal(false);

/** The environment in view, where one is: open in the drawer, or the first of the project whose Environments page shows. */
function environmentInView(): { project: string; name?: string } | null {
  const opened = openedEnvironment();
  if (opened) return opened;
  const tab = tabs.value.find((one) => tabKey(one) === active.value);
  if (tab?.kind !== 'environments' || (environmentsOf.peek()[tab.project]?.length ?? 0) === 0) return null;
  return { project: tab.project };
}

/**
 * The palette's Open secrets and Add a secret (card 939): the environment's in view, where one is; else the factory's,
 * for whoever manages them. Says whether it did anything.
 */
export function openSecrets(add: boolean): boolean {
  const place: OpenedAt = add ? 'add' : 'secrets';
  const inView = environmentInView();
  if (inView?.name) {
    openTab({ kind: 'environments', project: inView.project });
    openEnvironment(inView.project, inView.name, place);
    return true;
  }
  if (inView) {
    void openProjectSecrets(inView.project, place);
    return true;
  }
  if (!managesSecrets()) return false;
  if (add) factoryAdding.value = true;
  // The factory's own, in Settings at its Secrets (card 984): where a link and the palette land alike.
  showSettings('secrets');
  return true;
}

/** Whether the palette offers them: to whoever manages the factory's, or where an environment is in view. */
export const offersSecrets = (): boolean => managesSecrets() || environmentInView() !== null;

/** The line Secrets, for a project's gear and its menu in the side panel: offered only to whoever may set an
 * environment's secrets (`environments:secrets`), so nobody is offered a door that would refuse them. */
export function secretsLine(project: string): Offered[] {
  if (!mayOf(me.value?.principal.scopes ?? []).secrets) return [];
  const known = environmentsOf.value[project];
  const hint = known === undefined ? undefined : known.length === 0 ? 'none kept yet' : `in ${chosenOf(known.map((one) => one.name))}`;
  return [{ label: 'Secrets', hint, mark: <span class="glyph">{signs.lock(13)}</span>, act: () => void openProjectSecrets(project) }];
}

/** Asked where a project has no environment: it keeps its secrets per environment, and the first is made here in one step. */
export function FirstEnvironment() {
  const asked = firstAsked.value;
  const [name, setName] = useState('dev');
  const box = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (!asked) return;
    setName('dev');
    requestAnimationFrame(() => box.current?.select());
  }, [asked?.project]);
  if (!asked) return null;
  const close = () => (firstAsked.value = null);
  const may = mayOf(me.value?.principal.scopes ?? []);
  const called = projects.value.find((one) => one.id === asked.project)?.name ?? asked.project;
  const wrong = name === '' ? null : nameRefused(name);
  const make = async (event: Event) => {
    event.preventDefault();
    if (name === '' || wrong) return;
    const made = await asking(() => call('POST', `/projects/${encodeURIComponent(asked.project)}/environments`, { name }), `${name} is made.`);
    if (!made) return;
    await readEnvironments(asked.project);
    close();
    openTab({ kind: 'environments', project: asked.project });
    openEnvironment(asked.project, name, asked.at);
  };
  return (
    <Modal onClose={close}>
      <form class="stack first-environment" onSubmit={(event) => void make(event)}>
        <h2>Secrets of {called}</h2>
        <p class="muted">
          A project keeps its secrets per environment, so that what a program is handed in one is not what it is handed in another. {called} has no
          environment yet.
        </p>
        {may.change ? (
          <>
            <label class="envs-field">
              <span>Make an environment called</span>
              <input ref={box} value={name} spellcheck={false} autocomplete="off" aria-label="Its name" onInput={(event) => setName(event.currentTarget.value)} />
              <span class={wrong ? 'error-text' : 'faint'}>{wrong ?? 'Lowercase letters, digits and -, such as dev or staging.'}</span>
            </label>
            <div class="row modal-foot">
              <button type="button" onClick={close}>
                Cancel
              </button>
              <button class="primary" type="submit" disabled={name === '' || !!wrong}>
                Make it and open its secrets
              </button>
            </div>
          </>
        ) : (
          <>
            <p class="faint">Making one takes writing the project's files, running commands and using what the factory keeps secret: whoever holds those makes it.</p>
            <div class="row modal-foot">
              <button type="button" onClick={close}>
                Close
              </button>
            </div>
          </>
        )}
      </form>
    </Modal>
  );
}
