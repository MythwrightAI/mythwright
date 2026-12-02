// A project's Design page: its design library, the files of its `design`
// folder (`docs/working/design.md`). Its tokens, editable, in the Tokens
// panel (`designtokens.tsx`); and each component drawn in every variant,
// in light and in dark, with its props and its notes, by the one renderer
// (`designrender.ts`) in frames of their own that run nothing.
//
// A token changed is checked as it is typed, as the daemon checks it
// (`designtokens.ts`), and everything is drawn again with it at once;
// what does not check is said in its sentence and the frames keep what
// last did. Save writes the file, which the daemon checks again; every
// page that has the library open reads it again as it hears the file
// changed (`project.file.changed`, `fileVersions`), as it does when an
// agent or another program writes it.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, ApiError } from '../api.ts';
import { CANVAS, componentsIn, COMPONENTS, SCREENS, screensIn, TOKENS, withValue } from '../designlib.ts';
import { CanvasView } from './designcanvas.tsx';
import type { Tokens } from '../designtokens.ts';
import { checkedTokens } from '../designtokens.ts';
import type { Component } from '../designtree.ts';
import { leaves, readComponent } from '../designtree.ts';
import type { Library } from '../designrender.ts';
import { propLine, variantsPage } from '../designrender.ts';
import type { Json } from '../designvalues.ts';
import { isMapping } from '../designvalues.ts';
import { covers } from '../holds.ts';
import { fileVersions, me, projects, toast, trees } from '../store.ts';
import { Empty } from '../ui.tsx';
import { PageActs } from './pagehead.tsx';
import { headWord, ThingWas } from './thingwas.tsx';
import { TokensPanel } from './designtokens.tsx';
import { SitePanel, slottedOf } from './designsite.tsx';
import { SITE_FILE } from '../designsite.ts';
import { designApi } from '../designread.ts';
import { CompareVersion, libraryOf } from './designversions.tsx';
import { SlideMark } from './slidemark.tsx';

const holds = (scope: string): boolean => covers(me.value?.principal.scopes ?? [], scope);

/** What is written, read as JSON: nothing where it is not a mapping. */
function parsed(text: string | null): Record<string, Json> | null {
  if (text === null) return null;
  try {
    const value = JSON.parse(text) as unknown;
    return isMapping(value) ? value : null;
  } catch {
    return null;
  }
}

/** Why tokens being changed would leave a component wrong that is right with those saved: none where they would not. */
function leavesWrong(tokens: Tokens, saved: Record<string, Json> | null, texts: Record<string, string>): string | null {
  const was = saved ? checkedTokens(saved) : null;
  const components: [string, unknown][] = Object.entries(texts).flatMap(([name, text]): [string, unknown][] => {
    try {
      return [[name, JSON.parse(text) as unknown]];
    } catch {
      return [];
    }
  });
  return leaves(was && !('wrong' in was) ? was : null, tokens, components);
}

export function DesignView({ project }: { project: string }) {
  const name = projects.value.find((one) => one.id === project)?.name ?? project;
  const entries = trees.value[project] ?? [];
  const has = entries.some((entry) => entry.path === TOKENS);
  const names = componentsIn(entries);
  const versions = fileVersions.value;
  const tokensRead = versions[`${project}:${TOKENS}`] ?? 0;
  const componentsRead = names.map((one) => `${one}:${versions[`${project}:${COMPONENTS}${one}.json`] ?? 0}`).join(',');
  // The tokens as they are on the disk, and as they are being changed here (none while nothing is).
  const [saved, setSaved] = useState<string | null>(null);
  const [draft, setDraft] = useState<Record<string, Json> | null>(null);
  const [texts, setTexts] = useState<Record<string, string>>({});
  const [refused, setRefused] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const writes = holds('projects:write');

  // Read again as the file changes, by whoever changed it; what is being changed here is kept as it is.
  useEffect(() => {
    if (!has || draft !== null) return;
    let gone = false;
    api.readFile(project, TOKENS).then(
      (text) => !gone && setSaved(text),
      () => !gone && setSaved(null),
    );
    return () => void (gone = true);
  }, [project, has, tokensRead, draft === null]);
  useEffect(() => {
    let gone = false;
    void Promise.all(names.map((one) => api.readFile(project, `${COMPONENTS}${one}.json`).then((text) => [one, text] as const, () => [one, ''] as const))).then(
      (read) => !gone && setTexts(Object.fromEntries(read)),
    );
    return () => void (gone = true);
  }, [project, componentsRead]);
  // The screens and the canvas, read again the same way.
  const screenNames = screensIn(entries);
  const screensRead = screenNames.map((one) => `${one}:${versions[`${project}:${SCREENS}${one}.json`] ?? 0}`).join(',');
  const [screenTexts, setScreenTexts] = useState<Record<string, string>>({});
  useEffect(() => {
    let gone = false;
    void Promise.all(screenNames.map((one) => api.readFile(project, `${SCREENS}${one}.json`).then((text) => [one, text] as const, () => [one, ''] as const))).then(
      (read) => !gone && setScreenTexts(Object.fromEntries(read)),
    );
    return () => void (gone = true);
  }, [project, screensRead]);
  const hasCanvas = entries.some((entry) => entry.path === CANVAS);
  const canvasRead = versions[`${project}:${CANVAS}`] ?? 0;
  const [canvas, setCanvas] = useState<string | null>(null);
  useEffect(() => {
    let gone = false;
    if (!hasCanvas) return setCanvas(null);
    api.readFile(project, CANVAS).then(
      (text) => !gone && setCanvas(text),
      () => !gone && setCanvas(null),
    );
    return () => void (gone = true);
  }, [project, hasCanvas, canvasRead]);
  // The site made of the screens, read again the same way.
  const hasSite = entries.some((entry) => entry.path === SITE_FILE);
  const siteRead = versions[`${project}:${SITE_FILE}`] ?? 0;
  const [site, setSite] = useState<string | null>(null);
  useEffect(() => {
    let gone = false;
    if (!hasSite) return setSite(null);
    api.readFile(project, SITE_FILE).then(
      (text) => !gone && setSite(text),
      () => !gone && setSite(null),
    );
    return () => void (gone = true);
  }, [project, hasSite, siteRead]);
  // Where a project has a canvas, it is what is shown first.
  const [part, setPart] = useState<'library' | 'canvas' | 'site' | null>(null);
  // A version opened on the canvas to look at, read-only (D8), and whether it is being compared with now.
  const [viewing, setViewing] = useState<{ name: string; files: Record<string, string> } | null>(null);
  const [comparing, setComparing] = useState(false);
  useEffect(() => setViewing(null), [project]);
  const openVersion = (name: string) =>
    void designApi.version(project, name).then(
      (version) => (setViewing(version), setComparing(false)),
      (error: unknown) => toast(error instanceof ApiError ? error.message : String(error), true),
    );
  const restore = async (name: string) => {
    try {
      const done = await designApi.restore(project, name);
      setViewing(null);
      toast(`The design is as “${name}” had it. What it was is kept as “${done.before}”.`);
    } catch (error) {
      toast(error instanceof ApiError ? error.message : String(error), true);
    }
  };
  const showing = part ?? (hasCanvas ? 'canvas' : 'library');

  const raw = draft ?? parsed(saved);
  const checked = raw ? checkedTokens(raw) : saved === null ? null : { wrong: 'The tokens are not JSON, or not a mapping of groups and tokens.' };
  const wrong = checked && 'wrong' in checked ? checked.wrong : (draft && checked ? leavesWrong(checked, parsed(saved), texts) : null);
  // What last checked is what is drawn while what is typed does not.
  const good = useRef<Tokens | null>(null);
  if (checked && !('wrong' in checked)) good.current = checked;
  const tokens = good.current;
  const components = useMemo(() => new Map<string, Component | { wrong: string }>(names.map((one) => [one, readComponent(one, texts[one] ?? '{}', tokens)])), [texts, tokens, names.join()]);
  const library: Library = useMemo(
    () => ({ tokens, components: new Map([...components].filter((entry): entry is [string, Component] => !('wrong' in entry[1]))) }),
    [components, tokens],
  );

  const set = (path: string, mode: string, value: Json | null) => {
    if (!raw) return;
    setRefused(null);
    setDraft(withValue(raw, path, mode, value));
  };
  const save = async () => {
    if (!draft || wrong) return;
    setBusy(true);
    const text = `${JSON.stringify(draft, null, 2)}\n`;
    try {
      await api.writeFile(project, TOKENS, text);
      setSaved(text);
      setDraft(null);
      toast('Saved the tokens.');
    } catch (error) {
      setRefused(error instanceof ApiError ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  };
  const make = async () => {
    setBusy(true);
    try {
      const applied = await api.apply({ blueprint: 'std/design-library', project, wait: true });
      if (applied.finished?.status !== 'ok') toast(applied.finished?.error ?? 'The design library was not made.', true);
    } catch (error) {
      toast(error instanceof Error ? error.message : String(error), true);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div class="design-page">
      <div class="view-head">
        <h1 class="grow truncate">
          {name} {headWord(project, 'design', 'design')}
          <ThingWas project={project} thing="design" />
        </h1>
        <PageActs tab={{ kind: 'design', project }} last />
      </div>
      <div class="view-body stack design-body">
        {!has ? (
          <div class="panel">
            <Empty title="No design library yet">
              <p class="muted">A design library is the project's tokens (colours, type, spacing, light and dark) and its components drawn with them, as files of its design folder that people and agents change alike.</p>
              {holds('blueprints:run') && (
                <button class="primary" type="button" disabled={busy} onClick={() => void make()}>
                  Make a design library
                </button>
              )}
            </Empty>
          </div>
        ) : (
          <>
            <div class="view-tabs-list design-parts" role="tablist" aria-label="Design">
              {(['canvas', 'library', 'site'] as const).map((one) => (
                <button key={one} type="button" role="tab" class="view-tab" aria-selected={showing === one} onClick={() => setPart(one)}>
                  {one === 'canvas' ? 'Canvas' : one === 'library' ? 'Library' : 'Site'}
                </button>
              ))}
              <SlideMark />
            </div>
            {showing === 'site' ? (
              <SitePanel project={project} text={hasSite ? site : null} screens={screenNames} components={slottedOf(names, texts)} writes={writes} />
            ) : showing === 'canvas' && viewing ? (
              <VersionShown
                project={project}
                viewing={viewing}
                comparing={comparing}
                now={{
                  ...Object.fromEntries(Object.entries(screenTexts).map(([one, text]) => [`${SCREENS}${one}.json`, text])),
                  ...Object.fromEntries(Object.entries(texts).map(([one, text]) => [`${COMPONENTS}${one}.json`, text])),
                }}
                library={library}
                writes={writes}
                onCompare={() => setComparing((was) => !was)}
                onRestore={() => void restore(viewing.name)}
                onBack={() => setViewing(null)}
              />
            ) : showing === 'canvas' ? (
              <CanvasView
                project={project}
                library={library}
                text={hasCanvas ? canvas : null}
                texts={screenTexts}
                componentTexts={texts}
                writes={writes}
                site={hasSite ? site : null}
                onVersion={openVersion}
              />
            ) : (
          <>
            <section class="panel design-panel" aria-label="Tokens">
              <div class="panel-head">
                <h2 class="grow">Tokens</h2>
                {draft && writes && (
                  <>
                    <button type="button" disabled={busy} onClick={() => (setDraft(null), setRefused(null))}>
                      Discard
                    </button>
                    <button class="primary" type="button" disabled={busy || !!wrong} title={wrong ?? undefined} onClick={() => void save()}>
                      Save
                    </button>
                  </>
                )}
              </div>
              {(wrong ?? refused) && (
                <p class="design-wrong" role="alert">
                  {wrong ?? refused}
                </p>
              )}
              {raw && tokens ? <TokensPanel raw={raw} tokens={tokens} onSet={set} writes={writes} /> : !wrong && <p class="muted design-reading">Reading the tokens…</p>}
            </section>
            <section class="design-components" aria-label="Components">
              {names.length === 0 && <Empty title="No components yet">{`Each is a file of ${COMPONENTS}, a tree of nodes with its props and variants.`}</Empty>}
              {names.map((one) => (
                <ComponentCard key={one} name={one} read={components.get(one)!} library={library} />
              ))}
            </section>
          </>
            )}
          </>
        )}
      </div>
    </div>
  );
}

/** The files of a design whose path is in `folder`, by their names. */
const named = (files: Record<string, string>, folder: string) =>
  Object.fromEntries(Object.entries(files).filter(([path]) => path.startsWith(folder) && path.endsWith('.json')).map(([path, text]) => [path.slice(folder.length, -'.json'.length), text]));

/** A version opened on the canvas, read-only: what it is, Compare with now, Restore and Back to now over it. */
function VersionShown(props: {
  project: string;
  viewing: { name: string; files: Record<string, string> };
  comparing: boolean;
  now: Record<string, string>;
  library: Library;
  writes: boolean;
  onCompare: () => void;
  onRestore: () => void;
  onBack: () => void;
}) {
  const { viewing, comparing } = props;
  const library = useMemo(() => libraryOf(viewing.files), [viewing]);
  return (
    <>
      <div class="design-version-bar row" role="status" data-version={viewing.name}>
        <strong class="grow">Viewing “{viewing.name}”, read-only</strong>
        <button type="button" aria-pressed={comparing} onClick={props.onCompare}>
          Compare with now
        </button>
        {props.writes && (
          <button type="button" class="primary" onClick={props.onRestore}>
            Restore
          </button>
        )}
        <button type="button" onClick={props.onBack}>
          Back to now
        </button>
      </div>
      {comparing ? (
        <CompareVersion name={viewing.name} files={viewing.files} now={props.now} library={props.library} />
      ) : (
        <CanvasView
          key={viewing.name}
          project={props.project}
          library={library}
          text={viewing.files[CANVAS] ?? null}
          texts={named(viewing.files, SCREENS)}
          componentTexts={named(viewing.files, COMPONENTS)}
          writes={false}
          site={viewing.files[SITE_FILE] ?? null}
          version={viewing.name}
        />
      )}
    </>
  );
}

/** One component: what it is called and said to be for, its props, and every variant of it in light and in dark. */
function ComponentCard({ name, read, library }: { name: string; read: Component | { wrong: string }; library: Library }) {
  if ('wrong' in read)
    return (
      <article class="panel design-component" data-component={name}>
        <div class="panel-head">
          <h2 class="grow">{name}</h2>
        </div>
        <p class="design-wrong" role="alert">
          {read.wrong}
        </p>
      </article>
    );
  const title = read.title ?? name;
  return (
    <article class="panel design-component" data-component={name}>
      <div class="panel-head">
        <h2 class="grow">{title}</h2>
        <code class="faint">{name}</code>
      </div>
      <div class="design-about">
        {read.notes && <p>{read.notes}</p>}
        {read.props.length > 0 && (
          <ul class="design-props">
            {read.props.map((prop) => (
              <li key={prop.name}>
                <code>{propLine(prop)}</code>
              </li>
            ))}
          </ul>
        )}
      </div>
      <div class="design-frames">
        {(['light', 'dark'] as const).map((theme) => (
          <figure key={theme} class="design-frame">
            <figcaption>{theme === 'light' ? 'Light' : 'Dark'}</figcaption>
            <Drawn title={`${title} in ${theme}`} page={variantsPage(read, library, theme)} />
          </figure>
        ))}
      </div>
    </article>
  );
}

/**
 * A page drawn in a frame of its own that runs nothing (no `allow-scripts`),
 * as tall as what is in it: measured as it loads and as its width changes,
 * which the page beside it may do since nothing in the frame can.
 */
function Drawn({ title, page }: { title: string; page: string }) {
  const frame = useRef<HTMLIFrameElement>(null);
  const fit = () => {
    const shown = frame.current;
    const inside = shown?.contentDocument?.documentElement;
    if (shown && inside) shown.style.height = `${Math.ceil(inside.scrollHeight)}px`;
  };
  useEffect(() => {
    const shown = frame.current;
    if (!shown || typeof ResizeObserver === 'undefined') return;
    const watching = new ResizeObserver(fit);
    watching.observe(shown);
    return () => watching.disconnect();
  }, []);
  return <iframe ref={frame} class="design-drawn" title={title} sandbox="allow-same-origin" srcdoc={page} onLoad={fit} />;
}
