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
  /** One of the three it is switched on with (card 1206): any other table may fill from it too. */
  shipped?: boolean;
  /** What it keeps, each condition of its filter in words, and for how many days; none where it keeps every item for ever. */
  keeps?: string[];
  days?: number | null;
}

/** What the switch says of a project: never its key, but on the answer that made it (`token`). */
export interface Telemetry {
  project: string;
  on: boolean;
  tables: TelemetryTable[];
  /** How many tables may fill from each signal (card 1206). */
  tables_per_signal?: number;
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
  /** The least severe log the project itself keeps, where it says one (card 1206): a floor no logs table goes under. */
  level: string | null;
  /** How many tables may fill from each signal (card 1206). */
  tables_per_signal: number;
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

/**
 * An address or an exporter's line in the parts a line of it may break between (card 1194: `.../v1/trace` stood over a
 * lone `s`, its box breaking anywhere): after each run of slashes, after each `=` and after a space written `%20`, never
 * inside a word. Each part is drawn whole, but a key, which is no word (`views/broken.tsx`).
 */
export function breakParts(text: string): string[] {
  return text.split(/(?<=\/+)(?!\/)|(?<==)|(?<=%20)/).filter((part) => part !== '');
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

/** What a key shown once is kept in an environment as (card 1183): a secret, handed by the environment's builder to its
 * service as the variable an exporter reads, and the address and protocol beside it as the environment's variables. */
export interface KeptKey {
  secret: { name: string; value: string; builder: string };
  vars: Record<string, string>;
}

/** The key `token` kept in an environment, for a service's key its `service` too, which its secret is named by. */
export function keptInEnvironment(origin: string, endpoint: string, token: string, service?: string): KeptKey {
  const name = (service ? `otel-exporter-headers-${service.toLowerCase()}` : 'otel-exporter-headers').slice(0, 100);
  const vars: Record<string, string> = { OTEL_EXPORTER_OTLP_ENDPOINT: `${origin}${endpoint}`, OTEL_EXPORTER_OTLP_PROTOCOL: 'http/protobuf' };
  if (service) vars.OTEL_SERVICE_NAME = service;
  return { secret: { name, value: `Authorization=Bearer%20${token}`, builder: 'OTEL_EXPORTER_OTLP_HEADERS' }, vars };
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
export const RATES: readonly { field: 'events_per_minute' | 'written_per_minute' | 'received_per_minute' | 'tables_per_signal'; label: string; least: number; most?: number; unit: string; says: string }[] = [
  { field: 'events_per_minute', label: 'Events a minute', least: 1, unit: 'events', says: 'Each request is one event for each 1,000 items or 64 KiB, and each event is a run of the pipelines that hear it: past this many in a minute, a request is answered “try again”.' },
  { field: 'written_per_minute', label: 'Written a minute', least: 1024, unit: 'bytes', says: 'What the journal keeps of a signal, as written: one request may write 4 MiB, which holds the next back until this much a minute has made it up.' },
  { field: 'received_per_minute', label: 'Received a minute', least: 1024, unit: 'bytes', says: 'What a signal may send, before anything of it is read: what reading it costs this machine.' },
  { field: 'tables_per_signal', label: 'Tables a signal', least: 1, most: 50, unit: 'tables', says: 'How many tables may fill from each signal: each is a pipeline of its own, a round of every batch the signal sends.' },
];

/** Why `text` may not be taken for the number `field` of the setting, in a sentence; nothing where it may. */
export function refused(field: (typeof RATES)[number]['field'], text: string): string | null {
  const rate = RATES.find((one) => one.field === field);
  if (!rate) return `there is no ${field}`;
  const said = text.trim();
  if (!/^\d+$/.test(said)) return `${rate.label} is a whole number of ${rate.unit}`;
  if (Number(said) < rate.least) return `${rate.label} is at least ${rate.least.toLocaleString('en')} ${rate.unit}`;
  if (!Number.isSafeInteger(Number(said)) || (rate.most !== undefined && Number(said) > rate.most)) return rate.most === undefined ? `${rate.label} is too large` : `${rate.label} is at most ${rate.most}`;
  return null;
}

/** What a level the daemon says (`WARN`) is called in the setting's choice (`warn`). */
export function levelOf(said: string): string {
  const level = said.toLowerCase();
  return (LEVELS as readonly string[]).includes(level) ? level : 'warn';
}

/**
 * What a level leaves out of the logs, in a sentence (card 1183: the film found info logs dropped with nothing said):
 * each less severe level by name; nothing where none is.
 */
export function logsLeftOut(said: string): string | null {
  const level = levelOf(said);
  const below = LEVELS.slice(0, LEVELS.indexOf(level as (typeof LEVELS)[number]));
  if (below.length === 0) return null;
  const named = below.length === 1 ? below[0]! : `${below.slice(0, -1).join(', ')} and ${below[below.length - 1]}`;
  return `Logs are kept from ${level} up: ${named} logs are left out as they come and never kept. To keep them, give a logs table a lower level, in its gear at Telemetry.`;
}

/** What a project redacts of what its telemetry sends (card 1122, O8): each pattern on or off, the attribute keys it
 * keeps (`null` for every one) and those it keeps hashed. Its own secrets are always masked. */
export interface Redaction {
  patterns: Record<string, boolean>;
  allowed: string[] | null;
  hashed: string[];
}

/** What one request of a signal was redacted of: how many values each rule masked, dropped and hashed, never what. */
export interface Counts {
  masked: Record<string, number>;
  dropped: number;
  hashed: number;
}

/** The last request of each signal: when, and its counts; `null` for a signal that has sent nothing yet. */
export type Redacted = Record<string, { at: number; counts: Counts } | null>;

/** The patterns, by their word in the setting, as a person reads them, and what each is masked as. */
export const PATTERNS: readonly { word: string; label: string; mark: string }[] = [
  { word: 'bearer', label: 'Bearer tokens', mark: '‹bearer›' },
  { word: 'headers', label: 'Authorization and Cookie headers', mark: '‹header›' },
  { word: 'private_keys', label: 'Private keys', mark: '‹private key›' },
  { word: 'cards', label: 'Card numbers', mark: '‹card›' },
  { word: 'emails', label: 'Emails', mark: '‹email›' },
];

/** The keys every row is made of, kept whatever a project names. */
export const ALWAYS_KEPT = ['service.name', 'service.instance.id', 'http.route'] as const;

/** Keys written one a line or between commas, each once, in order. */
export function keysOf(text: string): string[] {
  const keys: string[] = [];
  for (const one of text.split(/[\n,]/).map((key) => key.trim())) if (one && !keys.includes(one)) keys.push(one);
  return keys;
}

/** What each rule is called in a sentence of counts, one and many. */
const COUNTED: Record<string, [string, string]> = {
  secrets: ['secret', 'secrets'],
  bearer: ['bearer token', 'bearer tokens'],
  headers: ['header', 'headers'],
  private_keys: ['private key', 'private keys'],
  cards: ['card number', 'card numbers'],
  emails: ['email', 'emails'],
};

/** One request's counts in a sentence: what each rule masked, then what was dropped and hashed; never what. */
export function countsSaid(counts: Counts): string {
  // In the order the rules are listed, the secrets first, whatever order they were said in.
  const masked = Object.entries(COUNTED)
    .filter(([word]) => (counts.masked[word] ?? 0) > 0)
    .map(([word, [one, many]]) => `${(counts.masked[word] ?? 0).toLocaleString('en')} ${counts.masked[word] === 1 ? one : many}`);
  const parts = [masked.length ? `masked ${masked.join(', ')}` : 'nothing masked'];
  if (counts.dropped) parts.push(`${counts.dropped.toLocaleString('en')} dropped`);
  if (counts.hashed) parts.push(`${counts.hashed.toLocaleString('en')} hashed`);
  return parts.join('; ');
}

/** Whether what a project receives is captured (card 1120, O6), and for how many days and how many bytes a day. */
export interface Capture {
  on: boolean;
  days: number;
  bytes_per_day: number;
}

/** What a project's captures hold now, beside what they are held to: from when, how much, and today's bytes. */
export interface Captured extends Capture {
  bytes: number;
  files: number;
  from: number | null;
  today: number;
  full: boolean;
}

/** The most days a capture is kept. */
export const MOST_CAPTURE_DAYS = 30;

/** Why `days` and `mib` (a day's bytes, in MiB) cannot be kept, or `null` where they can. */
export function captureRefused(days: string, mib: string): string | null {
  const n = Number(days.trim());
  if (!/^\d+$/.test(days.trim()) || n < 1 || n > MOST_CAPTURE_DAYS) return `Days kept is a whole number, 1 to ${MOST_CAPTURE_DAYS}.`;
  if (!/^\d+$/.test(mib.trim()) || Number(mib.trim()) < 1) return 'The most a day is a whole number of MiB, at least 1.';
  return null;
}

/** The start of a day picked (`YYYY-MM-DD`, of UTC, as captures are kept by day), in milliseconds; `undefined` for none. */
export function dayStart(day: string): number | undefined {
  const at = Date.parse(`${day}T00:00:00Z`);
  return day && Number.isFinite(at) ? at : undefined;
}
