// A route of the daemon's own API tried from the page: what the API page
// and the Try panel work out from a route as `GET /api/routes` says it
// (`manual::routes` in the daemon), and nothing of the page itself.
//
// A request is the route's path with each of its parts filled in, the
// query's parameters, a JSON body, and who it is sent as. It is only ever
// sent to the page's own origin (`trysent.ts`): nothing here names an address.

/** A request the API guide writes out, as it was sent, and what came back. */
export interface Example {
  path: string;
  body?: unknown;
  answer: string;
}

/** A route the daemon serves, as the guide writes it down. */
export interface Route {
  method: string;
  /** `{id}` is a part of the path, `{*path}` the rest of it. */
  path: string;
  area: string;
  /** What it takes, as the guide says it, its backticks kept. */
  scope: string;
  /** The scopes that says by name. */
  scopes: string[];
  does: string;
  example?: Example;
}

/** One part of a path to be filled in: `{id}`, or `{*path}`, which is the rest of it. */
export interface Part {
  name: string;
  rest: boolean;
}

/** The parts of a route's path to be filled in, in order. */
export function partsOf(path: string): Part[] {
  return [...path.matchAll(/\{(\*?)([^}]+)\}/g)].map((found) => ({ name: found[2]!, rest: found[1] === '*' }));
}

/** A route's path with its parts filled in, each written as a path writes it; and those that are not yet. */
export function filled(path: string, values: Record<string, string>): { path: string; missing: string[] } {
  const missing: string[] = [];
  const written = path.replace(/\{(\*?)([^}]+)\}/g, (_, star: string, name: string) => {
    const value = (values[name] ?? '').trim();
    if (!value) missing.push(name);
    // The rest of a path keeps its `/`; any other part is one part, whatever it holds.
    return star ? value.split('/').map(encodedKeeping).join('/') : encodedKeeping(value);
  });
  return { path: written, missing };
}

/** A part of a path encoded, each `{{name}}` in it kept as it is: what is filled from an environment as it is sent (`saved.ts`). */
function encodedKeeping(value: string): string {
  return value
    .split(/(\{\{\s*[A-Za-z0-9_.-]+\s*\}\})/)
    .map((piece, at) => (at % 2 === 1 ? piece : encodeURIComponent(piece)))
    .join('');
}

/** A query parameter, as typed: one with no name is not sent. */
export interface Param {
  name: string;
  value: string;
}

/** What follows the path: `?name=value&…`, or nothing where no parameter has a name. */
export function queryOf(params: Param[]): string {
  const said = params.filter((one) => one.name.trim() !== '');
  if (said.length === 0) return '';
  return `?${said.map((one) => `${encodeURIComponent(one.name.trim())}=${encodeURIComponent(one.value)}`).join('&')}`;
}

/**
 * What a path as it was sent (an example's) fills a route's path with:
 * each part's value and the query's parameters. Nothing of a part where
 * the path is not one the route names.
 */
export function fromSent(route: string, sent: string): { values: Record<string, string>; params: Param[] } {
  const [way = '', query = ''] = sent.split(/\?(.*)/s);
  const params: Param[] = query
    ? query.split('&').map((pair) => {
        const [name = '', value = ''] = pair.split(/=(.*)/s);
        return { name: decoded(name), value: decoded(value) };
      })
    : [];
  const wanted = route.split('/');
  const given = way.split('/');
  const values: Record<string, string> = {};
  for (let at = 0; at < wanted.length; at++) {
    const part = /^\{(\*?)([^}]+)\}$/.exec(wanted[at]!);
    if (part?.[1] === '*') {
      values[part[2]!] = given.slice(at).map(decoded).join('/');
      return { values, params };
    }
    if (given[at] === undefined) return { values: {}, params };
    if (part) values[part[2]!] = decoded(given[at]!);
    else if (wanted[at] !== given[at]) return { values: {}, params };
  }
  return given.length === wanted.length ? { values, params } : { values: {}, params };
}

function decoded(text: string): string {
  try {
    return decodeURIComponent(text.replace(/\+/g, ' '));
  } catch {
    return text;
  }
}

/** Whether a method sends a body. */
export const sendsBody = (method: string) => method !== 'GET' && method !== 'DELETE';

/** The body as typed: nothing where it is empty, the value where it is JSON, and why not where it is not. */
export function bodyOf(text: string): { value?: unknown; wrong?: string } {
  if (text.trim() === '') return {};
  try {
    return { value: JSON.parse(text) };
  } catch (err) {
    return { wrong: `The body is not JSON: ${err instanceof Error ? err.message : String(err)}` };
  }
}

/** A body to begin from: the guide's example where it has one, written out to be read. */
export function bodyToBegin(route: Route): string {
  if (route.example?.body !== undefined) return JSON.stringify(route.example.body, null, 2);
  return sendsBody(route.method) ? '{}' : '';
}

/** What a request is, to be sent, copied or kept. */
export interface Request {
  method: string;
  /** The path whole, with its query: `/api/board/items/shop-1?x=1`. */
  path: string;
  /** The body as typed, or nothing. */
  body: string;
}

/** A word as a shell takes it whole, whatever is in it. */
export function quoted(text: string): string {
  return `'${text.replaceAll("'", `'\\''`)}'`;
}

/** The body as a line, for a command: JSON written without the room typed into it. */
function bodyLine(body: string): string | null {
  const read = bodyOf(body);
  if (read.value === undefined) return body.trim() ? body.trim() : null;
  return JSON.stringify(read.value);
}

/**
 * The request as the API guide writes one out, sent with the program it
 * sends its requests with (`sender`, which `GET /api/routes` says): the key
 * as `$TOKEN` and the factory's address as `$URL`, never the token itself,
 * whoever it was sent as.
 */
export function sentWith(request: Request, sender: string): string {
  const words = [`${sender} -s`];
  if (request.method !== 'GET') words.push(`-X ${request.method}`);
  words.push('-H "Authorization: Bearer $TOKEN"');
  const body = sendsBody(request.method) ? bodyLine(request.body) : null;
  if (body !== null) words.push(`-H 'Content-Type: application/json'`, `-d ${quoted(body)}`);
  words.push(`"$URL${request.path}"`);
  return words.join(' ');
}

/** The request as the command line sends it, as the terminal is signed in (`<cli> api`). */
export function commandOf(request: Request, cli: string): string {
  const body = sendsBody(request.method) ? bodyLine(request.body) : null;
  const path = /^[A-Za-z0-9/_.~%=&?:,@+-]+$/.test(request.path) ? request.path : quoted(request.path);
  return `${cli} api ${request.method} ${path}${body !== null ? ` --body ${quoted(body)}` : ''}`;
}

/** What each status is called. */
const STATUS: Record<number, string> = {
  200: 'OK',
  201: 'Created',
  202: 'Accepted',
  204: 'No Content',
  301: 'Moved Permanently',
  302: 'Found',
  303: 'See Other',
  304: 'Not Modified',
  307: 'Temporary Redirect',
  308: 'Permanent Redirect',
  400: 'Bad Request',
  401: 'Unauthorized',
  403: 'Forbidden',
  404: 'Not Found',
  405: 'Method Not Allowed',
  409: 'Conflict',
  413: 'Payload Too Large',
  415: 'Unsupported Media Type',
  422: 'Unprocessable Entity',
  429: 'Too Many Requests',
  500: 'Internal Server Error',
  502: 'Bad Gateway',
  503: 'Service Unavailable',
  504: 'Gateway Timeout',
};

/** A status with its words: `200 OK`; one that came with none, as the browser said it or as its number. */
export function statusSaid(status: number, said = ''): string {
  return `${status} ${STATUS[status] ?? said}`.trim();
}

/** Whether something held holds a scope: the scope itself, its whole area, or everything. */
export function holds(held: readonly string[], scope: string): boolean {
  const area = scope.split(':')[0]!;
  return held.includes('*') || held.includes(scope) || (area !== scope && held.includes(area));
}

/** The scopes a route names that something holding `held` does not hold. */
export function lacking(route: Pick<Route, 'scopes'>, held: readonly string[]): string[] {
  return route.scopes.filter((scope) => !scope.includes('<') && !scope.includes('{') && !holds(held, scope));
}

/** An error's kind and sentence, as the API says one; nothing where the answer is no error of its shape. */
export function errorOf(text: string): { kind: string; message: string } | null {
  try {
    const read = JSON.parse(text) as { error?: { kind?: unknown; message?: unknown } };
    const error = read?.error;
    if (!error || typeof error.message !== 'string') return null;
    return { kind: typeof error.kind === 'string' ? error.kind : 'error', message: error.message };
  } catch {
    return null;
  }
}

/** What a refusal by scope is: which of the scopes the route takes `who` does not hold. Nothing for any other answer. */
export function refusalOf(status: number, route: Pick<Route, 'scopes'>, held: readonly string[] | null, who: string): string | null {
  if (status !== 403) return null;
  const missing = held ? lacking(route, held) : [];
  if (missing.length === 0) return `Refused: ${who} does not hold what this takes.`;
  return `Refused by scope: ${who} ${who === 'you' ? 'do' : 'does'} not hold ${missing.join(', ')}.`;
}

/**
 * A JSON value as it is drawn folded: each object and list a line of its own that
 * opens and closes. What begins open is the value itself and what is in it to
 * `open` deep; anything deeper begins folded, and so does a list or object of
 * more than `most` things however deep.
 */
export interface Node {
  /** Where it is, from the top: `$`, `$.items`, `$.items[0]`. */
  at: string;
  /** The key or index it is under, where it is under one. */
  key?: string;
  /** What it is: `object`, `array`, or what a value is. */
  kind: 'object' | 'array' | 'string' | 'number' | 'boolean' | 'null';
  /** A value written out; of an object or a list, what it holds in a few words. */
  said: string;
  children?: Node[];
  folded?: boolean;
}

export function treeOf(value: unknown, open = 2, most = 50, at = '$', depth = 0, key?: string): Node {
  if (Array.isArray(value)) {
    return {
      at,
      key,
      kind: 'array',
      said: value.length === 1 ? '1 item' : `${value.length} items`,
      folded: depth >= open || value.length > most,
      children: value.map((one, index) => treeOf(one, open, most, `${at}[${index}]`, depth + 1, String(index))),
    };
  }
  if (value !== null && typeof value === 'object') {
    const entries = Object.entries(value as Record<string, unknown>);
    return {
      at,
      key,
      kind: 'object',
      said: entries.length === 1 ? '1 key' : `${entries.length} keys`,
      folded: depth >= open || entries.length > most,
      children: entries.map(([name, one]) => treeOf(one, open, most, `${at}.${name}`, depth + 1, name)),
    };
  }
  const kind = value === null ? 'null' : typeof value === 'number' ? 'number' : typeof value === 'boolean' ? 'boolean' : 'string';
  return { at, key, kind, said: JSON.stringify(value) ?? String(value) };
}

/** A request sent from the page, kept for as long as the page is open. */
export interface Tried {
  /** Which sending it was, counted from the page's opening. */
  n: number;
  route: Route;
  values: Record<string, string>;
  params: Param[];
  body: string;
  /** Who it was sent as: `you`, or a key's id. */
  as: string;
  /** Its name, as it was chosen. */
  asName: string;
  status: number;
  ms: number;
  at: number;
}

/** What is kept of what was sent: the newest first, and no more than `most`. */
export function kept(history: readonly Tried[], tried: Tried, most = 50): Tried[] {
  return [tried, ...history].slice(0, most);
}

/** The routes whose method, path, area, scope or words hold each word typed, in the order they came. */
export function narrowed(routes: readonly Route[], typed: string): Route[] {
  const words = typed.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return [...routes];
  return routes.filter((route) => {
    const said = `${route.method} ${route.path} ${route.area} ${route.scope} ${route.does}`.toLowerCase();
    return words.every((word) => said.includes(word));
  });
}

/** The route a line of a page names (`` `PATCH /api/board/items/{id}` ``), among those served. */
export function routeNamed(written: string, routes: readonly Route[]): Route | null {
  const found = /^\s*(GET|POST|PUT|PATCH|DELETE)\s+(\/\S*)\s*$/.exec(written);
  if (!found) return null;
  const path = found[2]!.split('?')[0];
  return routes.find((route) => route.method === found[1] && route.path === path) ?? null;
}

/** The areas routes are under, in the order they first come. */
export function areasOf(routes: readonly Route[]): string[] {
  return [...new Set(routes.map((route) => route.area))];
}

/** The mark of the API page, on its line and its tab. */
export const API_GLYPH = '⇄';
