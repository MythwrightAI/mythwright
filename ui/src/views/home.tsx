// The start page: a search of everything, where things stand, and the next thing worth doing. A new tab is one too
// (`blanktab.ts`), which is why the search is at its top.

import { useState } from 'preact/hooks';
import { api } from '../api.ts';
import { showAbout } from '../aboutshown.ts';
import { agentsTable, hasRealAgent, whatNext } from '../next.ts';
import type { Next } from '../next.ts';
import { agents, asking, channels, collections, meta, openTab, projects, providers, side, toast, used } from '../store.ts';
import { giveBoard } from './giveboard.tsx';
import { StartSearch } from './startsearch.tsx';

/** The start page that is tab `at`. */
export function Home({ at }: { at: string }) {
  const firstChannel = channels.value.find((one) => !one.conversation);
  const anyAgent = agents.value.some((slot) => slot.active);
  // The factory's own projects (its parts, and the notes on them) are not what its first steps are about.
  const own = meta.value?.own_projects ?? [];
  const firstProject = projects.value.find((one) => !own.includes(one.id));
  // What runs in it, by name whatever version: kept current by what instances say, not by asking again on a timer.
  const runs = new Set(firstProject ? (used.value[firstProject.id]?.applied ?? []) : []);
  const [giving, setGiving] = useState(false);
  const steps: { done: boolean; title: string; detail: string; go?: () => void; action?: string }[] = [
    {
      done: Boolean(firstChannel),
      title: 'Create a channel',
      detail: 'Channels are where people and agents talk.',
      go: () => (asking.value = 'channel'),
      action: 'Create one',
    },
    {
      done: anyAgent,
      title: 'Add an agent',
      detail: 'An agent joins a channel from a slot, with its own credential and permissions.',
      go: firstChannel && (() => openTab({ kind: 'channel', id: firstChannel.id })),
      action: 'Open the channel',
    },
    {
      done: Boolean(firstProject),
      title: 'Ask the agent to set up a project',
      detail:
        'For example: "set up a new project called Shop". It appears under Resources, with its files on its own page. One you add yourself, with the + beside Resources, starts with a board, a fleet and a library unless you turn one off, and the steps below are then done.',
      go: firstChannel && (() => openTab({ kind: 'channel', id: firstChannel.id })),
      action: 'Open the channel',
    },
    {
      done: runs.has('std/board'),
      title: 'Give it a board',
      detail: 'Its columns, and the cards in them. A project you add yourself starts with one, and this step is then done.',
      go: firstProject && !giving ? () => (setGiving(true), void giveBoard(firstProject.id).finally(() => setGiving(false))) : undefined,
      action: 'Give it a board',
    },
    {
      done: runs.has('std/fleet'),
      title: 'Ask the agent to set up the fleet',
      detail: `For example: "set up the fleet for ${firstProject?.name ?? 'Shop'}". The fleet is an architect to talk a change over with in the project's channel and an agent that works the cards. It starts at once, and the project's Blueprints page shows it running.`,
      go: firstChannel && (() => openTab({ kind: 'channel', id: firstChannel.id })),
      action: 'Open the channel',
    },
  ];
  const next = steps.findIndex((step) => !step.done);
  // Once every step is done, what is worth doing next with the project they were done for.
  const cli = meta.value?.cli ?? '';
  const table = firstProject ? agentsTable(collections.value[firstProject.id] ?? []) : null;
  const more: Next[] =
    next === -1 && firstProject
      ? whatNext({
          cli,
          project: { id: firstProject.id, name: firstProject.name },
          agents: table,
          real: hasRealAgent(agents.value, firstProject.id, providers.value.filter((provider) => provider.kind === 'builtin').map((provider) => provider.name)),
          example: runs.has('research'),
        })
      : [];
  const go = (line: Next) => {
    if (!firstProject) return;
    const project = firstProject.id;
    if (line.key === 'card') openTab({ kind: 'board', project });
    else if (line.key === 'agent' && table) openTab({ kind: 'table', project, name: table });
    else if (line.key === 'agent') side.value = 'extensions';
    else if (line.key === 'device') openTab({ kind: 'settings' });
    else if (line.done) showAbout('docs/first-run');
    else
      void api.addExample('research').then(
        (loaded) => toast(`${loaded.blueprints.map((one) => one.name).join(' and ')} are loaded into the factory. Ask its questions with research, applied to ${firstProject.name}: ${cli} help example says how.`),
        (refused: Error) => toast(refused.message, true),
      );
  };

  return (
    <div class="view-body" style="max-width:720px;padding-top:28px">
      <div class="stack">
        <StartSearch at={at} />
        <div class="panel">
          <div class="panel-head">
            <h2>Setup Guide</h2>
          </div>
          {steps.map((step, index) => (
            <div key={step.title} class="row" style="padding:10px 14px;border-bottom:1px solid var(--line);align-items:flex-start">
              <span class={`badge ${step.done ? 'ok' : index === next ? 'warning' : ''}`} style="margin-top:1px">
                {step.done ? 'done' : index === next ? 'next' : 'later'}
              </span>
              <div class="grow">
                <div style="font-weight:600">{step.title}</div>
                <div class="muted">{step.detail}</div>
              </div>
              {step.go && index === next && (
                <button class="primary" onClick={step.go}>
                  {step.action}
                </button>
              )}
            </div>
          ))}
        </div>
        {more.length > 0 && (
          <div class="panel" data-guide="next">
            <div class="panel-head">
              <h2>What next</h2>
            </div>
            {more.map((line) => (
              <div key={line.key} class="row" data-next={line.key} style="padding:10px 14px;border-bottom:1px solid var(--line);align-items:flex-start">
                {line.done && (
                  <span class="badge ok" style="margin-top:1px">
                    done
                  </span>
                )}
                <div class="grow">
                  <div style="font-weight:600">{line.title}</div>
                  <div class="muted">{line.detail}</div>
                </div>
                <button class={line.done ? '' : 'primary'} style="white-space:nowrap" onClick={() => go(line)}>
                  {line.action}
                </button>
              </div>
            ))}
          </div>
        )}
        <p class="faint">
          Everything here can also be done from a terminal with <code>{meta.value?.cli}</code>; agents use the same command.
          Try <code>{meta.value?.cli} help</code>.
        </p>
      </div>
    </div>
  );
}
