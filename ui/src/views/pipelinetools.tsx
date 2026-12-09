// The list of the Pipelines page's settings, in the panel its gear opens beside it (card 883; the owner, 2026-12-03:
// "the two buttons on the left and the layout should be in the settings button and that should open a drawer"). The
// page is no table of the daemon's, so its list is not a table's Details: the view's name and View settings as a
// table's are (`viewparts.tsx`: Layout, its columns, Filter, Sort, Group), then what the page makes, as its table's New
// offers it (`pipelinenew.tsx`: a new pipeline that fills a table, Smart connect, and Builds, tests and deploys where they
// are not on), Project settings (its Telemetry, opened in the list's place: `telemetry.tsx`, card 1191), Pin, and
// Activity of its project, which the head's gear menu held before.

import type { ComponentChildren } from 'preact';
import { narrowTo, projectName } from '../store.ts';
import type { Tab } from '../tab.ts';
import { glyph } from './pagehead.tsx';
import { madeHere } from './pipelinenew.tsx';
import type { Ready } from './pipelinenew.tsx';
import { pinLines } from './pinto.tsx';
import { placeFrom } from './sametab.tsx';
import { DetailLine, Group } from './tabledetails.tsx';
import type { Detail, ToolLine } from './tabledetails.tsx';

/** The lines of View settings that are a table's alone: a list of what runs has no dependencies, and no address of a view. */
const TABLES_ONLY = ['Dependencies', 'Copy link to view'];

/** The groups of the list, in order, for the Pipelines page of `project`; `applies` where the reader may make a pipeline. */
export function pipelineGroups(project: string, view: Detail, applies: boolean, ready: Ready, open: (at: string) => void): Detail[] {
  const tab: Tab = { kind: 'pipelines', project };
  const groups: Detail[] = [{ heading: view.heading, lines: view.lines.filter((line) => !('label' in line) || !TABLES_ONLY.includes(line.label)) }];
  if (applies) {
    groups.push({ heading: 'Pipelines', lines: madeHere(project, ready).map((one) => ({ label: one.label, mark: one.mark, act: one.act })) });
  }
  // Telemetry is the project's, set up here and not made from New (card 1191): said On or Off, opened in the list's place.
  if (ready.telemetry) {
    groups.push({ heading: 'Project settings', lines: [{ label: 'Telemetry', mark: glyph('metrics'), hint: ready.telemetry.on ? 'On' : 'Off', opens: 'telemetry', act: () => open('telemetry') }] });
  }
  const pins = pinLines(tab);
  if (pins.length > 0) groups.push({ heading: 'Pin', lines: pins });
  // Shown in the page's place, with the way back over it, held to the project as its own page holds them.
  const narrowed = (places: Tab): ToolLine => ({
    label: `${places.kind === 'activity' ? 'Activity' : 'Measurements'} of ${projectName(project)}`,
    mark: glyph(places.kind === 'activity' ? 'activity' : 'metrics'),
    places,
    narrows: project,
    act: () => {
      narrowTo(project);
      placeFrom(places);
    },
  });
  groups.push({ heading: 'Activity', lines: [narrowed({ kind: 'activity' }), narrowed({ kind: 'metrics' })] });
  return groups;
}

/** The list itself: the view's name at its top, then each group under its heading, as a table's Details are drawn. */
export function PipelinesDetails({ project, view, open, applies, ready }: { project: string; view: { top: ComponentChildren; group: Detail }; open: (at: string) => void; applies: boolean; ready: Ready }) {
  return (
    <section class="table-tools-part table-details" aria-label="Settings">
      {view.top}
      {pipelineGroups(project, view.group, applies, ready, open).map((group) => (
        <Group key={group.heading} heading={group.heading}>
          {group.lines.map((line, at) => (
            <DetailLine key={at} line={line} heading={group.heading} open={open} />
          ))}
        </Group>
      ))}
    </section>
  );
}
