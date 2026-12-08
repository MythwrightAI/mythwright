// A project's telemetry as the client reads and changes it (card 951 O5, `docs/design/otel.md` §6.4 and §6.5): its
// switch (`/projects/<id>/telemetry`), which answers the project's key once as it makes it and never again, and what
// its signals are held to (`/otlp/<id>`). What is worked out of them is here: the addresses an application sends to,
// and whether a number said for the setting may be taken; the calls are in `telemetrycalls.ts`.

/** One of the project's telemetry tables, as the switch says it. */
export interface TelemetryTable {
  table: string;
  signal: string;
  pipeline: string;
  on: boolean;
  set: boolean;
}

/** What the switch says of a project: never its key, but on the answer that made it (`token`). */
export interface Telemetry {
  project: string;
  on: boolean;
  tables: TelemetryTable[];
  key: { name: string; out: boolean; made: number | null; used?: number | null };
  endpoint: string;
  token?: string;
  /** The project's service keys out (card 1121): never a key. */
  services?: ServiceKey[];
}

/** A key of the project's own for one service (card 1121, O7): it sends as that `service.name` and nothing else. */
export interface ServiceKey {
  service: string;
  name: string;
  id: string;
  made: number;
  by: string;
  used: number | null;
}

/** What making one answers, once: its key (`token`) among it. */
export interface ServiceKeyMade {
  service: string;
  name: string;
  id: string;
  token: string;
  endpoint: string;
}

/** What a project's signals are held to. */
export interface Setting {
  written_per_minute: number;
  received_per_minute: number;
  events_per_minute: number;
  level: string;
}

/** The signals, each as the address an application sends it to ends, and as it is called. */
export const SIGNALS: readonly { path: string; called: string }[] = [
  { path: 'traces', called: 'Spans' },
  { path: 'metrics', called: 'Metrics' },
  { path: 'logs', called: 'Logs' },
];

/** The three addresses an application sends to, at `origin` (the factory as this page reached it). */
export function addresses(origin: string, endpoint: string): string[] {
  return SIGNALS.map((one) => `${origin}${endpoint}/v1/${one.path}`);
}

/** The lines an exporter is given, its key put where `token` is: the endpoint, the header, the protocol. */
export function exporterLines(origin: string, endpoint: string, token: string): string[] {
  return [
    `OTEL_EXPORTER_OTLP_ENDPOINT=${origin}${endpoint}`,
    `OTEL_EXPORTER_OTLP_HEADERS=Authorization=Bearer%20${token}`,
    'OTEL_EXPORTER_OTLP_PROTOCOL=http/protobuf',
  ];
}

/** The lines a service's exporter is given: the project's, and the `service.name` its key sends as. */
export function serviceLines(origin: string, endpoint: string, token: string, service: string): string[] {
  return [...exporterLines(origin, endpoint, token), `OTEL_SERVICE_NAME=${service}`];
}

/** The most a service's name is, for a key of its own, as the daemon holds it. */
export const MOST_SERVICE = 100;

/** Why `text` is no service a key of its own may be made for, in a sentence; nothing where it is one. */
export function serviceRefused(text: string): string | null {
  const said = text.trim();
  if (said === '') return null;
  if (said.length > MOST_SERVICE) return `A service is at most ${MOST_SERVICE} characters`;
  if (!/^[A-Za-z0-9._-]+$/.test(said)) return 'A service is named in letters, digits, -, _ and .: an application named otherwise sends with the project’s key';
  return null;
}

/** The levels a log is kept from, the least severe first. */
export const LEVELS = ['trace', 'debug', 'info', 'warn', 'error', 'fatal'] as const;

/** Each number of the setting: what it is called, the least it may be, its unit and what it means in a sentence. */
export const RATES: readonly { field: 'events_per_minute' | 'written_per_minute' | 'received_per_minute'; label: string; least: number; unit: string; says: string }[] = [
  { field: 'events_per_minute', label: 'Events a minute', least: 1, unit: 'events', says: 'Each request is one event for each 1,000 items or 64 KiB, and each event is a run of the pipelines that hear it: past this many in a minute, a request is answered “try again”.' },
  { field: 'written_per_minute', label: 'Written a minute', least: 1024, unit: 'bytes', says: 'What the journal keeps of a signal, as written: one request may write 4 MiB, which holds the next back until this much a minute has made it up.' },
  { field: 'received_per_minute', label: 'Received a minute', least: 1024, unit: 'bytes', says: 'What a signal may send, before anything of it is read: what reading it costs this machine.' },
];

/** Why `text` may not be taken for the number `field` of the setting, in a sentence; nothing where it may. */
export function refused(field: (typeof RATES)[number]['field'], text: string): string | null {
  const rate = RATES.find((one) => one.field === field);
  if (!rate) return `there is no ${field}`;
  const said = text.trim();
  if (!/^\d+$/.test(said)) return `${rate.label} is a whole number of ${rate.unit}`;
  if (Number(said) < rate.least) return `${rate.label} is at least ${rate.least.toLocaleString('en')} ${rate.unit}`;
  if (!Number.isSafeInteger(Number(said))) return `${rate.label} is too large`;
  return null;
}

/** What a level the daemon says (`WARN`) is called in the setting's choice (`warn`). */
export function levelOf(said: string): string {
  const level = said.toLowerCase();
  return (LEVELS as readonly string[]).includes(level) ? level : 'warn';
}
