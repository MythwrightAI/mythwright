// The Factory lines of the side panel that have parts of their own, each
// unfolding to them as Members unfolds to who is in it: Activity to its
// tabs (Processes, Recent runs, Log and History), Measurements to its charts and tables, the API page to its saved
// requests and areas, the Trash to its kinds. A part pressed opens the page
// there (`pageparts.ts`); the name pressed opens the page as it was.

import type { ComponentChildren } from 'preact';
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
  return <Line mark={{ glyph: '·' }} label={label ?? part} press={() => openPart(tab, part)} title={`Open it at ${label ?? part}`} />;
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
    <Parted at={FACTORY_FOLDS.activity} tab={tab} mark={{ glyph: '↻' }} label="Activity" held={held}>
      <Part tab={tab} part="processes" label="Processes" />
      <Part tab={tab} part="runs" label="Recent runs" />
      <Part tab={tab} part="log" label="Log" />
      <Part tab={tab} part="history" label="History" />
    </Parted>
  );
}

/** Measurements' charts and the tables always there; those shown only where something was measured are found on it. */
const MEASURED = ['Run time', 'Steps', 'Runs', 'Requests'];

export function MetricsLine({ held }: { held?: boolean }) {
  const tab: Tab = { kind: 'metrics' };
  return (
    <Parted at={FACTORY_FOLDS.metrics} tab={tab} mark={{ glyph: '◔' }} label="Measurements" held={held}>
      {MEASURED.map((part) => (
        <Part key={part} tab={tab} part={part} />
      ))}
    </Parted>
  );
}

export function ApiLine({ glyph, held }: { glyph: string; held?: boolean }) {
  const tab: Tab = { kind: 'api' };
  const routes = routesServed.value;
  return (
    // Its areas are read as it is unfolded, as the page reads them.
    <Parted at={FACTORY_FOLDS.api} tab={tab} mark={{ glyph }} label="API" held={held} onOpen={() => void readRoutes().catch(() => {})}>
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
