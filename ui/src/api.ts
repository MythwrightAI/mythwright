// The daemon's API: one function per thing the client asks for, and the
// shapes of what comes back. Nothing here keeps state.

import type { Holding } from './holding.ts';
import type { BoardRules } from './rules.ts';
import type { Profile } from './profiles.ts';
import type { Carried, Field, Guarded, Row, Saved, Sits, View } from './table.ts';
import type { Area } from './holds.ts';
import type { Start } from './starts.ts';
import type { Seen } from './sees.ts';
import type { Turn } from './agenthistory.ts';
export type { Turn } from './agenthistory.ts';
export type { Start } from './starts.ts';
import type { Beside, Comparison, Counts, Moved } from './comparing.ts';
export type { Beside, BesideRow, Comparison, Counts, Moved, Way } from './comparing.ts';
import type { Run } from './gave.ts';
export type { Run, Step } from './gave.ts';
import type { Device, HubLink } from './devices.ts';
export type { Device, HubLink } from './devices.ts';
import type { Graph } from './graph/shapes.ts';
import type { Brought } from './brought.ts';
import type { Route } from './tryroute.ts';
import type { Kept, SavedData, SavedRequest, SentAnswer } from './saved.ts';
export type { SentAnswer } from './saved.ts';
import { type Elevation, elevating } from './elevate.ts';
import { ApiError, sentOnce } from './sent.ts';
export { ApiError } from './sent.ts';
export type { Diagnostic, Graph, GraphEdge, GraphHook, GraphNode, GraphParam, GraphWatch, Pos } from './graph/shapes.ts';

export type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
export type Fields = Record<string, Json>;

export interface Meta {
  name: string;
  /** The largest file put in a project as it is, pasted or dropped; a daemon from before says nothing. */
  most_file_bytes?: number;
  id: string;
  cli: string;
  /** What a script says a key in before the command line's name (`MW_TOKEN`), as the daemon names it (card 864). */
  token_var?: string;
  version: string;
  /** The build of the client the daemon is serving now; it changes without the daemon restarting. */
  client_build: string | null;
  device: string;
  /** What this factory's profile is called, when it has one; a daemon from before profiles says nothing. */
  profile?: string | null;
  needs_setup: boolean;
  /** The factory's own projects, its parts and the person's notes on them, which its first steps are not about: nothing where it has none, or a daemon from before. */
  own_projects?: (string | null)[];
  signed_in: boolean;
  /** What a new project may start with, in the order it is given; a daemon from before says nothing. */
  project_starts?: Start[];
  /** What can be held, by area, with what may be done in each; a daemon from before says nothing. */
  scopes?: Area[];
  /** What an agent holds where its slot says nothing else. */
  agent_scopes?: string[];
  /** What an agent the factory does not start is invited with where nothing is said. */
  external_scopes?: string[];
  /** When it began draining to stop and the latest it stops, where it was asked to (`ui/src/drained.ts`). */
  draining?: { since: number; until: number } | null;
  /** What every page says across its top, to whoever is signed in (`ui/src/across.ts`): nothing where it says nothing. */
  across?: unknown;
}
export interface Account {
  id: string;
  email: string;
  name: string;
  role: string;
  tier: string;
  created: number;
}
export interface Principal {
  kind: string;
  id: string;
  name: string;
  scopes: string[];
  /** What this person holds only once elevated (`elevate.ts`); nothing for a program. */
  held_back?: string[];
}
export interface Me {
  principal: Principal;
  actor: string;
  account: Account | null;
  tier: string;
  can_invite: boolean;
  /** Whether the account has a password to sign in with besides a link: an owner the factory made has none until they set one. */
  password?: boolean;
  /** Until when this session is elevated, and how: nothing where it is not, or a daemon from before. */
  elevation?: Elevation | null;
}
/** The factory's own bot in a channel, and the commands it takes: how each is written, and what it does. */
export interface Speaker {
  name: string;
  usual: string;
  commands: { written: string; does: string }[];
  /** The most it may ask where somebody narrowed it; nothing for what its commands reach (`reaches`). A daemon from before says neither. */
  holds?: string[] | null;
  reaches?: string[];
}

export interface Project {
  id: string;
  name: string;
  path: string;
  brownfield: boolean;
  /** Whether a file of its own may stand in for a blueprint that ships. One made of a folder that was already there is not, until the factory's owner says so. */
  trusted: boolean;
  created: number;
  /** Whose its folder is: one whoever added it said, or one the factory made for it since nobody said one. A daemon from before says nothing of it. */
  folder?: 'given' | 'own';
  /** Whether its folder is a git repository of its own, which has a Git page. A daemon from before says nothing of it. */
  repository?: boolean;
}
export interface Entry {
  path: string;
  name: string;
  dir: boolean;
  size: number;
  modified: number;
}
export interface Member {
  actor: string;
  name: string;
  /** Whether they manage the channel (`managed.ts`): said only where it is so. */
  manages?: boolean;
}
export interface Channel {
  id: string;
  name: string;
  project: string | null;
  topic: string;
  created: number;
  members: Member[];
  /** Kept to its members: read by whoever is in it and nobody else. Its `name` is then its own id, and it is called its `title`. */
  kept?: boolean;
  title?: string;
  /** Of a kept one: its agents are asked nowhere else. */
  alone?: boolean;
  /** Of a kept one: it is a conversation (`conversed.ts`), listed in its members' inboxes and not among the channels. */
  conversation?: boolean;
  /** When it was archived and by whom (`archived.ts`): read as before, and nothing said there. */
  archived?: { at: number; by: string; name: string };
}
/** Something attached to a message: a picture, a document, anything. */
export interface Attachment {
  id: string;
  name: string;
  /** What kind of thing it is, as a media type. */
  media: string;
  size: number;
  /** Where it is a file of a project posted as that file: which, and what it is now as the reader may read it (`posted.ts`). */
  file?: { project: string; path: string; state?: 'there' | 'gone' | 'kept' };
}
export interface Message {
  id: string;
  channel: string;
  author: string;
  author_name: string;
  body: string;
  reply_to: string | null;
  /** For an agent's message: the model that wrote it, when that is known. */
  model?: string | null;
  /** The message this one is said under, when it is part of a thread. */
  thread?: string | null;
  /** How many messages have been said under this one. */
  replies?: number;
  /** What is attached to it. */
  attachments?: Attachment[];
  /** For one a blueprint's step said: which, and in which run. The name on it is the bot's it was said as. */
  said_by?: { blueprint: string; instance: string; run: string; step: string; detail?: string; about_run?: string } | null;
  /** What its author marked it as: a plan, or something for agents to discuss (`kernel::discussed::MARKS`). */
  mark?: string | null;
  /** The project it is about, where whoever said it works for one: a fleet's bot or agents, in a channel several share (`fleetchannel.ts`). */
  about?: string | null;
  created: number;
}
export interface Item {
  id: string;
  project: string;
  number: number;
  title: string;
  body: string;
  status: string;
  assignee: string | null;
  labels: string[];
  /** The day it is wanted by, `2026-11-30`, where its board keeps one. */
  due?: string | null;
  /** How it came to be where it is, as its board wrote it with the move: where from, the kind of actor, what was said, how many moves. */
  moved?: string[];
  /** How many more rounds than its stage allows it was given, all told, where it was given any. */
  given?: number;
  /** Its own review policy, each field where it says one and over its column's (`cardreview.ts`). */
  seats?: number | null;
  needed?: number | null;
  picks?: string | null;
  seating?: string | null;
  decides?: string | null;
  /** What else its board keeps of it: the fields its blueprint declared beyond a card's own, where the card has one. */
  more?: Record<string, unknown>;
  position: number;
  created_by: string;
  created: number;
  updated: number;
  /** When it was last edited and by whom (`stamps.ts`). */
  edited?: number | null;
  edited_by?: string | null;
}
/** A line of a record's history: an event that happened to it, as it was put into words then. */
export interface HistoryLine {
  seq: number;
  ts: number;
  topic: string;
  /** Who did it, as the journal has them: `agent:builder`. */
  actor: string | null;
  /** Who did it, by name. */
  who: string;
  said: string;
  /** What the event said of itself: for a line that is something said on a card, the words and whose they are. */
  data?: Record<string, unknown> | null;
}
export interface Board {
  project: string;
  columns: string[];
  items: Item[];
  /** Where it was read a column's window at a time (`first`): for each column, how many cards it has, the order it was read in and where to read on. */
  windows?: Record<string, ColumnWindow>;
  /** Of the cards left out, those part of another: `[id, column, part_of]`. */
  rest?: [string, string, string][];
  /** What the cards answered are part of or wait on, where it was left out, by its id: what it is called. */
  called?: Record<string, string>;
  /** What the cards answered wait on, where it was left out, by its id: the column it is in (`blocked.ts`). */
  ends?: Record<string, string>;
  /** Read a page at a time: the page of each column in hand where it is not the first, and the cards read as it (`longcolumns.ts`). */
  pages?: Record<string, number>;
  held?: Record<string, string[]>;
}
/** One column of a board read a window at a time (`longcolumns.ts`). */
export interface ColumnWindow {
  total: number;
  /** The order it was read in: `placed`, `arrived` (a long column as placed, from where cards arrive), `newest`, `priority`, `due`. */
  sort: string;
  after: string | null;
}
/** How a board is read a column's window at a time: how many of each, and in which order each column is shown. */
export interface Firsts {
  first: number;
  sort: string;
  lanes: Record<string, string>;
}
/** Records a blueprint declared for a project: what they are made of and where they are kept. */
export interface Collection extends Sits, Guarded {
  project: string;
  name: string;
  fields: Field[];
  /** The ways it is laid out, each under a name: the blueprint's, and the ones people `saved`; and for each the fields it leaves out, where it says. */
  views: View[];
  /** `local`: this installation's database. `files`: one file a record, in the project. `service`: a store service a blueprint hosts, at `at`. `documents`: the Markdown files of the folder `at` of the project, as they are. */
  store: 'local' | 'files' | 'service' | 'documents' | 'mockups';
  /** For one kept by a store service: the address the service answers at. For a library: the folder its documents are in. */
  at?: string | null;
  /** The instance whose blueprint declared it; or the type it is of, as `type:<name>` (`typesof.ts`), which is no instance. */
  owner: string | null;
  /** The type it is of, and at which version, where a type made it (card 865, G4). */
  type?: string;
  type_version?: number;
  /** For a library: `beside` where its documents' own fields are kept in the factory's own data and not written into the files. */
  fields_kept?: 'beside';
  /** What the reader changed of its views and keeps to themselves until saved for everybody, each as the view would be (`drafts.ts`). */
  drafts?: View[];
}
export interface Slot {
  name: string;
  adapter: string;
  model: string | null;
  project: string | null;
  /** The role it is in within its project's team (`tutor`, `worker`), where it has one. */
  role?: string;
  instructions: string;
  scopes: string[];
  permission_mode: string;
  /** Whether its program is started behind a wall, shown its work and little else of the device. */
  wall?: boolean;
  /** What else it is shown there, to read and to change. */
  reads?: string[];
  changes?: string[];
  /** What it may do with its project's repository there: `off`, `read`, `commit` or `write`. */
  git?: string;
  /** What its program sees of this device as walls are held while the daemon runs, in its words (`ui/src/sees.ts`). */
  sees?: Seen;
  /** What its model is called, as far as the daemon knows without asking its program. */
  model_name?: string | null;
  /** Whether its program may use the web unasked; a daemon from before says nothing. */
  web?: boolean;
  /** The key of what is running that brings it up and counts it (a fleet, by its row), where something does. */
  held_by?: string;
  /** What stopping it does to what waits for it (`fail`, `keep`, `hand_on`); a daemon from before says nothing. */
  on_stop?: string;
  active: boolean;
  created: number;
  updated: number;
}
/** Something an agent can run on: an installed extension, a configured program, or the built-in assistant. */
export interface Provider {
  name: string;
  title: string;
  description: string;
  kind: 'extension' | 'command' | 'builtin';
  /** Whether its program is installed on the daemon's device. */
  available: boolean;
  /** How its models are known: asked of its program, listed by its package, or not at all. */
  models: 'asked' | 'listed' | 'none';
  /** The permission modes an agent on it can be held to. */
  permissions?: string[];
}
/** How much an agent may do unasked: `read`, `edit` or `full`, and what each means. */
export interface PermissionMode {
  name: string;
  means: string;
}
/** An extension package, installed or on offer. */
/** A secret the factory keeps, by name, and what names it. What it is, nothing says. */
export interface Secret {
  name: string;
  /** When it was set, and nothing for one that is named somewhere and was never set. */
  set: number | null;
  set_by: string | null;
  kept: boolean;
  named: {
    agents: { name: string; project: string | null; variable: string; active: boolean }[];
    services: { name: string; instance: string; project: string | null; variable: string }[];
    instances: { id: string; blueprint: string; key: string | null; project: string | null }[];
  };
}

export interface Extension {
  name: string;
  title: string;
  description: string;
  /** The program it runs (none, for a package that names none), and whether that is installed on the daemon's device. */
  program: string;
  available: boolean;
  /** What the package says to someone who does not have its program. */
  install: string;
  /** Whether agents can run on it. */
  agent: boolean;
  /** The actions it brings, each a way its program is run, described as every action is. */
  actions: ActionSpec[];
  /** The blueprints it brings, each by the name it is found by (`<package>/<name>`); none from a daemon from before. */
  blueprints?: string[];
  /** Installed, and not the one of its name that came with this version; `differs` says where (`came.ts`). */
  behind?: boolean;
  differs?: { words: string };
}
export interface Model {
  id: string;
  label: string;
  note: string;
  /** The one the provider uses when none is named. */
  default: boolean;
}
export interface ActionSpec {
  name: string;
  summary: string;
  args: { name: string; type: string; required: boolean; help: string }[];
  /** Takes arguments beyond those listed. */
  open: boolean;
  capability: string | null;
  outputs: [string, string][];
  idempotent: boolean;
}
/** The text an instance is behind, and how it would come to run it. */
export interface Behind {
  /** The revision of the text now there for its blueprint. */
  revision: string;
  /** What that text calls its own version, where it says. */
  version: string | null;
  /** `in_place`: where it is, with nothing run again, when what started it or it itself is applied again. `carried`: where it is, with what the text says under `on_update` done in place of its steps, when what started it or it itself is applied again. `again`: only by being applied again itself, which runs its steps again. `unfit`: not as the text stands, which does not check here. */
  takes: 'in_place' | 'carried' | 'again' | 'unfit';
  /** The same as a sentence, with what to do. */
  why: string;
  /** What moved between the text it runs and the one now there, a few words for each thing. */
  changed?: string[];
}
export interface Instance {
  id: string;
  blueprint: string;
  /** Which text it runs. */
  revision: string;
  /** What that text calls its own version, where it says. */
  version?: string | null;
  /** Said of one that is alive when the text now there for its blueprint is not the one it runs. */
  behind?: Behind | null;
  params: Fields;
  state: Fields;
  status: 'starting' | 'active' | 'done' | 'failed' | 'stopped';
  parent: string | null;
  key: string;
  target: string | null;
  project: string | null;
  environment?: string;
  /** Its labels (`pipeline`): its blueprint's, with what a person added, less what they removed (`labelsOf` reads them). */
  labels: string[];
  /** What everything measured under it also carries, as the step that started it said with `labels:`. */
  measured?: Record<string, string>;
  /** The conductor that looks after it, by its process's id, where one does. */
  supervisor?: string | null;
  /** What its conductor decided of its failure, where it failed and that was decided: told, or nothing done. */
  decided?: 'told' | 'nothing' | null;
  holds: string[];
  error: string | null;
  created: number;
  updated: number;
}
export interface InstanceDetail {
  instance: Instance;
  source: string;
  runs: Run[];
  children: Instance[];
  graph: Graph | null;
  /** What the blueprint it runs says of itself, for one that runs a blueprint; none for a text's. */
  blueprint?: import('./behaving.ts').Meta | null;
}
export interface Applied {
  instance: string;
  /** Which instance that is, as everything that names one says it: the blueprint it runs and its key. A daemon from before says neither. */
  blueprint?: string; key?: string;
  run: string | null;
  created: boolean;
  changed: boolean;
  /** For an instance that was there and now runs something else: how it came to it. Its steps ran again, it was carried over (`on_update`), or it took the text where it was and nothing ran. */
  took?: 'again' | 'carried' | 'in_place';
  /** How the run it started went, when it was waited for. */
  finished?: { status: string; error: string | null } | null;
  /** What became of the blueprints that ship among those it reaches, where they are other than it was applied with: left as they were, or taken. */
  reached?: { taken: Moved[]; left: Moved[] };
  /** What the daemon had to say of the apply beside its outcome: a file of the project's own passed over, or what the project lacks that this cannot work without (a fleet, and no board), with the command that gives it. */
  said?: string[];
}
export interface LogLine {
  line: number;
  ts: number;
  stream: string;
  text: string;
}
export interface Service {
  /** The project its instance was applied for, when it was for one. */
  project?: string | null;
  name: string;
  instance: string;
  status: 'starting' | 'healthy' | 'unhealthy' | 'exited' | 'stopped' | 'failed';
  pid: number;
  port: number;
  restarts: number;
  last_exit: number | null;
  reason: string | null;
  since: number;
  command: string;
}
export interface Router {
  project?: string | null;
  name: string;
  instance: string;
  host: string;
  listen: number;
  backends: { target: string; weight: number; connections: number; failures: number }[];
}
export interface Resources {
  cpus: number;
  load1: number | null;
  total_mem_mb: number;
  free_mem_mb: number;
  free_disk_mb: number | null;
  os: string;
  arch: string;
  host: string;
}
export interface Fleet {
  device: { name: string; id: string; resources: Resources | null; address: string };
  instances: Instance[];
  services: Service[];
  routers: Router[];
  agents: Slot[];
  devices: Device[];
  hub: HubLink | null;
  /** The number of the last event there was when this was read. */
  last_seq: number;
  /** The place to follow events from after this reading: handed back as it is, never read. */
  cursor: string;
}
export interface Hit {
  reference: string;
  kind: 'file' | 'message' | 'card' | 'document' | 'record' | 'topic' | 'project' | 'channel' | 'person' | 'agent' | 'run';
  project: string | null;
  title: string;
  snippet: string;
  /** Where it is, in words, where that says more than its project: a row's table, a page's wiki, a document's library. */
  place?: string | null;
  /**
   * What opens it: a file's or a document's `path` (a document's with the `line` and the words of the heading nearest
   * what matched),
   * a message's `channel` and `id`, a card's `id`, a row's `id`, `at` and `table` (and `reply`, the number something
   * said on a topic was said at), a project's `id`, a channel's `channel`, somebody's `actor` and `name`, a blueprint
   * applied's `instance` and a run's `run`.
   */
  link: { path?: string; line?: number; heading?: string | null; channel?: string; id?: string; at?: string; table?: string; reply?: number; actor?: string; name?: string; instance?: string; run?: string };
}
/** How far the search's index is. Its counts take in what others may not read, so only whoever manages the factory is told them. */
export interface Progress {
  phase: 'idle' | 'scanning' | 'indexing';
  done?: number;
  total?: number;
  docs?: number;
}
export interface Stats {
  count: number;
  errors: number;
  error_rate: number;
  avg: number;
  /** Every value added up. */
  sum: number;
  min: number;
  max: number;
  p50: number;
  p95: number;
}
export interface Series {
  name: string;
  /** What its values are of, where they are not a length of time: `usd`, `tokens`. */
  unit?: string;
  labels: Record<string, string>;
  total: Stats;
  points: [number, Stats][];
}
export interface Credential {
  id: string;
  kind: string;
  subject: string;
  name: string;
  scopes: string[];
  created: number;
  revoked: number | null;
  /** The key it was made with, which revokes it with itself. */
  made_with?: string | null;
}
export interface FleetEvent {
  seq: number;
  ts: number;
  topic: string;
  source?: { device?: string; instance?: string; run?: string; step?: string; actor?: string };
  data: any;
}

/**
 * What the daemon's refusals mean for the page as a whole: the session is no
 * longer good, or the daemon does not have a route this client expects, which
 * happens when the client was updated and the daemon has not been.
 */
export const session = { onExpired: () => {}, onBehind: () => {} };

/**
 * The key this page was given when its person signed in, which goes with
 * everything it asks. A browser sends the session's cookie to every port of
 * the machine and with any link followed there, so the daemon takes the
 * cookie only together with this, which is kept where no other page on the
 * machine can read it: storage is a page's own by its port, and a cookie is
 * not.
 */
const PAGE_KEY = 'page-key';

export function pageKey(): Record<string, string> {
  try {
    const key = typeof localStorage === 'undefined' ? null : localStorage.getItem(PAGE_KEY);
    return key ? { 'x-page-key': key } : {};
  } catch {
    return {};
  }
}

// What this page says in the address of what its browser fetches by itself
// (a picture, something attached, the stream of events), beside the cookie:
// such a request cannot carry the key, and the cookie, which a browser hands
// to whatever else listens on the machine, reads nothing alone. It is given
// with the key and is not the key.
const PAGE_SHOWS = 'page-shows';

function keepPageKey(key: string | null | undefined, shows?: string | null): void {
  try {
    if (typeof localStorage === 'undefined') return;
    if (key) localStorage.setItem(PAGE_KEY, key);
    else localStorage.removeItem(PAGE_KEY);
    if (key && shows) localStorage.setItem(PAGE_SHOWS, shows);
    else localStorage.removeItem(PAGE_SHOWS);
  } catch {
    /* storage that is refused: the page signs in again when it is opened again */
  }
}

export function pageShows(): string | null {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage.getItem(PAGE_SHOWS);
  } catch {
    return null;
  }
}

/** An address the browser fetches by itself, saying which page asks. */
export function shown(address: string): string {
  const shows = pageShows();
  if (!shows) return address;
  return `${address}${address.includes('?') ? '&' : '?'}by=${encodeURIComponent(shows)}`;
}

/** Where a project's file is fetched as it is, by the page or its browser: a picture drawn, a video played. */
export const projectFileUrl = (project: string, path: string) => shown(`/api/projects/${encodeURIComponent(project)}/raw?path=${encodeURIComponent(path)}`);

/** `keepalive`: sent so that the browser finishes sending it after the page is gone (closed, reloaded), for what is to be kept as it goes. */
export async function call<T>(method: string, path: string, body?: unknown, how: { keepalive?: boolean } = {}): Promise<T> {
  return asked<T>(method, path, body, how).catch(async (err) => {
    // Refused for want of elevated access: asked once more, once the person confirmed it's them (`elevate.ts`).
    if (err instanceof ApiError && err.kind === 'elevate' && (await elevating.confirm(err.message, `${method} /api${path.split('?')[0]}`))) return asked<T>(method, path, body, how);
    throw err;
  });
}

async function asked<T>(method: string, path: string, body?: unknown, how: { keepalive?: boolean } = {}): Promise<T> {
  const send = () =>
    fetch(`/api${path}`, {
      method,
      keepalive: how.keepalive,
      headers: { ...pageKey(), ...(body === undefined ? {} : { 'content-type': 'application/json' }) },
      body: body === undefined ? undefined : JSON.stringify(body),
      credentials: 'same-origin',
    });
  const response = await sentOnce(method, send);
  const text = await response.text();
  let parsed: any = null;
  try {
    parsed = text ? JSON.parse(text) : null;
  } catch {
    /* not JSON: an error page from something in between */
  }
  if (!response.ok) {
    if (response.status === 401 && !path.startsWith('/auth/')) session.onExpired();
    if (parsed?.error?.kind === 'no_such_route') session.onBehind();
    const message = parsed?.error?.message ?? parsed?.error ?? parsed?.message ?? `The request failed (${response.status}).`;
    throw new ApiError(response.status, parsed?.error?.kind ?? parsed?.kind ?? 'error', String(message));
  }
  return parsed as T;
}

/** Sends a file as it is to `path` (`/records/<id>/attachments`, a channel's), named by its name, saying what it is. */
export async function upload<T>(path: string, file: File): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`/api${path}${query({ name: file.name || 'pasted' })}`, {
      method: 'POST',
      headers: { ...pageKey(), ...(file.type ? { 'content-type': file.type } : {}) },
      body: file,
      credentials: 'same-origin',
    });
  } catch {
    throw new ApiError(0, 'unavailable', 'The daemon is not answering.');
  }
  const parsed = await response.json().catch(() => null);
  if (!response.ok) {
    const large = response.status === 413 ? `${file.name} is too large to attach.` : null;
    throw new ApiError(response.status, parsed?.error?.kind ?? 'error', large ?? String(parsed?.error?.message ?? `It could not be attached (${response.status}).`));
  }
  return parsed as T;
}

/**
 * Sends a file to be put in `folder` of a project as it is
 * (`POST /api/projects/{id}/files`), telling `progress` how much of it has
 * gone: a picture of tens of megabytes takes a while. What the daemon
 * names it and how a page shows it is what comes back.
 */
export function bringFile(project: string, folder: string, file: File, progress: (sent: number, total: number) => void): Promise<Brought> {
  return new Promise((done, failed) => {
    const sending = new XMLHttpRequest();
    sending.open('POST', `/api/projects/${encodeURIComponent(project)}/files${query({ folder, name: file.name })}`);
    for (const [name, value] of Object.entries(pageKey())) sending.setRequestHeader(name, value);
    if (file.type) sending.setRequestHeader('content-type', file.type);
    sending.withCredentials = true;
    sending.upload.onprogress = (event) => progress(event.loaded, event.lengthComputable ? event.total : file.size);
    sending.onerror = () => failed(new ApiError(0, 'unavailable', 'The daemon is not answering.'));
    sending.onload = () => {
      let parsed: { error?: { kind?: string; message?: string } } | null = null;
      try {
        parsed = JSON.parse(sending.responseText);
      } catch {
        /* said below */
      }
      if (sending.status >= 200 && sending.status < 300) return done(parsed as unknown as Brought);
      const large = sending.status === 413 ? `${file.name || 'That file'} is too large to put in here.` : null;
      failed(new ApiError(sending.status, parsed?.error?.kind ?? 'error', large ?? String(parsed?.error?.message ?? `It could not be put in (${sending.status}).`)));
    };
    sending.send(file);
  });
}

function query(params: Record<string, string | number | boolean | string[] | undefined | null>): string {
  // A word that is several things is said once for each (`project=a&project=b`).
  const parts = Object.entries(params)
    .flatMap(([key, value]) => (Array.isArray(value) ? value : [value]).map((one) => [key, one] as const))
    .filter(([, value]) => value !== undefined && value !== null && value !== '')
    .map(([key, value]) => `${key}=${encodeURIComponent(String(value))}`);
  return parts.length ? `?${parts.join('&')}` : '';
}

const id = encodeURIComponent;

/** What a search answers: what it found, how far the index is, what it searched instead where words that found nothing were tried as near ones, and the filters it passed over and why. */
export interface Searched {
  hits: Hit[];
  index: Progress;
  instead?: string | null;
  unread?: string[];
}

/** How many a search is asked for. As many as that found may not be all there are. */
export const SEARCH_LIMIT = 30;

export const api = {
  meta: () => call<Meta>('GET', '/meta'),
  /** The factories on this device that have a profile, and where each can be opened from this page. */
  profiles: () => call<{ profiles: Profile[] }>('GET', '/profiles').then((r) => r.profiles),
  /** Another profile on this device started over: its factory stopped, and its data folder put aside, dated. */
  resetProfile: (name: string) => call<{ profile: string; data: string; aside: string }>('POST', `/profiles/${encodeURIComponent(name)}/reset`, {}),
  me: () => call<Me>('GET', '/me'),
  // Signed in as a page: the session is the browser's cookie, and the key
  // that goes with it is this page's to keep.
  register: (body: { email: string; name: string; password: string; invite?: string }) =>
    call<{ account: Account; page?: string; shows?: string }>('POST', '/auth/register', { ...body, page: true }).then((signed) => {
      keepPageKey(signed.page, signed.shows);
      return signed;
    }),
  login: (body: { email: string; password: string }) =>
    call<{ account: Account; page?: string; shows?: string }>('POST', '/auth/login', { ...body, page: true }).then((signed) => {
      keepPageKey(signed.page, signed.shows);
      return signed;
    }),
  /** A link that signs somebody in once (`mw open`), traded for this page's session. */
  link: (once: string) =>
    call<{ account: Account; page?: string; shows?: string }>('POST', '/auth/link', { once, page: true }).then((signed) => {
      keepPageKey(signed.page, signed.shows);
      return signed;
    }),
  /** For a page that signed in before it was given what it shows with its key: asks for it, once. */
  learnShows: async (): Promise<void> => {
    const key = pageKey()['x-page-key'];
    if (!key || pageShows()) return;
    const answer = await call<{ shows: string }>('GET', '/auth/shows').catch(() => null);
    if (answer?.shows) keepPageKey(key, answer.shows);
  },
  logout: () => call<unknown>('POST', '/auth/logout', {}).finally(() => keepPageKey(null)),
  /** Ends every session of whoever asks, wherever each was begun: how many, and how many of their keys go on. */
  logoutEverywhere: () => call<{ sessions: number; keys: number }>('POST', '/auth/logout', { everywhere: true }).finally(() => keepPageKey(null)),

  /** The projects, with the folder the factory makes them in (`projects_folder`), as their paths begin: a daemon from before says none. */
  projects: () => call<{ projects: Project[]; projects_folder?: string }>('GET', '/projects'),
  /** The factory's own bot: what it is called, and what it takes when it is written to. */
  speaker: () => call<Speaker>('GET', '/system/speaker'),
  /** Adds a project, with what it is to start with by name, each with what its blueprint is handed where it says, or a row of one's own (`true`: whatever the factory's default starts with unless said; `{ setup, rows }`: of a setup it keeps), each applied as whoever is signed in; what it could not be given is said in `set_up.left`. */
  /** `channel`: a channel there is for its fleet to report in, in the place of one of its own. */
  createProject: (name: string, setUp: unknown[] | { setup: string; rows: unknown[] } | boolean, workspace?: string, path?: string, channel?: string) =>
    call<Project & { set_up?: { left?: string[] } & Record<string, string | string[] | undefined> }>('POST', '/projects', { name, set_up: setUp, workspace, path, channel }),
  tree: (project: string) => call<{ entries: Entry[] }>('GET', `/projects/${id(project)}/tree`).then((r) => r.entries),
  /** Has the daemon look at a project's folder for what was changed outside it. */
  scanProject: (project: string) => call<{ changes: unknown[] }>('POST', `/projects/${id(project)}/scan`, {}),
  readFile: (project: string, path: string) =>
    call<{ content: string }>('GET', `/projects/${id(project)}/file${query({ path })}`).then((r) => r.content),
  /** Whether a path is a file of a project the reader may read, as its entry, with nothing of it read: refused as reading it would be. */
  fileThere: (project: string, path: string) => call<Entry>('GET', `/projects/${id(project)}/file${query({ path, head: true })}`),
  /** `base`: what the file was when it was changed here, so that what was saved of it meanwhile is merged with it (a design file's, `merged`). */
  writeFile: (project: string, path: string, content: string, base?: string) =>
    call<{ merged?: string }>('PUT', `/projects/${id(project)}/file`, base === undefined ? { path, content } : { path, content, base }),
  /** The same, as the page goes (`keepalive`): a document that saves itself saves what was typed as its window is closed. */
  writeFileLeaving: (project: string, path: string, content: string) => call<unknown>('PUT', `/projects/${id(project)}/file`, { path, content }, { keepalive: true }),
  /** A file that is not there yet; refused where anything is there under its name. */
  newFile: (project: string, path: string, content: string) => call<Entry>('PUT', `/projects/${id(project)}/file`, { path, content, new: true }),
  /** An empty folder, with the folders it is in; refused where anything is there under its name. */
  makeFolder: (project: string, path: string) => call<Entry>('POST', `/projects/${id(project)}/folders`, { path }),
  removeFile: (project: string, path: string) =>
    call<unknown>('DELETE', `/projects/${id(project)}/file${query({ path })}`),
  initFleet: (project: string) => call<unknown>('POST', `/projects/${id(project)}/fleet`, {}),

  apply: (body: { project?: string | null; environment?: string; path?: string; source?: string; blueprint?: string; key?: string; params?: Fields; labels?: Record<string, string>; force?: boolean; take?: boolean; wait?: boolean }) =>
    call<Applied>('POST', '/apply', body),
  instances: (params: { live?: boolean; project?: string | string[]; limit?: number; supervisor?: string; label?: string } = {}) =>
    call<{ instances: Instance[] }>('GET', `/processes${query(params)}`).then((r) => r.instances),
  /** Adds labels to a process and takes others from it: its labels now. */
  labelProcess: (instance: string, change: { add?: string[]; remove?: string[] }) =>
    call<{ id: string; labels: string[] }>('PUT', `/processes/${id(instance)}/labels`, { add: change.add ?? [], remove: change.remove ?? [] }),
  /** Each conductor, the factory's first (`@`). */
  conductors: () => call<{ conductors: import('./conductors.ts').Conducting[] }>('GET', '/conductors').then((r) => r.conductors),
  /** The conductor of a project (`@` for the factory's), what it looks after and what of its project failed. */
  conductor: (project: string) => call<import('./conductors.ts').ConductorRead>('GET', `/conductors/${id(project)}`),
  /** Applies the conductor of a project again now (`@` for the factory's). */
  applyConductor: (project: string) => call<{ project: string; process: string; created: boolean }>('POST', `/conductors/${id(project)}/apply`, {}),
  instance: (instance: string) => call<InstanceDetail>('GET', `/processes/${id(instance)}`),
  /** The resource types kept (card 865, G4). */
  types: () => call<{ types: import('./typesof.ts').KeptType[] }>('GET', '/types').then((r) => r.types),
  /** A type saved: whole, or from a group's table as it is declared now (`{ from: { group, table }, says }`). */
  saveType: (name: string, body: unknown) => call<{ type: import('./typesof.ts').KeptType; changed: boolean }>('PUT', `/types/${id(name)}`, body),
  removeType: (name: string) => call<unknown>('DELETE', `/types/${id(name)}`),
  /** What using or updating a type in a group comes to, with nothing written. */
  typePlan: (name: string, group: string) => call<import('./typesof.ts').TypePlan>('GET', `/types/${id(name)}/plan${query({ group })}`),
  /** Uses a type in a group, or updates it there. */
  useType: (name: string, group: string, doing: 'use' | 'update') => call<{ process?: string | null }>('POST', `/types/${id(name)}/${doing}`, { group }),
  stopInstance: (instance: string) => call<unknown>('POST', `/processes/${id(instance)}/stop`, {}),
  /** The comparisons there are, the oldest first; of one project where one is given. */
  comparisons: (project?: string) =>
    call<{ comparisons: Comparison[] }>('GET', `/comparisons${query({ project })}`).then((answer) => answer.comparisons),
  /** One comparison, and every measurement taken under it by the way it was taken under. */
  comparison: (name: string) => call<{ comparison: Comparison; measured: Series[]; beside: Beside }>('GET', `/comparisons/${id(name)}`),
  compare: (asked: { name: string; project?: string | null; of: string; per?: string; also?: string[]; counts?: Counts; ways: { name: string; share?: number; blueprint?: string; source?: string; with?: Fields; prompts?: Record<string, string> }[] }) =>
    call<Comparison>('POST', '/comparisons', asked),
  /** Ends one; `goes` is the way everything goes from then on, as it is written where none. */
  endComparison: (name: string, goes?: string) => call<Comparison>('POST', `/comparisons/${id(name)}/end`, { goes: goes ?? null }),
  runs: (params: { instance?: string; project?: string | string[]; limit?: number } = {}) =>
    call<{ runs: Run[] }>('GET', `/runs${query(params)}`).then((r) => r.runs),
  run: (run: string) => call<Run>('GET', `/runs/${id(run)}`),
  stepLog: (run: string, step: string) =>
    call<{ lines: LogLine[] }>('GET', `/runs/${id(run)}/steps/${id(step)}/log`).then((r) => r.lines),

  channels: () => call<{ channels: Channel[] }>('GET', '/channels').then((r) => r.channels),
  /** Makes a channel: a project's, or the own of the workspace said; with neither, the usual workspace's own. */
  createChannel: (name: string, project?: string, workspace?: string, kept = false, alone = false) =>
    call<Channel>('POST', '/channels', { name, project, workspace, kept, alone }),
  /** The door of a channel kept to its members: an open one kept, a kept one opened again, somebody leaving or an agent taken out, and whether its agents are asked nowhere else. */
  keepChannel: (channel: string) => call<Channel>('POST', `/channels/${id(channel)}/keep`, {}),
  openChannel: (channel: string, name?: string) => call<Channel>('POST', `/channels/${id(channel)}/open`, { name }),
  leaveChannel: (channel: string, agent?: string) => call<{ channel: string; left: string }>('POST', `/channels/${id(channel)}/leave`, { agent }),
  aloneChannel: (channel: string, alone: boolean) => call<Channel>('PUT', `/channels/${id(channel)}/alone`, { alone }),
  /** Takes a channel away with what was said in it; `force`, although something that is running says it posts there. */
  removeChannel: (id: string, force = false) => call<{ id: string; name: string; trash?: string | null; kept?: number | null }>('DELETE', `/channels/${encodeURIComponent(id)}${force ? '?force=true' : ''}`),
  messages: (channel: string) =>
    call<{ messages: Message[] }>('GET', `/channels/${id(channel)}/messages${query({ limit: 200 })}`).then((r) => r.messages),
  /** A message and what has been said under it, oldest first. */
  thread: (channel: string, message: string) =>
    call<{ messages: Message[] }>('GET', `/channels/${id(channel)}/messages${query({ thread: message })}`).then((r) => r.messages),
  /** Says something in a channel, or with `thread`, under one of its messages; with what was put there to go with it. */
  post: (channel: string, body: string, thread?: string, attachments: string[] = [], mark?: string) =>
    call<Message>('POST', `/channels/${id(channel)}/messages`, { body, thread, attachments, mark }),
  /** Puts a file where the next message in a channel can take it with it. The file is sent as it is. */
  attach: (channel: string, file: File) => upload<Attachment>(`/channels/${id(channel)}/attachments`, file),
  /** An attachment that is a page, as it is to be shown: its own HTML with a start put ahead of it. */
  view: async (attachment: string): Promise<string> => {
    const response = await fetch(`/api/attachments/${id(attachment)}/view`, { credentials: 'same-origin', headers: pageKey() }).catch(() => null);
    if (!response?.ok) throw new ApiError(response?.status ?? 0, 'error', 'This page could not be read.');
    return response.text();
  },
  /** Where the file of an attachment is fetched from. */
  attachmentUrl: (attachment: string) => shown(`/api/attachments/${id(attachment)}`),
  /** The people with an account on this installation. */
  people: () => call<{ people: Member[] }>('GET', '/people').then((answer) => answer.people),
  /** Adds a person who has an account here to a channel. */
  addPerson: (channel: string, actor: string) => call<Channel>('POST', `/channels/${id(channel)}/members`, { actor }),
  bringIn: (channel: string, body: { name: string; adapter?: string; model?: string; instructions?: string; permission_mode?: string; scopes?: string[] }) =>
    call<{ agent: Slot; channel: Channel }>('POST', `/channels/${id(channel)}/agents`, body),

  /** The board, every card of it; or, with `firsts`, each column's first window (`longcolumns.ts`). */
  board: (project: string, firsts?: Firsts) =>
    call<Board>('GET', `/board/${id(project)}${firsts ? query({ first: firsts.first, sort: firsts.sort, lanes: Object.keys(firsts.lanes).length ? JSON.stringify(firsts.lanes) : undefined }) : ''}`),
  /** One card as the board lists it: read in place of the board where one card was heard to change. */
  boardItem: (item: string) => call<Item>('GET', `/board/items/${id(item)}`),
  /** The next window of a column of a board, in the order its window says, from where the last left off; or a page of it, by the rank of its first card. */
  columnCards: (project: string, column: string, sort: string, after: string | null, page?: { at: number; limit: number }) =>
    call<{ cards: Item[]; after: string | null; total: number; sort: string }>('GET', `/board/${id(project)}/columns/${id(column)}/cards${query({ sort, after, at: page?.at, limit: page?.limit })}`),
  /** Who has each card of a board just now: agents' turns on them not over, and work for them that is no agent's (`holding.ts`). */
  holding: (project: string) => call<Holding>('GET', `/board/${id(project)}/holding`),
  /** A board's rules, column by column, in sentences with the bot's name (`rules.ts`). */
  boardRules: (project: string) => call<BoardRules>('GET', `/board/${id(project)}/rules`),
  /** A board's columns arranged, left to right: kept as the board's own through its blueprint applied again. */
  boardColumns: (project: string, columns: string[]) => call<{ columns: string[] }>('POST', `/board/${id(project)}/columns`, { columns }),
  /**
   * A project's board and where its cards are kept, or `null` when no
   * blueprint has made it one. What the project has is asked first, so that
   * having no board, which is how every project starts, is not an error.
   */
  boardIfAny: async (project: string, firsts?: Firsts): Promise<{ board: Board; store: Collection['store']; table: Collection } | null> => {
    const declared = (await api.collections(project)).find((one) => one.name === 'board');
    return declared ? { board: await api.board(project, firsts), store: declared.store, table: declared } : null;
  },
  /** The tables declared for a project. */
  collections: (project: string) =>
    call<{ collections: Collection[] }>('GET', `/collections${query({ project })}`).then((answer) => answer.collections),
  /** The records of one collection, in the order they were made: what a field that names one is chosen from. */
  records: (project: string, collection: string) =>
    call<{ records: Row[] }>('GET', `/collections/${id(project)}/${id(collection)}/records`).then((answer) => answer.records),
  /** What has happened to a record, oldest first. It is there whether or not the record still is. */
  history: (record: string) => call<{ history: HistoryLine[] }>('GET', `/records/${id(record)}/history`).then((answer) => answer.history),
  /** Saves a view of a collection: a new one, or the one of that name (or of the name it had, `was`) as it now is. */
  saveView: (project: string, collection: string, view: Saved & Partial<Carried>) =>
    call<Collection>('POST', `/collections/${id(project)}/${id(collection)}/views`, view),
  removeView: (project: string, collection: string, view: string) =>
    call<Collection>('DELETE', `/collections/${id(project)}/${id(collection)}/views/${id(view)}`),
  /** Adds a card at the foot of `status` (the board's first column where none is said). `fields` is what else its board keeps of a card, each by its name. */
  addItem: (project: string, body: { title: string; body?: string; status?: string; labels?: string[]; fields?: Record<string, unknown> }) =>
    call<Item>('POST', `/board/${id(project)}/items`, body),
  /** `note` is what is said as a card is moved: why one in review is sent back. It goes with the move and into the card's history. */
  /** `fields` is what else its board keeps of a card, each by its name; nothing after a name clears it. */
  changeItem: (
    item: string,
    body: Partial<Pick<Item, 'title' | 'body' | 'status' | 'labels'>> & { assignee?: string | null; due?: string | null; before?: string; note?: string; give?: number; fields?: Record<string, unknown> },
  ) => call<Item>('PATCH', `/board/items/${id(item)}`, body),
  /** One record as it is kept, a card included: what it holds, each field by its name. */
  record: (record: string) => call<Row>('GET', `/records/${id(record)}`),
  /** The rows that name `record` (card 851): of each relation shown on its table, or of the one asked for by its table and column. */
  named: (record: string, asked?: { table: string; by: string }) =>
    call<{ named: { table: string; field: string; rows: Row[] }[] }>('GET', `/records/${id(record)}/named${asked ? `?table=${encodeURIComponent(asked.table)}&field=${encodeURIComponent(asked.by)}` : ''}`),
  /** Adds a record to a collection that is not a board: a document to a library, say. */
  addRecord: (project: string, collection: string, fields: Record<string, unknown>) =>
    call<Row>('POST', `/collections/${id(project)}/${id(collection)}/records`, { fields }),
  /** Changes what a record that is not a card holds, each field by its name. */
  setRecord: (record: string, fields: Record<string, unknown>) => call<Row>('PATCH', `/records/${id(record)}`, { fields }),
  /** Takes a record that is not a card away. */
  removeRecord: (record: string) => call<unknown>('DELETE', `/records/${id(record)}`),
  /**
   * A way in to a mockup's own files, for showing it in a frame: an address that lets its holder read that one
   * folder for a while and is no credential. `address` is where the mockup is opened outside the client.
   */
  way: (mockup: string, holds?: string) => call<{ path: string; address: string; expires: number; left: number }>('POST', '/mockups/way', { id: mockup, holds }),
  /**
   * A way in to a project's pages, for running one in a frame: `path` is the page under it, from which what it uses is
   * read anywhere in the project, for a while and for whoever asked. `address` is where it is opened outside the client.
   */
  pageWay: (project: string, path: string, holds?: string) => call<{ path: string; address: string; expires: number; left: number }>('POST', '/livepages/way', { project, path, holds }),
  /** A way in to a project's site drawn live (D7), for whoever may read its design: its forms are kept in their tables as them. */
  siteWay: (project: string) => call<{ path: string; address: string; expires: number }>('POST', '/sites/way', { project }),
  /** Publishes a project's site into a folder of it (`site` unless said): the files written, those put in the Trash, and what is not right. */
  publishSite: (project: string, to?: string) =>
    call<{ folder: string; files: string[]; removed: string[]; notes: string[] }>('POST', `/projects/${id(project)}/design/publish`, to ? { to } : {}),
  /** Says something on a record, a card included. It is kept in the record's history; what follows from it is its blueprint's to say. */
  /** `open` marks what is said public; without it, it is private. `on` is the few words of a document it is about (`anchors.ts`). */
  /** `parent` makes it a reply to the comment said at that number, in its thread (`threads.ts`). */
  say: (record: string, body: string, open = false, on?: object, parent?: number) =>
    call<Row>('POST', `/records/${id(record)}/comments`, { body, ...(open ? { public: true } : {}), ...(on ? { anchor: on } : {}), ...(parent !== undefined ? { parent } : {}) }),
  /** Marks what was said on the few words `on` resolved, or open again, in reply to the first of it where that is `parent`. */
  resolve: (record: string, on: object, resolved: boolean, parent?: number) =>
    call<Row>('POST', `/records/${id(record)}/comments`, { anchor: on, resolved, ...(parent !== undefined ? { parent } : {}) }),
  removeItem: (item: string) => call<unknown>('DELETE', `/board/items/${id(item)}`),

  agents: () =>
    call<{ agents: Slot[]; adapters: string[]; default_adapter: string; providers: Provider[]; permissions?: PermissionMode[] }>('GET', '/agents'),
  /** Says what an agent holds, whole, and nothing else of it: one that is stopped stays stopped. */
  giveAgent: (name: string, scopes: string[]) => call<Slot>('PATCH', `/agents/${id(name)}`, { scopes }),
  /** A document as the page it would be published as. Its text is sent, so the preview is of what is in the editor, saved or not. */
  pagePreview: (source: string, name: string) =>
    call<{ html: string; title: string | null }>('POST', '/preview', { source, name }).then((answer) => answer.html),
  /** The factory's secrets by name, with who set each and what names it: the owner's to ask. No route gives a value out. */
  secrets: () => call<{ secrets: Secret[] }>('GET', '/secrets?named=true').then((answer) => answer.secrets),
  /** Sets a secret, or sets it again over what was there. */
  setSecret: (name: string, value: string) => call<{ name: string }>('PUT', `/secrets/${encodeURIComponent(name)}`, { value }),
  removeSecret: (name: string) => call<{ ok: boolean }>('DELETE', `/secrets/${encodeURIComponent(name)}`),
  /** Installed packages, and those that came with the product and are not installed. */
  extensions: () => call<{ packages: Extension[]; offered: Extension[] }>('GET', '/packages'),
  /** Installs one that came with the product, by name, or any other from its manifest's text. */
  installExtension: (what: { name: string } | { source: string }) => call<Extension>('POST', '/packages', what),
  removeExtension: (name: string) => call<{ ok: boolean }>('DELETE', `/packages/${encodeURIComponent(name)}`),
  updateExtension: (name: string) => call<Extension & { updated: boolean }>('POST', `/packages/${encodeURIComponent(name)}/update`, {}),
  /** The models a provider offers. Asking its program can take a few seconds the first time. */
  models: (provider: string, fresh = false) =>
    // Asking the program again changes what the daemon remembers, so it is not a read.
    call<{ models: Model[] }>(fresh ? 'POST' : 'GET', `/providers/${encodeURIComponent(provider)}/models`).then((answer) => answer.models),
  stopAgent: (name: string, queue?: string) => call<unknown>('DELETE', `/agents/${id(name)}${query({ queue })}`),
  turns: (name: string) => call<{ turns: Turn[] }>('GET', `/agents/${id(name)}/turns`).then((r) => r.turns),

  fleet: () => call<Fleet>('GET', '/fleet'),
  serviceLog: (name: string) =>
    call<{ lines: LogLine[] }>('GET', `/services/${id(name)}/log${query({ tail: 300 })}`).then((r) => r.lines),
  recentEvents: (params: { topics?: string; instance?: string; run?: string; limit?: number }) =>
    call<{ events: FleetEvent[]; last_seq: number; cursor: string }>('GET', `/events/recent${query(params)}`),

  /** What matches some words: everywhere, or with `project` only in that project. */
  /** What is found for `q` (filters and all); `here` is the project being looked at, whose things count for more. */
  search: (q: string, project?: string, kind?: Hit['kind'], here?: string) =>
    call<Searched>('GET', `/search${query({ q, kind, project, here, limit: SEARCH_LIMIT })}`),
  searchStatus: () => call<Progress>('GET', '/search/status'),
  reindex: () => call<unknown>('POST', '/search/reindex', {}),
  metrics: (params: { name: string; since?: string; by?: string; step?: string; labels?: string }) =>
    call<{ series: Series[] }>('GET', `/metrics${query(params)}`).then((r) => r.series),
  /** The labels given to what was measured, each with its values: what there is to compare by. */
  metricLabels: (params: { since?: string; labels?: string }) =>
    call<{ labels: Record<string, string[]> }>('GET', `/metrics/labels${query(params)}`).then((r) => r.labels),

  /** Loads an example that came with the program into the factory, its blueprints each as a version made current; the same asked twice. */
  addExample: (example: string) => call<{ example: string; blueprints: { name: string; version: string; new: boolean }[] }>('POST', `/examples/${id(example)}`, {}),
  devices: () => call<{ this: string; id: string; devices: Device[]; hub: HubLink | null }>('GET', '/devices'),
  inviteDevice: (name: string, at?: string) =>
    call<{ name: string; invitation: string; expires: number; join: string; note: string | null }>('POST', '/devices', at ? { name, at } : { name }),
  removeDevice: (name: string) => call<unknown>('DELETE', `/devices/${id(name)}`),
  joinFleet: (invitation: string) => call<{ hub: HubLink }>('POST', '/gateway/join', { invitation }),
  leaveFleet: () => call<unknown>('POST', '/gateway/leave', {}),

  accounts: () => call<{ accounts: Account[]; tier: string }>('GET', '/accounts'),
  invite: (email?: string) => call<{ code: string }>('POST', '/invites', { email }),
  setTier: (tier: string) => call<{ tier: string }>('POST', '/tier', { tier }),
  credentials: () => call<{ credentials: Credential[] }>('GET', '/credentials').then((r) => r.credentials),
  /** A key that holds what whoever asks does: no scopes are named, so none is left out. */
  issueKey: (name: string) => call<{ token: string; id: string; name: string; scopes: string[] }>('POST', '/credentials', { name }),
  /** Every route the daemon serves, by area, as its API guide writes it down (`tryroute.ts`). */
  routes: () => call<{ areas: string[]; routes: Route[]; sender?: string }>('GET', '/routes'),
  /** A project's saved requests of the API, and each sent through the daemon (`saved.ts`). */
  savedRequests: (project: string) => call<{ requests: SavedRequest[] }>('GET', `/projects/${encodeURIComponent(project)}/requests`).then((r) => r.requests),
  saveRequest: (project: string, fields: Partial<SavedData>) => call<SavedRequest>('POST', `/projects/${encodeURIComponent(project)}/requests`, fields),
  changeRequest: (project: string, id: string, fields: Partial<SavedData>) => call<SavedRequest>('PATCH', `/projects/${encodeURIComponent(project)}/requests/${encodeURIComponent(id)}`, fields),
  savedRequest: (project: string, id: string) => call<{ request: SavedRequest; answers: Kept[] }>('GET', `/projects/${encodeURIComponent(project)}/requests/${encodeURIComponent(id)}`),
  runRequest: (project: string, id: string, asked: { environment?: string; as?: string }) =>
    call<{ request: string; response: Kept; answer: SentAnswer }>('POST', `/projects/${encodeURIComponent(project)}/requests/${encodeURIComponent(id)}/run`, asked),
};
