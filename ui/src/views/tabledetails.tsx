// The list of the Tools panel beside a table, a library or a board
// (`tabletools.tsx`): one list, Details, as Notion's view settings are. The
// view's own lines come first (its name, layout, what it shows, its filter,
// sort, group and chart, a link to it: `viewparts.tsx`), then the table
// itself, which its head's gear held before the panel had a place for it:
// what the page has of its own (a board's A/B testing), the table's
// settings (what declares it, its properties, what acts on it by itself,
// its rows in the Trash: `tableparts.tsx`; it removed into the Trash:
// `tableremoved.tsx`), what is done to a board, how
// its records are written out and read in, the tables that sit beside it,
// pinning it to a channel, what is known of it and its project elsewhere,
// and when it was last changed.
//
// Each group has its heading over its lines, quiet, each with its word on
// what it does or how it is at its end. A line is a line of a menu
// (`Offered`, `Said`), so that a page hands the same lines here that it
// would hand a gear: a switch is a switch, a line that opens more opens it
// as a menu under it, and one that cannot be pressed says why to whoever
// points at it. A line that `opens` a part of the panel opens it in the
// list's place, with the way back at the panel's head.

import type { ComponentChildren } from 'preact';
import { useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { Collection } from '../api.ts';
import { analysedOf } from '../analytics.ts';
import { nameOf } from '../behaving.ts';
import { BY_KEEPER, BY_PEOPLE, byHand, offered, switched, WRITTEN_BY, writtenChoices } from '../byhand.ts';
import { mayShape } from '../added.ts';
import { toCsv } from '../csv.ts';
import { saidOf } from '../edited.ts';
import { besideLines } from '../gear.ts';
import { mayChoose } from '../icons.ts';
import { attempt, collections, me, narrowTo, projectName, toast } from '../store.ts';
import type { Tab } from '../tab.ts';
import { columns as columnsOf } from '../table.ts';
import type { Row } from '../table.ts';
import { CsvImport } from './csvdialog.tsx';
import { glyph, pinNewestLines, useEdited } from './pagehead.tsx';
import type { Lines } from './pagehead.tsx';
import { pinLines } from './pinto.tsx';
import { openAside } from './records.tsx';
import { offer, offeredBy, putAway } from './rowmenu.tsx';
import type { Offered, Said } from './rowmenu.tsx';
import { whatIs } from './running.tsx';
import { saveLine, typeLine } from './typeused.tsx';
import { typeOf } from '../typesof.ts';
import { signs } from './signs.tsx';
import { removeDetail } from './tableremoved.tsx';
import type { Sat } from '../sits.ts';
import { useBeside } from './sits.tsx';
import { placeFrom, placing } from './sametab.tsx';

/** A line of the Details that opens a part of the panel in the list's place (`tabletools.ts`), by its path; or a thing in the table's place (`places`, `views/sametab.tsx`). */
export type ToolLine = Offered & { opens?: string; places?: Tab; narrows?: string };

/** A group of the Details: its heading, and the lines under it. */
export interface Detail {
  heading: string;
  lines: (ToolLine | Said)[];
}

/** What is not seen of a table's last change, for whoever asks. */
export const BLIND = 'The newest change among its records and its views; a record that was taken away is not counted.';

/** The line that opens the instance whose blueprint declared `table`, by that blueprint's name where it is known; none where nothing declared it. */
export function blueprintLine(table: Collection): ToolLine | null {
  // A table of a type is said as the type's, and its owner is never asked of the daemon as an instance (`typeused.tsx`).
  if (typeOf(table.owner)) return typeLine(table);
  const declared = table.owner ? whatIs(table.owner) : 'gone';
  if (!table.owner || declared === 'gone') return null;
  const places: Tab = { kind: 'instance', id: table.owner };
  return { label: 'Its blueprint', mark: glyph('blueprint'), hint: declared ? nameOf(declared.blueprint) : undefined, places, act: () => placeFrom(places) };
}

/**
 * The line of a table's settings that says who writes its rows, People or What keeps it (`byhand.ts`), for a table of
 * plain records; offered to whoever may change its columns, as the daemon asks (`studio::byhand`), and said to the rest.
 * Chosen, the table is drawn as it then is at once: the event that says so tells every other page.
 */
export function writtenLine(tab: Tab, table: Collection): ToolLine | null {
  if (tab.kind !== 'table' || table.name === 'board' || table.store === 'documents' || table.store === 'mockups') return null;
  const write = async (by_hand: boolean) => {
    const at = `/collections/${encodeURIComponent(table.project)}/${encodeURIComponent(table.name)}/by-hand`;
    if ((await attempt(() => call('PUT', at, { by_hand }))) === undefined) return;
    const kept = collections.value[table.project];
    if (kept) collections.value = { ...collections.value, [table.project]: kept.map((one) => (one.name === table.name ? switched(one, by_hand) : one)) };
  };
  const may = mayShape(me.value?.principal.scopes ?? [], table);
  const typed = typeOf(table.owner);
  return {
    label: WRITTEN_BY,
    mark: signs.person(),
    hint: byHand(table) ? BY_PEOPLE : BY_KEEPER,
    closed: typed ? `A table of the type ${typed} is always written by hand: people and its blueprint write its rows.` : may ? undefined : 'Saying who writes its rows takes changing its columns.',
    sub: writtenChoices(table).map((one) => ({ label: one.label, chosen: one.chosen, closed: one.closed, act: () => void write(one.by_hand) })),
    act: () => {},
  };
}

/** The tables that sit beside `table`, each by the mark a table has in the side panel, opened in the drawer beside the page; without the heading. */
export function besideOffered(project: string, sat: Sat<Collection>[]): Offered[] {
  return besideLines(sat).flatMap((line) => ('says' in line ? [] : [{ label: line.label, hint: line.hint, mark: glyph('table'), act: () => openAside(project, line.does) }]));
}

/** Hands the browser a text to save as a file. */
export function saveAs(name: string, text: string): void {
  const address = URL.createObjectURL(new Blob([text], { type: 'text/csv;charset=utf-8' }));
  const link = document.createElement('a');
  link.href = address;
  link.download = name;
  link.click();
  // Let go of once the browser has begun to save it.
  setTimeout(() => URL.revokeObjectURL(address), 10_000);
}

/** What a page hands its Details: the table, its rows and what the page has of its own. */
export interface DetailsOf {
  /** The page it is on. */
  tab: Tab;
  table: Collection;
  /** Its records as the page read them, every one of them; `null` until they are read. */
  rows: Row[] | null;
  /** What one record is called. */
  what?: string;
  /**
   * Where the page reads its table a window at a time (`rowsread.ts`): every record read as it is written out or a
   * file is read in, as it is then, and how many there are to say beside the line.
   */
  every?: { read: () => Promise<Row[]>; count: number; again?: () => void };
  /** What the page has of its own, first: a board's A/B testing, a table's Rename. */
  lead?: () => Detail[];
  /** What is done to the page's own kind of table, after the tables beside it: a board's cards and columns. */
  doings?: () => Detail[];
  /** What the table has of its own to be done with it, first among its settings: a table's Rename. */
  own?: () => Lines;
}

interface Props extends DetailsOf {
  /** Opens a part of the panel, by its path. */
  open: (at: string) => void;
  /** Drawn first: the view's name, and its settings as a group (`viewparts.tsx`). */
  view: { top: ComponentChildren; group: Detail };
  /** Lines the panel has of the page's own settings, first among the table's: a board's card types. */
  settings?: ToolLine[];
}

/** What the group of a table's own settings is headed by: the board's, a library's, or a table's. */
export function settingsCalled(tab: Tab): string {
  return tab.kind === 'board' ? 'Board settings' : tab.kind === 'library' ? 'Library settings' : 'Table settings';
}

export function TableDetails({ tab, table, rows, what = 'record', every, lead, doings, own, open, view, settings }: Props) {
  const edited = useEdited(table.project, table.name, table.updated, rows);
  const sat = useBeside(table.project, table.name);
  // A table's rows and a board's cards are written out and read in; a library's documents are files.
  const tabular = tab.kind === 'table' || tab.kind === 'board';
  const chosen = useRef<HTMLInputElement>(null);
  const [file, setFile] = useState<{ name: string; text: string; rows: Row[] } | null>(null);
  // A switch pressed draws the whole again: what it turned on is being given, and its line says so until it is.
  const [, pressed] = useState(0);
  const read = async (event: Event) => {
    const input = event.currentTarget as HTMLInputElement;
    const picked = input.files?.[0];
    // The same file can be chosen again: what was chosen is let go of.
    input.value = '';
    if (!picked) return;
    try {
      const text = await picked.text();
      // What is in the table as the file is read against it.
      const now = every ? await every.read() : rows;
      if (now) setFile({ name: picked.name, text, rows: now });
    } catch {
      toast(`${picked.name} could not be read.`, true);
    }
  };
  const groups: Detail[] = [view.group, ...(lead?.() ?? [])];
  // The table itself: its properties, how its rows get here and what acts on them by itself, and its rows in the Trash.
  const changeable = columnsOf(table.fields).length;
  groups.push({
    heading: settingsCalled(tab),
    lines: [
      ...(settings ?? []),
      ...(own?.() ?? []),
      ...[typeLine(table), writtenLine(tab, table), tab.kind === 'table' ? saveLine(table) : null].filter((line) => line !== null),
      { label: 'Edit properties', mark: signs.pencil(), hint: `${changeable} ${changeable === 1 ? 'property' : 'properties'}`, opens: 'edit', act: () => open('edit') },
      { label: 'Automations', mark: signs.bolt(), opens: 'automations', act: () => open('automations') },
      { label: `View archived ${what}s`, mark: signs.archive(), opens: 'archived', act: () => open('archived') },
      // Removed into the Trash, whole, behind a question: never the board.
      ...(tab.kind === 'board' ? [] : removeDetail(table)),
    ],
  });
  if (tabular && (rows || every)) {
    const many = every?.count ?? rows!.length;
    const count = `${many.toLocaleString()} ${many === 1 ? what : `${what}s`}`;
    const write = (all: Row[]) => saveAs(`${table.project}-${table.name}.csv`, toCsv(table.fields, all));
    const data: Lines = [{ label: 'Export as CSV', mark: signs.down(), hint: count, act: () => (every ? void every.read().then(write, () => toast(`${table.name} could not be read to be written out.`, true)) : write(rows!)) }];
    // Reading one in adds and changes records: offered to whoever may change them, as the daemon asks of each.
    // Not of a table whose rows are written only by what keeps it (`byhand.ts`): a file read in would make up rows.
    if (offered(table).readsIn && mayChoose(me.value?.principal.scopes ?? [], table)) data.push({ label: 'Import or merge a CSV…', mark: signs.up(), act: () => chosen.current?.click() });
    groups.push({ heading: 'Data', lines: data });
  }
  const beside = besideOffered(table.project, sat);
  if (beside.length > 0) groups.push({ heading: 'Tables', lines: beside });
  groups.push(...(doings?.() ?? []));
  // Its newest row pinned at the top of Resources by one of its dates (card 1017), then the page to a channel's Tools panel.
  const pins = [...pinNewestLines(tab), ...pinLines(tab)];
  if (pins.length > 0) groups.push({ heading: 'Pin', lines: pins });
  // Talking about it in a channel, a group of its own beside Pin (card 1105): the channels, and one shown in the panel.
  groups.push({ heading: 'Chat', lines: [{ label: 'Chat about this…', mark: signs.chat(), opens: 'chat', act: () => open('chat') }] });
  // What is known of it elsewhere: its Analytics where its head has no button for them (a board's has), and what runs
  // and what was measured in its project, held to that project as the project's own page holds them.
  const analysed = analysedOf(tab);
  // Each is shown in the table's place, with the way back to it over it (`views/sametab.tsx`).
  const called = projectName(table.project);
  const narrowed = (places: Tab): ToolLine => ({
    label: `${places.kind === 'activity' ? 'Activity' : 'Measurements'} of ${called}`,
    mark: glyph(places.kind === 'activity' ? 'activity' : 'metrics'),
    places,
    narrows: table.project,
    act: () => {
      narrowTo(table.project);
      placeFrom(places);
    },
  });
  const analytics: Tab | null = analysed && !analysed.button ? { kind: 'analytics', project: analysed.project, name: analysed.name } : null;
  groups.push({
    heading: 'Activity',
    lines: [
      ...(analytics ? [{ label: 'Analytics', mark: glyph('analytics'), hint: 'who looked, who did what', places: analytics, act: () => placeFrom(analytics) }] : []),
      narrowed({ kind: 'activity' }),
      narrowed({ kind: 'metrics' }),
    ],
  });
  const said = edited ? saidOf(edited) : null;
  return (
    <section class="table-tools-part table-details" aria-label="Settings">
      {view.top}
      {groups.map((group) => (
        <Group key={group.heading} heading={group.heading}>
          {group.lines.map((line, at) => (
            <DetailLine key={at} line={line} heading={group.heading} open={open} onSwitched={() => pressed((was) => was + 1)} />
          ))}
        </Group>
      ))}
      {said && (
        <Group heading="Last edited">
          <span class="table-detail-edited" data-at={edited?.at} title={`${said.whole}. ${BLIND}`}>
            {said.detail}
          </span>
        </Group>
      )}
      {tabular && <input ref={chosen} type="file" accept=".csv,text/csv" hidden aria-label="A CSV file to import" onChange={(event) => void read(event)} />}
      {file && (
        <CsvImport
          table={table}
          rows={file.rows}
          board={tab.kind === 'board'}
          what={what}
          file={file}
          onClose={() => {
            setFile(null);
            // What the reader read in is theirs: the rows are read again, and not counted as having changed under them.
            every?.again?.();
          }}
        />
      )}
    </section>
  );
}

/** A group of the list: its heading over its lines. */
export function Group({ heading, children }: { heading: string; children: ComponentChildren }) {
  return (
    <div class="tools-group" role="group" aria-label={heading} data-heading={heading}>
      <div class="tools-heading" aria-hidden="true">
        {heading}
      </div>
      <div class="table-details-lines" data-heading={heading}>
        {children}
      </div>
    </div>
  );
}

/** One line: pressed, a switch, a part of the panel opened, or only said. */
export function DetailLine({ line, heading, open, onSwitched }: { line: ToolLine | Said; heading: string; open?: (at: string) => void; onSwitched?: () => void }) {
  const button = useRef<HTMLButtonElement>(null);
  if ('said' in line) return <span class="table-detail-said">{line.said}</span>;
  const mark = line.mark ? (
    <span class="table-detail-mark" aria-hidden="true">
      {line.mark}
    </span>
  ) : null;
  if (line.on) {
    const on = line.on();
    return (
      <label class={line.closed ? 'table-detail table-detail-switch closed' : 'table-detail table-detail-switch'} title={line.closed}>
        {mark}
        {/* Under a heading of its own name, a switch says how it is; under another, what it is. */}
        <span class="truncate">{line.label === heading ? (on ? 'On' : 'Off') : line.label}</span>
        <input
          type="checkbox"
          role="switch"
          class="switch"
          aria-label={line.label}
          title={line.closed}
          checked={on}
          disabled={line.closed !== undefined}
          onChange={() => {
            line.act();
            onSwitched?.();
          }}
        />
      </label>
    );
  }
  // A line that opens more opens it under itself, as a menu, as it opened beside it in a gear's; one that opens a part
  // of the panel opens it in the list's place.
  const sub = line.sub;
  const opens = line.opens;
  const press = opens !== undefined && open
    ? () => open(opens)
    : sub
    ? () => {
        const from = button.current;
        if (!from) return;
        if (offeredBy(from)) return putAway();
        const at = from.getBoundingClientRect();
        offer({ x: at.left, y: at.bottom + 2 }, sub, { from, label: line.label, wide: Math.round(at.width), fit: true });
      }
    : line.act;
  return (
    <button
      ref={button}
      type="button"
      class={line.look === 'grave' ? 'ghost table-detail grave' : 'ghost table-detail'}
      aria-haspopup={sub ? 'menu' : undefined}
      aria-disabled={line.closed ? true : undefined}
      data-line={opens}
      {...(line.places ? placing(line.places, line.narrows) : {})}
      title={line.closed}
      onClick={line.closed ? undefined : press}
    >
      {mark}
      <span class="truncate">{line.label}</span>
      {line.hint && <span class="hint">{line.hint}</span>}
      {sub && <span class="table-detail-more" aria-hidden="true">{signs.chevron()}</span>}
      {opens !== undefined && <span class="table-detail-more" aria-hidden="true">{signs.on()}</span>}
    </button>
  );
}
