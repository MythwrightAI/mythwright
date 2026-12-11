// The layout blocks of a page as the factory draws them (`layoutdrawn.ts`
// draws them, the same on a site): what the client draws its own way, and
// the design library of the project a page is of, which its sections'
// colours, its components and its forms are drawn from.
//
// - A colour token is a variable of the page (`--page-color-…`), given by
//   the tokens of the project's library (`PageTokens`), and the theme's own
//   second ground where the page has none.
// - A route of the site leads nowhere in the factory: the button says where
//   it leads on the site. An address elsewhere opens in a window of its own.
// - A component or a form is drawn by the client's renderer of a design
//   (`designrender.ts`), as the Design page draws it, in a frame that runs
//   nothing and is as tall as what it draws (`DesignEmbed`).
// - The project's library is read once for every page that draws from it,
//   and again as any of its files changes (`useDesign`); it also says what
//   a page's `/` menu offers (`design/blocks.json`, `layoutoffered.ts`).

import { createContext } from 'preact';
import type { ComponentChildren } from 'preact';
import { signal } from '@preact/signals';
import { useContext, useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { laidSheet, SHIPPED_BREAKPOINTS } from '../blockstyles.ts';
import { breakpointsOf } from '../designbreakpoints.ts';
import { PREVIEWS } from '../pagedesign.ts';
import { COMPONENTS, componentsIn, TOKENS } from '../designlib.ts';
import { drawTree, page } from '../designrender.ts';
import type { Library } from '../designrender.ts';
import { checkedTokens, tokensCss } from '../designtokens.ts';
import type { Component, Node } from '../designtree.ts';
import { checkedTree, readComponent } from '../designtree.ts';
import type { Embed } from '../layoutdrawn.ts';
import { fenced } from '../layouts.ts';
import type { LayoutLanguage } from '../layouts.ts';
import { BLOCKS_FILE, offeredOf, SHIPPED_OFFERED } from '../layoutoffered.ts';
import type { Offered } from '../layoutoffered.ts';
import { fileVersions, refreshTree, trees } from '../store.ts';
import { topics } from '../topicsread.ts';
import { CodeBox } from './codeblock.tsx';
import { WordsOf } from './pathlink.tsx';

/** The project whose design library draws a page's layout blocks, where it is not the project its words are of (a topic's). */
export const DesignOf = createContext<string | null>(null);

/** What a page draws from its project's design library, and what its `/` menu offers. */
export interface Design {
  library: Library;
  /** Each component's name, with whether it has a slot (a template a page may be drawn in). */
  components: { name: string; title: string; slotted: boolean; root: Node }[];
  offered: Offered[];
}

/** Each project's design as read last, by the files' versions it was read at. */
const kept = signal<Record<string, { key: string; design: Design }>>({});
const reading = new Set<string>();

/** Whether a tree holds a slot. */
const slotted = (node: Node): boolean => node.kind === 'slot' || (node.children ?? []).some(slotted);

async function read(project: string, key: string, names: string[], blocks: boolean): Promise<void> {
  const text = (path: string) => api.readFile(project, path).then(
    (said) => said,
    () => null,
  );
  const [tokensText, offeredText, ...componentTexts] = await Promise.all([text(TOKENS), blocks ? text(BLOCKS_FILE) : Promise.resolve(null), ...names.map((one) => text(`${COMPONENTS}${one}.json`))]);
  let raw: unknown = null;
  try {
    raw = tokensText === null ? null : JSON.parse(tokensText);
  } catch {
    raw = null;
  }
  const checked = raw === null ? null : checkedTokens(raw);
  const tokens = checked && !('wrong' in checked) ? checked : null;
  const components = new Map<string, Component>();
  names.forEach((name, at) => {
    const one = readComponent(name, componentTexts[at] ?? '', tokens);
    if (!('wrong' in one)) components.set(name, one);
  });
  const offered = offeredText === null ? null : offeredOf(offeredText);
  const design: Design = {
    library: { tokens, components },
    components: [...components.values()].map((one) => ({ name: one.name, title: one.title || one.name, slotted: slotted(one.root), root: one.root })),
    offered: offered && !('wrong' in offered) ? offered : SHIPPED_OFFERED,
  };
  kept.value = { ...kept.value, [project]: { key, design } };
}

/** The design library of `project` as it is now: nothing while it is read, or where there is no project. */
export function useDesign(project: string | null): Design | null {
  const entries = project ? trees.value[project] : undefined;
  useEffect(() => {
    if (project && !entries) void refreshTree(project).catch(() => undefined);
  }, [project, entries === undefined]);
  const names = entries ? componentsIn(entries) : [];
  const blocks = (entries ?? []).some((entry) => entry.path === BLOCKS_FILE);
  const versions = fileVersions.value;
  const paths = [TOKENS, ...names.map((one) => `${COMPONENTS}${one}.json`), ...(blocks ? [BLOCKS_FILE] : [])];
  const key = paths.map((path) => `${path}:${versions[`${project}:${path}`] ?? 0}`).join(',');
  const have = project ? kept.value[project] : undefined;
  useEffect(() => {
    if (!project || !entries || have?.key === key || reading.has(`${project}|${key}`)) return;
    reading.add(`${project}|${key}`);
    void read(project, key, names, blocks).finally(() => reading.delete(`${project}|${key}`));
  }, [project, key, entries !== undefined]);
  return project && entries ? (have?.design ?? null) : null;
}

/** What the `/` menu offers a page of `project`: its library's own, or what ships. */
export function offeredFor(project: string | null): Offered[] {
  return (project && kept.value[project]?.design.offered) || SHIPPED_OFFERED;
}

/** The variable a token is as a page of the factory draws it (`layoutdrawn.ts`, said there for the editor too). */
export { tokenVariable } from '../layoutdrawn.ts';

/** The tokens of the library of `project` as the variables a page's layout blocks are drawn in (`--page-…`), on whatever is inside `.page-themed`. */
export function PageTokens({ project }: { project: string | null }) {
  const design = useDesign(project);
  const tokens = design?.library.tokens;
  if (!tokens) return null;
  // The factory says its light on the page (`data-light`), and its dark by saying none.
  const css = tokensCss(tokens, { light: '.page-themed', dark: ':root:not([data-light]) .page-themed', system: '', prefix: '--page-' });
  return <style data-page-tokens={project ?? ''}>{css}</style>;
}

/** The places a page is drawn at a width whatever the window's: the Design panel's Preview (`pagedesign.ts`). */
const PREVIEWED = PREVIEWS.flatMap((one) => (one.width === null ? [] : [{ selector: `.topic-page[data-preview="${one.at}"]`, width: one.width }]));

/** The sheet a page's blocks' keys are laid out by at each width (`blockstyles.ts`): the project's library's breakpoints, or the shipped ones. */
export function LaidSheet({ project }: { project: string | null }) {
  const tokens = useDesign(project)?.library.tokens ?? null;
  const widths = tokens ? breakpointsOf(tokens) : SHIPPED_BREAKPOINTS;
  return <style data-laid-sheet={project ?? ''}>{laidSheet(widths, PREVIEWED)}</style>;
}

/** What a frame of a component or a form is laid out by, beside the tokens: the page's own ground left showing. */
const EMBED_SHEET = `html, body { background: transparent; color: var(--color-text, CanvasText); }
body { display: block; padding: 2px; }`;

/** The light a frame is drawn in, said to the browser too: a frame of another than the page's is drawn on an opaque ground. */
const schemed = (light: boolean): string => `${EMBED_SHEET}\n:root { color-scheme: ${light ? 'light' : 'dark'}; }`;

/** Whether the factory is in its light now. */
const lightNow = (): boolean => typeof document !== 'undefined' && document.documentElement.dataset.light !== undefined;

/** A component or a form of the design library, drawn as the Design page draws one, in a frame that runs nothing and is as tall as what it draws. */
export function DesignEmbed({ embed, record = null }: { embed: Embed; record?: string | null }) {
  const [designOf, wordsOf] = [useContext(DesignOf), useContext(WordsOf)];
  // Drawn in the editor, it is drawn apart from the page round it (`write/drawn.ts`): the topic its words are of says whose library it is.
  const project = designOf ?? wordsOf ?? topics.value.find((one) => one.id === record)?.project ?? null;
  const design = useDesign(project);
  const frame = useRef<HTMLIFrameElement>(null);
  const [height, setHeight] = useState(48);
  const [light, setLight] = useState(lightNow());
  useEffect(() => {
    const changed = () => setLight(lightNow());
    window.addEventListener('themechange', changed);
    return () => window.removeEventListener('themechange', changed);
  }, []);
  const name = embed.is === 'component' ? String((embed.node.props as { component?: unknown }).component ?? '') : '';
  const missing = embed.is === 'component' && design !== null && !design.library.components.has(name);
  const tree = design && !missing ? checkedTree(embed.node, { props: [], tokens: design.library.tokens }) : null;
  const html = tree && !('wrong' in tree) ? page(design!.library.tokens, drawTree(tree, {}, design!.library), light ? 'light' : 'dark', schemed(light)) : null;
  // Measured once what it draws is laid out, and again as it changes size (its words wrapping as the column narrows).
  useLayoutEffect(() => {
    const box = frame.current;
    if (!box || html === null) return;
    let watching: ResizeObserver | null = null;
    const measure = () => {
      const body = box.contentDocument?.body;
      if (!body) return;
      setHeight(Math.max(24, Math.ceil(body.getBoundingClientRect().height)));
      if (!watching) {
        watching = new ResizeObserver(measure);
        watching.observe(body);
      }
    };
    box.addEventListener('load', measure);
    measure();
    return () => {
      box.removeEventListener('load', measure);
      watching?.disconnect();
    };
  }, [html]);
  if (!project) return <p class="faint laid-said">A {embed.is === 'component' ? 'component' : 'form'} is drawn from the design library of the page's project: this page is of no project.</p>;
  if (missing) return <p class="faint laid-said">The design library has no component {name}.</p>;
  if (tree && 'wrong' in tree) return <p class="faint laid-said">{tree.wrong}</p>;
  if (html === null) return <p class="faint laid-said">Reading the design library</p>;
  return <iframe ref={frame} class="laid-embed-frame" title={embed.is === 'component' ? `The component ${name}` : 'A form'} sandbox="allow-same-origin" srcdoc={html} style={{ height: `${height}px` }} />;
}

/** A layout block that cannot be read: its code, and what is wrong with it under it. */
export function LayoutUndrawn({ lang, text, wrong }: { lang: string; text: string; wrong: string }) {
  return (
    <div class="code-undrawn laid-wrong" data-lang={lang}>
      <CodeBox text={text} />
      <p class="faint code-undrawn-said">{wrong}</p>
    </div>
  );
}

/** What draws a layout block where a block of code is drawn by its language (`RENDERERS`): as the page reads it, through `Prose`. */
export function layoutRenderer(lang: LayoutLanguage, draw: (text: string, record: string | null) => ComponentChildren) {
  return (text: string, _code: ComponentChildren, record: string | null) => draw(fenced(lang, text), record);
}
