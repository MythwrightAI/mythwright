// The Setup Guide: the first steps, each done or the next or for later, and once every one is done what is worth doing
// next with the project they were done for. On the start page (`home.tsx`), and on the start screen a window shows with
// no tab open (`startscreen.tsx`), where it is one section of what the factory's own file says. It is drawn quietly in
// both: the step that is next is marked as the others are, in grey, and its buttons are the page's own; nothing of it is
// in the accent, which is kept for the bell's dot, the rail's mark and a chosen tab's underline (the owner's rule).

import { useState } from 'preact/hooks';
import { api } from '../api.ts';
import { showAbout } from '../aboutshown.ts';
import { agentsTable, hasRealAgent, whatNext } from '../next.ts';
import type { Next } from '../next.ts';
import { agents, agentsRead, asking, channels, collections, meta, openTab, projects, providers, side, toast, used } from '../store.ts';
import { classes } from '../util.ts';
import { giveBoard } from './giveboard.tsx';

/** The Setup Guide, and What next under it once its steps are done. */
export function SetupGuide({ title = 'Setup Guide' }: { title?: string | null }) {
  // The factory's conductor's own channel is where a new factory is greeted, and no channel of the person's making.
  const conducting = channels.value.find((one) => one.id === meta.value?.conductor_channel);
  const firstChannel = channels.value.find((one) => !one.conversation && one.id !== conducting?.id);
  const anyAgent = agents.value.some((slot) => slot.active);
  // The factory's own projects (its parts, and the notes on them) are not what its first steps are about.
  const own = meta.value?.own_projects ?? [];
  const firstProject = projects.value.find((one) => !own.includes(one.id));
  // What runs in it, by name whatever version: kept current by what instances say, not by asking again on a timer.
  const runs = new Set(firstProject ? (used.value[firstProject.id]?.applied ?? []) : []);
  const [giving, setGiving] = useState(false);
  // Until the agents are read (card 1319: the page is not held for them), whether one was added is not known: no step is
  // the next, and what is worth doing next waits.
  const known = agentsRead.value;
  const steps: { done: boolean; title: string; detail: string; go?: () => void; action?: string }[] = [
    ...(conducting
      ? [
          {
            done: Boolean(firstChannel || firstProject),
            title: 'Meet your conductor',
            detail: 'It looks after everything that runs here, and says hello in its own channel, with a tour and a way to start a project.',
            go: () => openTab({ kind: 'channel', id: conducting.id }),
            action: 'Open its channel',
          },
        ]
      : []),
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
  const next = known ? steps.findIndex((step) => !step.done) : -2;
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
    <>
      <div class="panel" data-guide="setup">
        {title && (
          <div class="panel-head">
            <h2>{title}</h2>
          </div>
        )}
        {steps.map((step, index) => (
          <div key={step.title} class="row" data-step={step.done ? 'done' : index === next ? 'next' : 'later'} style="padding:10px 14px;border-bottom:1px solid var(--line);align-items:flex-start">
            <span class={classes('badge', step.done && 'ok')} style="margin-top:1px">
              {step.done ? 'done' : index === next ? 'next' : 'later'}
            </span>
            <div class="grow">
              <div style="font-weight:600">{step.title}</div>
              <div class="muted">{step.detail}</div>
            </div>
            {step.go && index === next && (
              <button onClick={step.go}>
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
              <button style="white-space:nowrap" onClick={() => go(line)}>
                {line.action}
              </button>
            </div>
          ))}
        </div>
      )}
    </>
  );
}
