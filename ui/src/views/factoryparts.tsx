// The Factory lines of the side panel that have parts of their own, each
// unfolding to them as Members unfolds to who is in it: Activity to its
// tabs (Processes, Recent runs, Log, History and Agent requests), Measurements to its charts and tables, the API page to its saved
// requests and areas, Extensions to those the workspace uses, the Trash to its kinds. A part pressed opens the page
// there (`pageparts.ts`); the name pressed opens the page as it was.

import type { ComponentChildren } from 'preact';
import { signal } from '@preact/signals';
import { api } from '../api.ts';
import { held as chosen } from '../chosen.ts';
import { usedBy, usedHere } from '../extused.ts';
import { showSide } from '../sidepanel.ts';
import { stream } from '../events.ts';
import { agents, me, projects } from '../store.ts';
import { workspaces } from '../spaces.ts';
import { listed } from '../workspaces.ts';
import { installed, useExtensions } from './extensions.tsx';
import { askCreate, mayCreate } from './extensionmade.tsx';
import { More } from './grouped.tsx';
import { FACTORY_FOLDS } from '../folds.ts';
import { openPart } from '../pageparts.ts';
import type { Tab } from '../tab.ts';
import { KINDS } from '../trash.ts';
import { areasOf } from '../tryroute.ts';
import { readRoutes, routesServed } from '../trysent.ts';
import type { Mark } from '../linemarks.ts';
import { Line } from './navtree.tsx';

/** A part of a page, as a line under the page's own. */
function Part({ tab, part, label }: { tab: Tab; part: string; label?: string }) {
  return <Line mark={{ sign: 'dot' }} label={label ?? part} press={() => openPart(tab, part)} title={`Open it at ${label ?? part}`} />;
}

/** A Factory line that unfolds to its page's parts. */
function Parted(props: { at: string; tab: Tab; mark: Mark; label: string; held?: boolean; onOpen?: () => void; children: ComponentChildren }) {
  return (
    <Line at={props.at} tab={props.tab} mark={props.mark} label={props.label} held={props.held} onOpen={props.onOpen}>
      {props.children}
    </Line>
  );
}

export function ActivityLine({ held }: { held?: boolean }) {
  const tab: Tab = { kind: 'activity' };
  return (
    <Parted at={FACTORY_FOLDS.activity} tab={tab} mark={{ sign: 'activity' }} label="Activity" held={held}>
      <Part tab={tab} part="processes" label="Processes" />
      <Part tab={tab} part="runs" label="Recent runs" />
      <Part tab={tab} part="log" label="Log" />
      <Part tab={tab} part="history" label="History" />
      <Part tab={tab} part="requests" label="Agent requests" />
    </Parted>
  );
}

/** Measurements' charts and the tables always there; those shown only where something was measured are found on it. */
const MEASURED = ['Run time', 'Steps', 'Runs', 'Requests'];

export function MetricsLine({ held }: { held?: boolean }) {
  const tab: Tab = { kind: 'metrics' };
  return (
    <Parted at={FACTORY_FOLDS.metrics} tab={tab} mark={{ sign: 'metrics' }} label="Measurements" held={held}>
      {MEASURED.map((part) => (
        <Part key={part} tab={tab} part={part} />
      ))}
    </Parted>
  );
}

export function ApiLine({ held }: { held?: boolean }) {
  const tab: Tab = { kind: 'api' };
  const routes = routesServed.value;
  return (
    // Its areas are read as it is unfolded, as the page reads them.
    <Parted at={FACTORY_FOLDS.api} tab={tab} mark={{ sign: 'api' }} label="API" held={held} onOpen={() => void readRoutes().catch(() => {})}>
      <Part tab={tab} part="Saved" label="Saved requests" />
      {(routes ? areasOf(routes) : []).map((area) => (
        <Part key={area} tab={tab} part={area} />
      ))}
    </Parted>
  );
}

export function TrashLine({ held }: { held?: boolean }) {
  const tab: Tab = { kind: 'trash' };
  return (
    <Parted at={FACTORY_FOLDS.trash} tab={tab} mark={{ sign: 'bin' }} label="Trash" held={held}>
      {KINDS.map((kind) => (
        <Part key={kind.kind} tab={tab} part={kind.kind} label={kind.heading} />
      ))}
    </Parted>
  );
}

/** The live processes of the workspace's projects, read as the Extensions line is unfolded and kept up as processes begin and end. */
const running = signal<{ blueprint: string; project: string | null }[]>([]);
let runningOf = '';
function readRunning(ids: string[]): void {
  runningOf = ids.join(',');
  if (ids.length === 0) return void (running.value = []);
  void api
    .instances({ live: true, project: ids })
    .then((list) => {
      if (runningOf === ids.join(',')) running.value = list.map((one) => ({ blueprint: one.blueprint, project: one.project }));
    })
    .catch(() => {});
}
stream.on(['instance.started', 'instance.finished'], () => {
  if (runningOf) readRunning(runningOf.split(','));
});

/**
 * The extensions the workspace the panel is of uses (card 1080): each by its title, pressed for its page, with what
 * uses it; then how many more are installed and not used here. Its name pressed shows the Extensions panel.
 */
export function ExtensionsLine({ held }: { held?: boolean }) {
  useExtensions();
  const here = listed(projects.value, workspaces.value, chosen.value).map((project) => project.id);
  const { used, unused } = usedHere(installed.value, agents.value, running.value, new Set(here));
  return (
    <Line
      at={FACTORY_FOLDS.extensions}
      mark={{ sign: 'plug' }}
      label="Extensions"
      held={held}
      press={() => showSide('extensions', false)}
      title="Show the Extensions panel"
      onOpen={() => readRunning(here)}
      // Create extension, from a file or with an agent (card 1123), as the Extensions panel's + offers it.
      more={mayCreate(me.value?.principal.scopes) ? <More label="Extensions" items={() => [{ label: 'Create extension…', act: askCreate }]} /> : undefined}
    >
      {used.map((one) => (
        <Line
          key={one.extension.name}
          mark={{ sign: 'package' }}
          label={one.extension.title}
          tab={{ kind: 'extension', name: one.extension.name }}
          title={`${one.extension.title}: used here by ${usedBy(one)}`}
        />
      ))}
      {used.length === 0 && <span class="nav-who faint">none used in this workspace</span>}
      {unused.length > 0 && (
        <Line mark={{ sign: 'dot' }} label={`${unused.length} more installed, not used here`} press={() => showSide('extensions', false)} title="Show every installed extension" />
      )}
    </Line>
  );
}
