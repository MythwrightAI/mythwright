// Try: one route of the factory's own API sent from the page, in the
// drawer. Its method and path, each part of the path a field, the query's
// parameters, a JSON body that begins as the guide's worked example, and
// who it is sent as: whoever is signed in, or a key whose token the page
// holds. What came back is shown as it came: its status, how long it took,
// its headers and its body folded. It is copied as the API guide writes a
// request out and as the command line, with the token as `$TOKEN`, and kept
// among what was sent from the page.
//
// It goes to the page's own origin only (`trysent.ts`): there is no address to type.
//
// It is saved in a project, in a folder, and sent under one of the
// project's environments (`savedtry.tsx`): `{{name}}` is filled from it.
// A saved request is sent by the daemon, which fills a secret too and
// keeps each answer; one not yet saved is sent from the page, filled with
// the environment's variables alone.

import { toClipboard } from '../clipboard.ts';
import { signal } from '@preact/signals';
import { useState } from 'preact/hooks';
import { api } from '../api.ts';
import { environmentsOf } from '../envsheld.ts';
import { fillShown, namesIn, paramsOf, queryLines, routeOf } from '../saved.ts';
import type { Kept, SavedRequest } from '../saved.ts';
import { drawer, me, meta, toast } from '../store.ts';
import { bodyOf, bodyToBegin, commandOf, sentWith, errorOf, filled, fromSent, kept, partsOf, queryOf, refusalOf, sendsBody, statusSaid } from '../tryroute.ts';
import type { Param, Route, Tried } from '../tryroute.ts';
import { heldKeys, letTokenGo, pasted, routesServed, sendTried, sender, triedHere } from '../trysent.ts';
import type { Answered } from '../trysent.ts';
import { fileSize } from '../util.ts';
import { Pills } from '../ui.tsx';
import { JsonFold } from './jsonfold.tsx';
import { ChecksBox, firstProject, KeptAnswers, SavedBox } from './savedtry.tsx';
import type { Place } from './savedtry.tsx';

/** What is being tried, as it is typed: kept outside the panel, so that the drawer brought back is as it was left. */
interface Trying {
  route: Route;
  values: Record<string, string>;
  params: Param[];
  body: string;
  as: string;
  answer?: Answered & { asName: string; held: string[] | null };
  sending?: boolean;
  wrong?: string;
  /** Where it is saved, or would be, and the environment it is sent under. */
  place: Place;
  /** What is checked of each answer once it is saved, a check a line. */
  checks: string;
}

const trying = signal<Trying | null>(null);

/** Words of the guide drawn as it writes them: what is in backticks as code. */
export function Ticked({ text }: { text: string }) {
  return <>{text.split('`').map((piece, at) => (at % 2 === 1 ? <code key={at}>{piece}</code> : piece))}</>;
}
let sentCount = 0;

/** Opens Try in the drawer on a route, filled as the guide's example sent it, or as something sent before was. */
export function openTry(route: Route, again?: Tried): void {
  const sent = route.example ? fromSent(route.path, route.example.path) : { values: {}, params: [] };
  const was = trying.value?.place;
  const place: Place = { project: firstProject(was?.project), environment: was?.environment ?? '', folder: was?.folder ?? '', title: '' };
  trying.value = again
    ? { route, values: { ...again.values }, params: again.params.map((one) => ({ ...one })), body: again.body, as: heldKeys.value.some((key) => key.id === again.as) ? again.as : 'you', place, checks: '' }
    : { route, values: sent.values, params: sent.params, body: bodyToBegin(route), as: trying.value?.as ?? 'you', place, checks: '' };
  drawer.value = { title: `Try ${route.method} ${route.path}`, body: () => <TryPanel /> };
}

/** Opens a saved request in Try, as it was saved; one whose route this daemon does not serve says so. */
export function openSaved(saved: SavedRequest): void {
  const found = routeOf(saved.data, routesServed.value ?? []);
  if (!found) return toast(`This daemon serves no ${saved.data.method} ${saved.data.path}.`, true);
  const said = saved.data.as ?? 'me';
  trying.value = {
    route: found.route,
    values: found.values,
    params: paramsOf(saved.data.query),
    body: saved.data.body ?? '',
    as: said === 'me' || said === '' ? 'you' : said,
    place: { project: saved.project, environment: saved.data.environment ?? '', folder: saved.data.folder ?? '', title: saved.data.title, saved: saved.id },
    checks: saved.data.checks ?? '',
  };
  drawer.value = { title: `Try ${saved.data.title}`, body: () => <TryPanel /> };
}

/** What is typed, as a saved request keeps it. */
function fieldsOf(now: Trying) {
  const { route, place } = now;
  return {
    method: route.method,
    path: filled(route.path, now.values).path,
    query: queryLines(now.params),
    body: sendsBody(route.method) ? now.body : '',
    as: now.as === 'you' ? 'me' : now.as,
    folder: place.folder.trim(),
    title: place.title.trim(),
    environment: place.environment,
    checks: now.checks,
  };
}

function TryPanel() {
  const now = trying.value;
  if (!now) return null;
  const change = (next: Partial<Trying>) => (trying.value = { ...trying.value!, ...next });
  const { route } = now;
  const parts = partsOf(route.path);
  const path = filled(route.path, now.values);
  const whole = `${path.path}${queryOf(now.params)}`;
  const body = sendsBody(route.method) ? now.body : '';
  const request = { method: route.method, path: whole, body };
  const cli = meta.value?.cli ?? 'mw';

  const { place } = now;
  const save = async () => {
    change({ sending: true, wrong: undefined });
    try {
      const fields = fieldsOf(now);
      const saved = place.saved ? await api.changeRequest(place.project, place.saved, fields) : await api.saveRequest(place.project, fields);
      change({ sending: false, place: { ...place, saved: saved.id, title: saved.data.title } });
      toast(`Saved as ${saved.data.title}${saved.data.folder ? ` in ${saved.data.folder}` : ''}.`);
    } catch (err) {
      change({ sending: false, wrong: err instanceof Error ? err.message : String(err) });
    }
  };
  // A saved request is sent by the daemon, as what is typed now: kept first, then sent, and what came back kept there.
  const sendSaved = async (id: string) => {
    change({ sending: true, wrong: undefined });
    try {
      await api.changeRequest(place.project, id, fieldsOf(now));
      const sent = await api.runRequest(place.project, id, { environment: place.environment, as: now.as === 'you' ? 'me' : now.as });
      const { answer } = sent;
      const shown = { status: answer.status, statusText: '', ms: answer.ms, headers: answer.headers, text: answer.text, size: answer.size };
      change({ sending: false, answer: { ...shown, asName: answer.as, held: null } });
    } catch (err) {
      change({ sending: false, wrong: err instanceof Error ? err.message : String(err) });
    }
  };
  const showKept = (kept: Kept) => {
    const { data } = kept;
    const shown = { status: data.status ?? 0, statusText: '', ms: data.ms ?? 0, headers: data.kind ? ([['content-type', data.kind]] as [string, string][]) : [], text: data.body ?? '', size: data.size ?? 0 };
    change({ answer: { ...shown, asName: data.as ?? '', held: null } });
  };

  const send = async () => {
    if (path.missing.length > 0) return change({ wrong: `Fill in ${path.missing.map((name) => `{${name}}`).join(', ')} first.` });
    if (place.saved) return sendSaved(place.saved);
    // Not saved: filled here with the environment's variables, and never a secret, which the page is not handed.
    let [sendPath, sendBody] = [whole, body];
    if (namesIn(whole + body).length > 0) {
      const environment = (environmentsOf.value[place.project] ?? []).find((one) => one.name === place.environment);
      if (!environment) return change({ wrong: `This says ${namesIn(whole + body).map((name) => `{{${name}}}`).join(', ')}, which is filled from an environment: choose one.` });
      const vars = Object.fromEntries(Object.entries(environment.vars).map(([name, one]) => [name, one.value]));
      const secrets = Object.keys(environment.secrets ?? {});
      const [shownPath, shownBody] = [fillShown(whole, vars, secrets), fillShown(body, vars, secrets)];
      const named = [...new Set([...shownPath.secrets, ...shownBody.secrets])];
      if (named.length > 0) return change({ wrong: `${named.map((name) => `{{${name}}}`).join(', ')} is a secret, which the factory fills as it sends a saved request, and this page is never handed: save it to send it.` });
      const missing = [...new Set([...shownPath.missing, ...shownBody.missing])];
      if (missing.length > 0) return change({ wrong: `${place.environment} has no variable called ${missing.join(', ')}.` });
      [sendPath, sendBody] = [shownPath.text, shownBody.text];
    }
    const read = bodyOf(sendBody);
    if (read.wrong) return change({ wrong: read.wrong });
    const key = heldKeys.value.find((one) => one.id === now.as);
    const asName = key ? key.name : 'you';
    const held = key ? key.scopes : (me.value?.principal.scopes ?? null);
    change({ sending: true, wrong: undefined });
    try {
      const answer = await sendTried({ method: route.method, path: sendPath, body: read.value === undefined ? undefined : JSON.stringify(read.value) }, now.as);
      // A key's token that is refused is let go: it was withdrawn, or rolled.
      if (key && answer.status === 401) letTokenGo(key.id);
      change({ sending: false, answer: { ...answer, asName, held } });
      triedHere.value = kept(triedHere.value, { n: ++sentCount, route, values: now.values, params: now.params, body, as: now.as, asName, status: answer.status, ms: answer.ms, at: Date.now() });
    } catch (err) {
      change({ sending: false, wrong: err instanceof Error ? err.message : String(err) });
    }
  };
  const copy = (text: string, what: string) => void toClipboard(text).then(() => toast(`Copied as ${what}.`), () => toast(`It could not be copied: ${text}`, true));

  return (
    <div class="try">
      <div class="try-line">
        <span class={`try-method try-${route.method.toLowerCase()}`}>{route.method}</span>
        <code class="try-path">{whole}</code>
      </div>
      <p class="faint try-does"><Ticked text={route.does} /></p>
      <p class="faint try-scope">Takes: <Ticked text={route.scope} /></p>

      {parts.length > 0 && (
        <fieldset class="try-group">
          <legend>The path</legend>
          {parts.map((part) => (
            <label class="try-field" key={part.name}>
              <span>{part.rest ? `{*${part.name}}` : `{${part.name}}`}</span>
              <input value={now.values[part.name] ?? ''} placeholder={part.rest ? 'the rest of the path, its / kept' : part.name} onInput={(event) => change({ values: { ...now.values, [part.name]: event.currentTarget.value } })} />
            </label>
          ))}
        </fieldset>
      )}

      <fieldset class="try-group">
        <legend>Query</legend>
        {now.params.map((param, at) => (
          <div class="try-param" key={at}>
            <input aria-label="Parameter's name" placeholder="name" value={param.name} onInput={(event) => change({ params: now.params.map((one, n) => (n === at ? { ...one, name: event.currentTarget.value } : one)) })} />
            <input aria-label="Parameter's value" placeholder="value" value={param.value} onInput={(event) => change({ params: now.params.map((one, n) => (n === at ? { ...one, value: event.currentTarget.value } : one)) })} />
            <button type="button" class="ghost icon" aria-label={`Remove ${param.name || 'the parameter'}`} title="Remove" onClick={() => change({ params: now.params.filter((_, n) => n !== at) })}>
              ×
            </button>
          </div>
        ))}
        <button type="button" class="ghost try-add" onClick={() => change({ params: [...now.params, { name: '', value: '' }] })}>
          + Add a parameter
        </button>
      </fieldset>

      {sendsBody(route.method) && (
        <fieldset class="try-group">
          <legend>Body (JSON)</legend>
          <textarea class="try-body" aria-label="Body" spellcheck={false} rows={Math.min(14, Math.max(3, now.body.split('\n').length + 1))} value={now.body} onInput={(event) => change({ body: event.currentTarget.value, wrong: undefined })} />
          {bodyOf(now.body).wrong && <p class="try-wrong">{bodyOf(now.body).wrong}</p>}
        </fieldset>
      )}

      <SentAs as={now.as} onAs={(as) => change({ as })} />
      <SavedBox place={place} onPlace={(next) => change({ place: { ...place, ...next } })} onSave={() => void save()} saving={!!now.sending} />
      <ChecksBox checks={now.checks} onChecks={(checks) => change({ checks })} />

      <div class="try-acts">
        <button type="button" class="primary" disabled={now.sending} onClick={() => void send()}>
          {now.sending ? 'Sending…' : 'Send'}
        </button>
        {sender.value && (
          <button type="button" onClick={() => copy(sentWith(request, sender.value), sender.value)} title="As the API guide writes a request out: the key as $TOKEN and the factory's address as $URL">
            Copy as {sender.value}
          </button>
        )}
        <button type="button" onClick={() => copy(commandOf(request, cli), `${cli} api`)} title={`Sent as the terminal is signed in`}>
          Copy as {cli}
        </button>
      </div>
      {now.wrong && <p class="try-wrong">{now.wrong}</p>}
      {now.answer && <AnswerShown answer={now.answer} route={route} />}
      {place.saved && <KeptAnswers project={place.project} id={place.saved} onShow={showKept} />}
      <TriedList />
    </div>
  );
}

/** Who it is sent as: you, or a key whose token the page holds; and a token pasted, held for as long as the page is open. */
function SentAs({ as, onAs }: { as: string; onAs: (as: string) => void }) {
  const [token, setToken] = useState('');
  const [why, setWhy] = useState('');
  const hold = async () => {
    try {
      const key = await pasted(token);
      setToken('');
      setWhy('');
      onAs(key.id);
    } catch (err) {
      setWhy(err instanceof Error ? err.message : String(err));
    }
  };
  return (
    <fieldset class="try-group">
      <legend>Sent as</legend>
      <select aria-label="Sent as" value={as} onChange={(event) => onAs(event.currentTarget.value)}>
        <option value="you">You ({me.value?.principal.name ?? 'this session'})</option>
        {heldKeys.value.map((key) => (
          <option key={key.id} value={key.id}>
            The key {key.name} ({key.scopes.join(', ') || 'nothing'})
          </option>
        ))}
        {as !== 'you' && !heldKeys.value.some((key) => key.id === as) && <option value={as}>The key {as}, as it was saved</option>}
      </select>
      <p class="faint try-note">
        A key is offered only where this page holds its token, which the factory never shows again once it is made. To send as one of your keys, paste its token here: it is held in this page's memory
        until the page is closed, and never shown or kept.
      </p>
      <div class="try-param">
        <input type="password" autocomplete="off" aria-label="A key's token" placeholder="key_…" value={token} onInput={(event) => setToken(event.currentTarget.value)} onKeyDown={(event) => event.key === 'Enter' && token.trim() && void hold()} />
        <button type="button" disabled={!token.trim()} onClick={() => void hold()}>
          Use this key
        </button>
      </div>
      {why && <p class="try-wrong">{why}</p>}
    </fieldset>
  );
}

function AnswerShown({ answer, route }: { answer: Trying['answer'] & {}; route: Route }) {
  const [shows, setShows] = useState<'body' | 'text' | 'headers'>('body');
  const error = errorOf(answer.text);
  const refused = refusalOf(answer.status, route, answer.held, answer.asName === 'you' ? 'you' : `the key ${answer.asName}`);
  let json: { value: unknown } | null = null;
  try {
    json = answer.text ? { value: JSON.parse(answer.text) } : null;
  } catch {
    json = null;
  }
  const good = answer.status >= 200 && answer.status < 300;
  return (
    <section class="try-answer" aria-label="The answer">
      <div class="try-line">
        <span class={`try-status ${good ? 'try-good' : 'try-bad'}`}>{statusSaid(answer.status, answer.statusText)}</span>
        <span class="faint">{answer.ms} ms</span>
        <span class="faint">{fileSize(answer.size)}</span>
        <span class="faint">as {answer.asName}</span>
      </div>
      {answer.headers.some(([name, value]) => name === 'content-type' && value.includes('event-stream')) && (
        <p class="faint try-note">A stream, which stays open: what it sent first, and then it was closed.</p>
      )}
      {refused && <p class="try-refused">{refused}</p>}
      {error && (
        <p class="try-error">
          <code>{error.kind}</code> {error.message}
        </p>
      )}
      <Pills
        value={shows}
        options={[
          ['body', 'Body'],
          ['text', 'Text'],
          ['headers', `Headers (${answer.headers.length})`],
        ]}
        onChange={setShows}
      />
      {shows === 'body' && (json ? <JsonFold value={json.value} /> : <pre class="try-text">{answer.text || 'Nothing came back.'}</pre>)}
      {shows === 'text' && <pre class="try-text">{json ? JSON.stringify(json.value, null, 2) : answer.text}</pre>}
      {shows === 'headers' && (
        <table class="try-headers">
          <tbody>
            {answer.headers.map(([name, value]) => (
              <tr key={name}>
                <th>{name}</th>
                <td>{value}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}

/** What was sent from the page, newest first, each opened again into Try. */
export function TriedList() {
  const all = triedHere.value;
  if (all.length === 0) return null;
  return (
    <section class="try-history" aria-label="Sent from this page">
      <h3>Sent from this page</h3>
      <ul>
        {all.map((tried) => (
          <li key={tried.n}>
            <button type="button" class="ghost try-again" title="Open it again in Try" onClick={() => openTry(tried.route, tried)}>
              <span class={`try-method try-${tried.route.method.toLowerCase()}`}>{tried.route.method}</span>
              <code>{`${filled(tried.route.path, tried.values).path}${queryOf(tried.params)}`}</code>
              <span class={tried.status >= 200 && tried.status < 300 ? 'try-good' : 'try-bad'}>{tried.status}</span>
              <span class="faint">as {tried.asName}</span>
            </button>
          </li>
        ))}
      </ul>
      <p class="faint try-note">Kept in this page only, until it is closed.</p>
    </section>
  );
}
