// What the daemon says of what runs and of the machine: the actions a blueprint can call, instances and what they
// were applied as, logs, services, the router, the fleet and its devices, search hits and its index, measurements,
// credentials and the events of the fleet. Out of `api.ts`, which offers each under the name it had.

import type { Device, HubLink } from '../devices.ts';
import type { Graph } from '../graph/shapes.ts';
import type { Moved } from '../comparing.ts';
import type { Run } from '../gave.ts';
import type { Fields } from '../api.ts';
import type { Slot } from './agents.ts';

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
  /** What it is called for what it does (Build times), as its blueprint says (`process_name`); else its blueprint and key; none from a daemon from before. */
  process_name?: string;
  /** What everything measured under it also carries, as the step that started it said with `labels:`. The conductor that looks after it, by its process's id, where one does. */
  measured?: Record<string, string>; supervisor?: string | null;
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
  blueprint?: import('../behaving.ts').Meta | null;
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
