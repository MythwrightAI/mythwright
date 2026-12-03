// The start screen: what a window shows where no tab is open, as an editor's empty window does. What it holds is the
// factory's own (`start/screen.toml` of its application project, read and followed by `startscreenkept.ts`), as an
// editor's dashboard is one's own: the product's mark and a line or two, and sections, each buttons that run the client's
// commands by their ids with their keys, what was lately opened, what was pinned, or the Setup Guide.
//
// It sits quietly: the mark and the keys in greys, the buttons the page's own, nothing in the accent. A file that cannot
// be read is shown as it ships, and a line says why; a button naming a command this client has not is drawn saying so.

import { useEffect } from 'preact/hooks';
import { held } from '../chosen.ts';
import { commandOf, runCommand } from '../commandlist.ts';
import { contextsAt } from '../keyed.ts';
import { pinnedNow, recentAll } from '../lately.ts';
import { knownNow, lately } from '../latelykept.ts';
import { names } from '../inplace.ts';
import { workspaces } from '../spaces.ts';
import { keysOf } from '../startscreen.ts';
import type { Button, Section } from '../startscreen.ts';
import { readStarted, started } from '../startscreenkept.ts';
import { meta, openTab, toast } from '../store.ts';
import type { Tab } from '../tab.ts';
import { tabKey } from '../tab.ts';
import { tabTitle } from '../workbench.tsx';
import { boundTo, KeyCaps } from './keycaps.tsx';
import { whatIs } from './running.tsx';
import { SetupGuide } from './setupguide.tsx';
import { signs } from './signs.tsx';

/** One button: the command it runs by its id, said by its label or the command's name, with the keys it is bound to. */
function Pressed({ button }: { button: Button }) {
  const command = commandOf(button.command);
  if (!command) {
    return (
      <button type="button" class="start-button start-button-missing" data-command={button.command} aria-disabled="true" title={`This client has no command ${button.command}: Show all commands lists those there are.`}>
        <span class="start-button-name">{button.label ?? button.command}</span>
        <span class="start-button-keys faint">no such command</span>
      </button>
    );
  }
  const keys = keysOf(boundTo(command.id));
  return (
    <button
      type="button"
      class="start-button"
      data-command={command.id}
      title={command.name}
      onClick={(event) => {
        const el = event.currentTarget;
        if (!runCommand(command.id, { el, here: contextsAt(el) })) toast(`${command.name} has nothing to do here.`);
      }}
    >
      <span class="start-button-name">{button.label ?? command.name}</span>
      {keys && (
        <span class="start-button-keys">
          <KeyCaps keys={keys} />
        </span>
      )}
    </button>
  );
}

/** Things to open, each as its tab shows it; a line saying so where there are none. */
function Things({ things, none }: { things: Tab[]; none: string }) {
  if (things.length === 0) return <p class="start-none faint">{none}</p>;
  return (
    <div class="start-things">
      {things.map((thing) => {
        const { glyph, title } = tabTitle(thing);
        return (
          <button key={tabKey(thing)} type="button" class="start-thing" data-thing={tabKey(thing)} data-names={names(thing)} title={title} onClick={() => openTab(thing)}>
            <span class="glyph faint">{glyph}</span>
            <span class="truncate">{title}</span>
          </button>
        );
      })}
    </div>
  );
}

function Part({ section }: { section: Section }) {
  const head = section.title && <h2 class="start-section-title">{section.title}</h2>;
  if (section.kind === 'setup') {
    return (
      <section class="start-section start-setup" data-section="setup">
        {head}
        <SetupGuide title={null} quiet />
      </section>
    );
  }
  if (section.kind === 'buttons') {
    return (
      <section class="start-section" data-section="buttons">
        {head}
        <div class="start-buttons">
          {section.buttons.map((button, at) => (
            <Pressed key={`${at}:${button.command}`} button={button} />
          ))}
        </div>
      </section>
    );
  }
  const [kept, known, now, all] = [lately.value, knownNow.value, held.value, workspaces.value];
  // Something running is listed once whose it is was read, and what reads that is its being drawn (`lately.tsx`).
  for (const thing of section.kind === 'recent' ? kept.recent : kept.pinned) if (thing.kind === 'instance') whatIs(thing.id);
  const things = (section.kind === 'recent' ? recentAll(kept, known, now, all) : pinnedNow(kept, known, now, all)).slice(0, section.count);
  return (
    <section class="start-section" data-section={section.kind}>
      {head}
      <Things things={things} none={section.kind === 'recent' ? 'Nothing was opened lately.' : 'Nothing is pinned: a line\'s menu in the side panel pins it.'} />
    </section>
  );
}

/** The start screen of a window with no tab open. */
export function StartScreen() {
  const shown = started.value;
  // Read where it was not yet: a window that came to have no tab before the stream was there.
  useEffect(() => {
    if (!started.peek()) void readStarted();
  }, []);
  const header = shown?.screen.header ?? { mark: true, title: null, words: null };
  return (
    <div class="view-body start-screen" data-start-screen={shown?.version ?? ''}>
      <div class="start-screen-column">
        <header class="start-head">
          {header.mark && <span class="start-mark">{signs.mark(56)}</span>}
          <div class="start-head-words">
            <h1 class="start-title">{header.title ?? meta.value?.name}</h1>
            {header.words && <p class="start-words muted">{header.words}</p>}
          </div>
        </header>
        {shown?.why && (
          <p class="start-why" role="note">
            Your start screen (<code>{shown.path}</code>{shown.project ? <> of {shown.project}</> : null}) is not shown: {shown.why}.
          </p>
        )}
        {shown?.screen.sections.map((section, at) => <Part key={`${at}:${section.kind}`} section={section} />)}
      </div>
    </div>
  );
}
