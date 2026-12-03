// The small fixed drawings of the side panel's foot, of the right of a
// page's head, and of the menus they open: each a few strokes on a grid
// of sixteen, written out here.
//
// They are the client's own and are part of the page as it comes. The set
// of icons somebody chooses a column's from is a part of its own, asked
// for only where one of those is drawn (`icons.ts`), and nothing here asks
// for it.

import { letter } from '../help.ts';

/** One drawing, in the colour of the words beside it. */
function Sign({ d, size = 15, filled = false }: { d: string; size?: number; filled?: boolean }) {
  return (
    <svg class="sign" viewBox="0 0 16 16" width={size} height={size} fill={filled ? 'currentColor' : 'none'} stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d={d} />
    </svg>
  );
}

const GEAR =
  'M6.6 1.8h2.8l.4 1.8 1.1.6 1.7-.6 1.4 2.4-1.3 1.2v1.6l1.3 1.2-1.4 2.4-1.7-.6-1.1.6-.4 1.8H6.6l-.4-1.8-1.1-.6-1.7.6L2 10l1.3-1.2V7.2L2 6l1.4-2.4 1.7.6 1.1-.6zM8 6a2 2 0 1 0 0 4a2 2 0 1 0 0-4z';
const ENVELOPE = 'M2 3.8h12v8.4H2zM2.3 4.2L8 8.8l5.7-4.6';
const PLUS = 'M8 3.2v9.6M3.2 8h9.6';
const PENCIL = 'M2.6 13.4l.7-3 7.4-7.4 2.3 2.3-7.4 7.4zM9.4 4.3l2.3 2.3';
// A robot's face: a feeler, a head with ears, two eyes and a mouth; few enough strokes to read at 15px.
const ROBOT =
  'M8 4V2.2M5 4h6a2.5 2.5 0 0 1 2.5 2.5v4A2.5 2.5 0 0 1 11 13H5a2.5 2.5 0 0 1-2.5-2.5v-4A2.5 2.5 0 0 1 5 4zM6 7.4v.6M10 7.4v.6M6.2 10.2h3.6M1.2 7.2v2.4M14.8 7.2v2.4';
const BIN = 'M3 4.4h10M6.2 4.4V2.8h3.6v1.6M4.2 4.4l.6 8.8h6.4l.6-8.8M6.8 6.8v4M9.2 6.8v4';
const DOOR = 'M9.6 2.6H3.4v10.8h6.2M7 8h6.6M11.2 5.6L13.6 8l-2.4 2.4';
const QUESTION = 'M5.9 6.1a2.2 2.2 0 1 1 3.3 1.9c-.8.5-1.2.9-1.2 1.8M8 12.1v.1';
const OUT = 'M9.2 2.8h4v4M13.2 2.8L7.6 8.4M6.4 4H2.8v9.2H12V9.6';
const COPY = 'M5.6 5.6h7.6v7.6H5.6zM3 10.4V2.8h7.6';
const SHEETS = 'M3.4 2.6h9.2v10.8H3.4zM5.6 5.6h4.8M5.6 8h4.8M5.6 10.4h2.8';
// Of a page's head and its menus: an address, a pin, what something is shared by, what happened to it, a file
// saved from the page and one read into it, where a file is, and what anybody may read.
const LINK = 'M6.9 9.1a2.5 2.5 0 0 0 3.5 0l2.3-2.3a2.5 2.5 0 0 0-3.5-3.5l-.9.9M9.1 6.9a2.5 2.5 0 0 0-3.5 0L3.3 9.2a2.5 2.5 0 0 0 3.5 3.5l.9-.9';
const PIN = 'M9.6 2.4l4 4-1.2.5-2.2 2.2-.3 2.5-5.5-5.5 2.5-.3 2.2-2.2zM7.1 8.9L2.8 13.2';
// A message saved to come back to (card 707): a bookmark, filled while it is saved.
const BOOKMARK = 'M4.5 2.5h7v11l-3.5-2.7-3.5 2.7z';
const SHARE = 'M8 10V2.6M5.3 5.2L8 2.5l2.7 2.7M3.5 8.6v4.6h9V8.6';
// A bell: what is followed tells whoever follows it.
const BELL = 'M4.2 11.2V7.4a3.8 3.8 0 0 1 7.6 0v3.8l1.2 1.2H3zM6.6 13.4a1.5 1.5 0 0 0 2.8 0';
const CLOCK = 'M8 2.4a5.6 5.6 0 1 0 0 11.2a5.6 5.6 0 1 0 0-11.2zM8 5v3.2l2.2 1.3';
const DOWN = 'M8 2.6V10M5.3 7.3L8 10l2.7-2.7M3.2 13.2h9.6';
const UP = 'M8 10V2.6M5.3 5.3L8 2.6l2.7 2.7M3.2 13.2h9.6';
const PATH = 'M2.8 11h3M10.2 5h3M6.6 13.2L9.4 2.8';
const GLOBE = 'M8 2.4a5.6 5.6 0 1 0 0 11.2a5.6 5.6 0 1 0 0-11.2zM2.4 8h11.2M8 2.4c-2.4 2.3-2.4 8.9 0 11.2M8 2.4c2.4 2.3 2.4 8.9 0 11.2';
// Of the bar that finds in a text: the match after this one, the one before, and the bar put away.
const BELOW = 'M8 3v10M4.4 9.4L8 13l3.6-3.6';
const ABOVE = 'M8 13V3M4.4 6.6L8 3l3.6 3.6';
const CROSS = 'M4.2 4.2l7.6 7.6M11.8 4.2l-7.6 7.6';
// A padlock: what is kept to its members.
const LOCK = 'M4.2 7.4h7.6v5.8H4.2zM5.9 7.4V5.3a2.1 2.1 0 0 1 4.2 0v2.1';
// A box with its lid: what is archived, read and written in by nobody.
const ARCHIVE = 'M2.4 3h11.2v2.8H2.4zM3.4 5.8v7.2h9.2V5.8M6.4 8.4h3.2';
// A shield: what a project made of a folder that was already there is, once it is trusted.
// Of an agent's line: one stopped (a square in a ring), and one moved to somewhere else (an arrow into a place).
// Two bars, for pausing something; a wedge, for letting it go on.
const PAUSE = 'M5.8 3.6v8.8M10.2 3.6v8.8';
const PLAY = 'M5.2 3.4v9.2L12.6 8z';
// A pipeline: one step and the next, joined by the way work goes from it to the next; read as one at 12px beside a table's mark.
const PIPELINE = 'M3.3 2h2.7a1.3 1.3 0 0 1 1.3 1.3v2.7a1.3 1.3 0 0 1-1.3 1.3H3.3A1.3 1.3 0 0 1 2 6V3.3A1.3 1.3 0 0 1 3.3 2zM4.7 7.3v2.7a1.3 1.3 0 0 0 1.3 1.3h2.7M10 8.7h2.7a1.3 1.3 0 0 1 1.3 1.3v2.7a1.3 1.3 0 0 1-1.3 1.3H10a1.3 1.3 0 0 1-1.3-1.3V10A1.3 1.3 0 0 1 10 8.7z';
const STOP = 'M8 2.4a5.6 5.6 0 1 0 0 11.2a5.6 5.6 0 1 0 0-11.2zM6.2 6.2h3.6v3.6H6.2z';
const MOVE = 'M2.6 8h7.2M7.4 5.4L10 8l-2.6 2.6M8.8 3.2h4.6v9.6H8.8';
const SHIELD = 'M8 1.9l5.2 1.9v3.9c0 3.1-2.2 5.4-5.2 6.4-3-1-5.2-3.3-5.2-6.4V3.8z';
// A list with its lines ticked off: the guide of first steps.
const GUIDE = 'M2.6 4.4l1.2 1.2 2-2.4M8 4.4h5.4M2.6 9.4l1.2 1.2 2-2.4M8 9.4h5.4M8 13h3.4';
// Of the head of a panel whose lists fold: everything folded, and everything unfolded.
const FOLD_ALL = 'M4.4 2.6L8 6.2l3.6-3.6M4.4 13.4L8 9.8l3.6 3.6';
const UNFOLD_ALL = 'M4.4 6L8 2.4 11.6 6M4.4 10L8 13.6l3.6-3.6';
// A speech bubble: what a channel's agents talk over between them.
const CHAT = 'M3.4 3h9.2a1.4 1.4 0 0 1 1.4 1.4v5.2a1.4 1.4 0 0 1-1.4 1.4H7.2l-3.2 2.4V11h-.6A1.4 1.4 0 0 1 2 9.6V4.4A1.4 1.4 0 0 1 3.4 3z';
// Somebody, a head and shoulders: who somebody is (a member's Details).
const PERSON = 'M8 2.6a2.6 2.6 0 1 0 0 5.2a2.6 2.6 0 1 0 0-5.2zM3 13.4c.4-2.6 2.4-4 5-4s4.6 1.4 5 4';
// A key: what somebody may ask of the factory.
const KEY = 'M5.4 6.8a2.8 2.8 0 1 0 0 5.6a2.8 2.8 0 1 0 0-5.6zM7.4 7.6l5.4-5.4M10.6 4.4l1.6 1.6M12 3l1.4 1.4';
// A list with a small cog at its foot: what is set up for a column of a board (the rows about it of the tables beside it).
const SET_UP = 'M2.4 3.6h8.2M2.4 7.2h6M2.4 10.8h3.6M11.6 8.6a2.2 2.2 0 1 0 0 4.4a2.2 2.2 0 1 0 0-4.4zM11.6 7.2v1.4M11.6 13v1.4M8.8 10.8h1.4M13 10.8h1.4';
// A post and two replies hanging from it: a forum's topics, the place of the rail they have.
// Out of a box: what is shown here opened somewhere with more room (the composer into the panel, the drawer into a tab).
const OPEN_OUT = 'M7 3.5H3.5v9h9V9M9.5 3.5h3v3M12.5 3.5L8 8';
// Two arrows to the right: what lies at the right is put away that way (the drawer).
const FOLD_RIGHT = 'M8 4l4 4-4 4M4 4l4 4-4 4';
// A page with a panel at its right, and lines in it: a document's properties beside it (`docpanel.tsx`).
// A page of a calendar: its rings at the top, its days under a line (a date's, `daypick.tsx`).
const CALENDAR = 'M3 4h10v9.2H3zM3 6.8h10M5.8 2.6v2.6M10.2 2.6v2.6';
const PANEL_RIGHT = 'M2.2 3.2h11.6v9.6H2.2zM9.6 3.2v9.6M11 6h1.2M11 8h1.2M11 10h1.2';
// A folder: its tab and its body, as a folder of a project's outline or files is drawn in the side panel.
const FOLDER = 'M2.2 4.4a1.2 1.2 0 0 1 1.2-1.2h2.9l1.4 1.6h4.9a1.2 1.2 0 0 1 1.2 1.2v5.8a1.2 1.2 0 0 1-1.2 1.2H3.4a1.2 1.2 0 0 1-1.2-1.2z';
// A sheet with its corner turned down and two lines on it: a page of a wiki that has no icon of its own.
const PAGE = 'M4 1.9h5.2l2.8 2.8v9.4H4zM9 1.9v3h3M6.1 8.2h3.8M6.1 10.8h3.8';
const TOPIC = 'M2.4 2.6h11.2v4H2.4zM4.4 6.6v6.2M4.4 9.4h2M4.4 12.8h2M8.4 9.4h5.2M8.4 12.8h5.2';
// The product's mark: two strokes of a quill, filled, on a grid of its own.
// It stands for the program itself (the rail's way to the page about it), and is drawn in the colour
// of what is beside it as the rail's other places are.
const MARK_BOX = '0 0 519.43 508.9';
const MARK = [
  'M15.79,456.19c13.22-25.51,36.69-45.46,65.18-51.26C321.88,421.26,430.45,186.68,519.43,0c-31.2,196.95-134.33,454.47-371.23,445.37-37.94.38-95.93-2.94-132.41,10.82Z',
  'M0,507.17c85.85-122.45,338.72,112.94,491.12-321.1C439.45,551.34,309.59,507.31,0,507.17Z',
];
// A glass with a handle: what finds things (a board's search, the search of everything on the rail).
const SEEK = 'M7 2.6a4.4 4.4 0 1 0 0 8.8a4.4 4.4 0 1 0 0-8.8zM10.2 10.2l3.4 3.4';
// Lines that grow shorter: what holds a view to some of its records.
const FILTER = 'M2.4 4h11.2M4.4 8h7.2M6.4 12h3.2';
// A drop of paint: what colours a view's rows by rules.
const DROP = 'M8 2.4C6.2 4.8 4.2 7.1 4.2 9.5a3.8 3.8 0 0 0 7.6 0C11.8 7.1 9.8 4.8 8 2.4z';
// An arrow up and an arrow down alone: what moves a line of a list one place.
const RAISE = 'M8 12.6V3.4M4.6 6.8L8 3.4l3.4 3.4';
const LOWER = 'M8 3.4v9.2M4.6 9.2L8 12.6l3.4-3.4';
// An arrow up beside one down: the order a view shows its records in.
const SORT = 'M5 13V3M2.8 5.2L5 3l2.2 2.2M11 3v10M8.8 10.8L11 13l2.2-2.2';
// Three things and what links them: a workspace's graph.
const GRAPH = 'M4 3.2a1.6 1.6 0 1 0 0 3.2a1.6 1.6 0 1 0 0-3.2zM12 5.2a1.6 1.6 0 1 0 0 3.2a1.6 1.6 0 1 0 0-3.2zM6.6 10.6a1.6 1.6 0 1 0 0 3.2a1.6 1.6 0 1 0 0-3.2zM5.6 5.2l4.8 1.2M4.6 6.4l1.4 4.3M10.8 7.9l-2.9 3.1';
// Of the Tools panel beside a table: what a view shows (an eye), what gathers its rows (bands), what acts on a table
// by itself (a bolt), a chart's bars, and the way back to the list it was opened from.
const EYE = 'M1.8 8c1.5-2.8 3.6-4.2 6.2-4.2s4.7 1.4 6.2 4.2c-1.5 2.8-3.6 4.2-6.2 4.2S3.3 10.8 1.8 8zM8 6.2a1.8 1.8 0 1 0 0 3.6a1.8 1.8 0 1 0 0-3.6z';
const BANDS = 'M2.4 3.2h11.2M2.4 6.2h7M2.4 9.8h11.2M2.4 12.8h7';
const BOLT = 'M9 1.8L3.6 9h4l-.8 5.2L12.4 7h-4z';
const BARS = 'M2.6 13.2h10.8M4.2 13.2V8.4M7.2 13.2V4M10.2 13.2V6.6M13.2 13.2V9.8';
const BACK = 'M10 3.6L5.6 8l4.4 4.4';
const ON = 'M6 3.6L10.4 8 6 12.4';
// Of the Design canvas's bar: a frame added (a frame's corners), the prototype (two frames and what links them),
// the minimap (a small box in a large one), the theme drawn (a moon for dark, a sun for light), a comment (a bubble
// with its tail at the foot), and more (three dots).
const FRAME = 'M4.6 2.4v11.2M11.4 2.4v11.2M2.4 4.6h11.2M2.4 11.4h11.2';
const PROTOTYPE = 'M2.4 3.4h4.2v4.2H2.4zM9.4 8.4h4.2v4.2H9.4zM6.6 5.5h2.2a1.8 1.8 0 0 1 1.8 1.8v1.1';
const MINIMAP = 'M2.2 3.4h11.6v9.2H2.2zM8.6 8.2h3.6v2.8H8.6z';
const MOON = 'M12.8 9.8A5.4 5.4 0 0 1 6.2 3.2a5.4 5.4 0 1 0 6.6 6.6z';
const SUN = 'M8 5.4a2.6 2.6 0 1 0 0 5.2a2.6 2.6 0 1 0 0-5.2zM8 1.6v1.4M8 13v1.4M1.6 8h1.4M13 8h1.4M3.5 3.5l1 1M11.5 11.5l1 1M3.5 12.5l1-1M11.5 4.5l1-1';
const COMMENT = 'M8 2.6c3.1 0 5.6 2.1 5.6 4.8S11.1 12.2 8 12.2c-.8 0-1.5-.1-2.2-.4L2.6 13.2l.9-2.6C2.8 9.7 2.4 8.6 2.4 7.4 2.4 4.7 4.9 2.6 8 2.6z';
const DOTS = 'M3.4 8h.01M8 8h.01M12.6 8h.01';
/** The small arrow beside what opens a menu. */
const CHEVRON = 'M4.4 6.4L8 10l3.6-3.6';

export const signs = {
  gear: () => <Sign d={GEAR} />,
  envelope: (size = 15) => <Sign d={ENVELOPE} size={size} />,
  plus: () => <Sign d={PLUS} />,
  pencil: () => <Sign d={PENCIL} />,
  bin: () => <Sign d={BIN} />,
  robot: () => <Sign d={ROBOT} />,
  door: () => <Sign d={DOOR} />,
  question: () => <Sign d={QUESTION} size={16} />,
  out: () => <Sign d={OUT} />,
  copy: () => <Sign d={COPY} />,
  sheets: () => <Sign d={SHEETS} />,
  chevron: () => <Sign d={CHEVRON} size={12} />,
  graph: (size = 15) => <Sign d={GRAPH} size={size} />,
  foldAll: () => <Sign d={FOLD_ALL} size={14} />,
  unfoldAll: () => <Sign d={UNFOLD_ALL} size={14} />,
  link: (size = 15) => <Sign d={LINK} size={size} />,
  /** Filled once the thing is pinned. */
  pin: (on = false) => <Sign d={PIN} filled={on} />,
  bookmark: (on = false) => <Sign d={BOOKMARK} filled={on} />,
  share: () => <Sign d={SHARE} />,
  clock: () => <Sign d={CLOCK} />,
  bell: (on = false) => <Sign d={BELL} filled={on} />,
  down: () => <Sign d={DOWN} />,
  up: () => <Sign d={UP} />,
  path: () => <Sign d={PATH} />,
  globe: () => <Sign d={GLOBE} />,
  below: () => <Sign d={BELOW} size={14} />,
  above: () => <Sign d={ABOVE} size={14} />,
  cross: () => <Sign d={CROSS} size={14} />,
  guide: () => <Sign d={GUIDE} />,
  /** Before what a private channel is called; smaller in a line of the side panel. */
  lock: (size = 14) => <Sign d={LOCK} size={size} />,
  archive: (size = 15) => <Sign d={ARCHIVE} size={size} />,
  shield: () => <Sign d={SHIELD} />,
  stop: () => <Sign d={STOP} />,
  pause: () => <Sign d={PAUSE} />,
  play: () => <Sign d={PLAY} />,
  pipeline: (size = 15) => <Sign d={PIPELINE} size={size} />,
  frame: () => <Sign d={FRAME} />,
  prototype: () => <Sign d={PROTOTYPE} />,
  minimap: () => <Sign d={MINIMAP} />,
  moon: () => <Sign d={MOON} />,
  sun: () => <Sign d={SUN} />,
  comment: () => <Sign d={COMMENT} />,
  dots: () => (
    <svg class="sign" viewBox="0 0 16 16" width={15} height={15} fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true">
      <path d={DOTS} />
    </svg>
  ),
  move: () => <Sign d={MOVE} />,
  chat: () => <Sign d={CHAT} />,
  person: () => <Sign d={PERSON} />,
  key: () => <Sign d={KEY} />,
  setUp: (size = 14) => <Sign d={SET_UP} size={size} />,
  seek: (size = 15) => <Sign d={SEEK} size={size} />,
  filter: () => <Sign d={FILTER} />,
  drop: () => <Sign d={DROP} />,
  raise: () => <Sign d={RAISE} size={13} />,
  lower: () => <Sign d={LOWER} size={13} />,
  eye: () => <Sign d={EYE} />,
  bands: () => <Sign d={BANDS} />,
  bolt: () => <Sign d={BOLT} />,
  bars: () => <Sign d={BARS} />,
  back: (size = 16) => <Sign d={BACK} size={size} />,
  on: (size = 12) => <Sign d={ON} size={size} />,
  sort: () => <Sign d={SORT} />,
  topic: (size = 15) => <Sign d={TOPIC} size={size} />,
  page: (size = 15) => <Sign d={PAGE} size={size} />,
  folder: (size = 14) => <Sign d={FOLDER} size={size} />,
  openOut: (size = 16) => <Sign d={OPEN_OUT} size={size} />,
  foldRight: (size = 16) => <Sign d={FOLD_RIGHT} size={size} />,
  panelRight: () => <Sign d={PANEL_RIGHT} />,
  calendar: (size = 13) => <Sign d={CALENDAR} size={size} />,
  /** The product's mark, filled in the colour of what is beside it. */
  mark: (size = 15) => (
    <svg class="sign mark" viewBox={MARK_BOX} width={size} height={size} fill="currentColor" aria-hidden="true">
      {MARK.map((d) => (
        <path key={d} d={d} />
      ))}
    </svg>
  ),
};

/**
 * What stands for a workspace where it has no picture: the first letter
 * of what it is called, on a quiet ground. `none` is what is in no
 * workspace, which is called nothing.
 */
export function Face({ name, none }: { name: string; none?: boolean }) {
  return (
    <span class={none ? 'space-face none' : 'space-face'} aria-hidden="true">
      {none ? '' : letter(name)}
    </span>
  );
}
