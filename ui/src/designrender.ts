// The one renderer of a design: a tree of nodes and the tokens become HTML
// and CSS. The library page draws each component with it, and the canvas,
// Play and a site published (D2, D5, D7) are to draw with it too, so it is
// small and pure: text in, text out, nothing read and nothing run.
//
// Tokens are custom properties (`tokensCss`), and a node's style names
// them as variables, so that a token changed is a variable changed and
// every node that names it follows; light and dark are the same variables
// again under `[data-theme="dark"]`, or the system's dark where a page
// says no theme. Each node drawn is given a class of its own and its
// `data-node`, which is how a page (and a check) finds it again.

import type { Breakpoint } from './designbreakpoints.ts';
import { drawnOrder } from './designborder.ts';
import { breakpointsOf, queryOf, widestFirst } from './designbreakpoints.ts';
import { resolve } from './designinstance.ts';
import type { Component, Node, Prop, Style } from './designtree.ts';
import { DEEPEST_INSTANCE, PROPERTIES, variantProps } from './designtree.ts';
import type { Tokens } from './designtokens.ts';
import { cssName, tokensCss, TYPOGRAPHY_CSS } from './designtokens.ts';
import type { Json } from './designvalues.ts';
import { reference } from './designvalues.ts';

/** What a draw comes to: the markup, and the rules its nodes' classes are given. */
export interface Drawn {
  html: string;
  css: string;
}

/** What a tree is drawn with: the tokens, and the components an instance may name. */
export interface Library {
  tokens: Tokens | null;
  components: ReadonlyMap<string, Component>;
}

export { DEEPEST_INSTANCE };

export const escapeText = (text: string): string => text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
export const escapeAttr = (text: string): string => escapeText(text).replaceAll('"', '&quot;');

/** A style value as CSS writes it: each token named in it is its variable; a number is pixels where the property is a measure. */
export function cssValue(property: string, value: string | number): string {
  const takes = PROPERTIES[property];
  if (typeof value === 'number') {
    const measure = !!takes && 'tokens' in takes && takes.tokens.includes('dimension') && !takes.tokens.includes('number');
    return measure ? `${value}px` : String(value);
  }
  return value.replace(/\{([A-Za-z0-9_.-]+)\}/g, (_, path: string) => `var(${cssName(path)})`);
}

/**
 * A node's style, with what of `when` its props match laid over it, as
 * declarations: in the order of the properties' names, but that a side's
 * border comes after the whole box's (`drawnOrder`), as the daemon's
 * renderer has them (`design::render`), so that a shorthand comes before
 * what it is short for, and a published page is drawn as the canvas is.
 */
export function declarations(style: Style): string[] {
  const said: string[] = [];
  for (const property of drawnOrder(Object.keys(style))) {
    const value = style[property]!;
    if (property === 'typography') {
      const to = typeof value === 'string' ? reference(value) : null;
      if (to !== null) for (const [css] of TYPOGRAPHY_CSS) said.push(`${css}: var(${cssName(to)}-${css})`);
      continue;
    }
    said.push(`${property}: ${cssValue(property, value)}`);
  }
  return said;
}

const matches = (asked: Record<string, Json>, props: Record<string, Json>): boolean => Object.entries(asked).every(([name, value]) => props[name] === value);

/** The style `node` is drawn with where its component's props are `props`. */
export function styleFor(node: Node, props: Record<string, Json>): Style {
  return node.when.reduce<Style>((style, one) => (matches(one.if, props) ? { ...style, ...one.style } : style), { ...node.style });
}

interface Drawing {
  library: Library;
  breakpoints: Breakpoint[];
  rules: string[];
  next: number;
  /** The components being drawn, outermost first: one that draws itself again is drawn as a mark. */
  within: string[];
}

/**
 * Whose a node drawn is: the tree's own (`owner` none), marked by its id
 * (`data-node`); or a node inside the instance `owner` of the tree, marked
 * by that instance and its path below it (`data-of`, `data-path`), so that
 * it is found to be overridden and never taken for a node of the tree.
 */
interface Place {
  owner: string | null;
  prefix: string;
}
const OWN: Place = { owner: null, prefix: '' };
/** What a child given to an instance's slot is marked as by `resolve`: drawn where the instance is, as what it was. */
const GIVEN = Symbol('given');
const GIVEN_PLACE = Symbol('given place');
type Given = Node & { [GIVEN]?: true; [GIVEN_PLACE]?: Place };

/** A node of what `resolve` gives, as the renderer draws one: every key a node has, with nothing said where it says nothing. */
function asNode(raw: Record<string, Json>): Given {
  const node: Given = {
    id: String(raw.id ?? ''),
    kind: raw.kind as Node['kind'],
    ...(typeof raw.name === 'string' ? { name: raw.name } : {}),
    props: (raw.props ?? {}) as Record<string, Json>,
    binds: (raw.binds ?? {}) as Record<string, string>,
    style: (raw.style ?? {}) as Style,
    when: (raw.when ?? []) as Node['when'],
    if: (raw.if ?? {}) as Record<string, Json>,
    ...(raw.at ? { at: raw.at as Record<string, Style> } : {}),
    children: ((raw.children ?? []) as Record<string, Json>[]).map((child) => ((child as unknown as Given)[GIVEN] ? (child as unknown as Given) : asNode(child))),
  };
  return node;
}

/** A prop of `node` as it is drawn: the component's prop it binds, else its own. */
function propOf(node: Node, name: string, props: Record<string, Json>): string | null {
  const bound = node.binds[name];
  const value = bound !== undefined ? props[bound] : node.props[name];
  return value === undefined || value === null ? null : typeof value === 'string' ? value : JSON.stringify(value);
}

function drawNode(node: Node, props: Record<string, Json>, drawing: Drawing, place: Place = OWN, root: string | null = null): string {
  if (!matches(node.if, props)) return '';
  if (node.kind === 'instance') return drawInstance(node, drawing, place);
  const own = `n${(drawing.next += 1)}`;
  const said = declarations(styleFor(node, props));
  // The top node of an instance is drawn with the instance's style laid over its own: its rule is the stronger.
  const selector = root !== null ? `.${own}.${own}` : `.${own}`;
  if (said.length) drawing.rules.push(`${selector} { ${said.join('; ')}; }`);
  // What it says at each breakpoint, widest first, so that the narrowest that applies wins.
  const at = node.at ?? {};
  for (const one of widestFirst(drawing.breakpoints, at)) {
    const there = declarations(at[one.name] ?? {});
    if (!there.length) continue;
    const rule = `${selector} { ${there.join('; ')}; }`;
    const query = queryOf(drawing.breakpoints, one.name);
    drawing.rules.push(query === null ? rule : `@media ${query} { ${rule} }`);
  }
  const marks = `class="${own}" ${root ?? markOf(node.id, place)}`;
  const attr = (name: string, as: string = name): string => {
    const value = propOf(node, name, props);
    return value === null ? '' : ` ${as}="${escapeAttr(value)}"`;
  };
  const inside = (nodes: Node[]): string => nodes.map((child) => drawChild(child, props, drawing, place)).join('');
  switch (node.kind) {
    case 'text': {
      const tag = String(node.props.tag ?? 'span');
      return `<${tag} ${marks}${tag === 'a' ? attr('href') : ''}>${escapeText(propOf(node, 'text', props) ?? '')}</${tag}>`;
    }
    case 'image':
      // A picture with nowhere to come from yet is drawn as its box, not as a broken picture.
      return propOf(node, 'src', props) ? `<img ${marks}${attr('src')}${attr('alt')}>` : `<div ${marks} role="img"${attr('alt', 'aria-label')}></div>`;
    case 'slot':
      // A slot drawn by itself (a component on its own page) draws what it holds where it is given nothing.
      return `<div ${marks} data-slot="${escapeAttr(String(node.props.name ?? ''))}">${inside(node.children)}</div>`;
    case 'frame': {
      const tag = String(node.props.tag ?? 'div');
      const attrs = `${attr('href')}${attr('label', 'aria-label')}${attr('placeholder')}${attr('type')}`;
      if (tag === 'input') return `<input ${marks}${attrs}>`;
      return `<${tag} ${marks}${attrs}>${tag === 'textarea' ? '' : inside(node.children)}</${tag}>`;
    }
    case 'form':
      return `<form ${marks} data-form="${escapeAttr(plain(node.props.name))}">${inside(node.children)}</form>`;
    case 'input':
    case 'select':
    case 'checkbox':
      return drawField(node, props, marks);
    case 'submit':
      return `<button ${marks} type="submit">${escapeText(propOf(node, 'text', props) ?? 'Send')}</button>`;
  }
  return '';
}

/** A value as JavaScript's `String` writes it, nothing where it is not said. */
const plain = (value: Json | undefined): string => (value === undefined ? '' : String(value));

/** A field of a form: its label, its control with what it is held to, and where what is wrong with it is said. */
function drawField(node: Node, props: Record<string, Json>, marks: string): string {
  const said = node.props;
  const name = plain(said.name);
  const labelled = propOf(node, 'label', props);
  const label = `<span data-label>${escapeText(labelled !== null && labelled.trim() !== '' ? labelled : name)}</span>`;
  const flag = (key: string, as: string): string => (said[key] === true ? ` ${as}` : '');
  const length = (key: string, as: string): string => (typeof said[key] === 'number' && Number.isInteger(said[key]) && (said[key] as number) >= 0 ? ` ${as}="${said[key]}"` : '');
  const named = ` name="${escapeAttr(name)}"`;
  const placeholderOf = propOf(node, 'placeholder', props);
  const placeholder = placeholderOf === null ? '' : ` placeholder="${escapeAttr(placeholderOf)}"`;
  const says = '<small data-says aria-live="polite"></small>';
  let control: string;
  if (node.kind === 'select') {
    const first = placeholderOf === null ? '' : `<option value="">${escapeText(placeholderOf)}</option>`;
    const options = (Array.isArray(said.options) ? said.options : []).map((one) => `<option>${escapeText(plain(one))}</option>`).join('');
    control = `${label}<select${named}${flag('required', 'required')}>${first}${options}</select>`;
  } else if (node.kind === 'checkbox') {
    control = `<input type="checkbox"${named} value="on"${flag('required', 'required')}>${label}`;
  } else {
    const kind = said.type === undefined ? 'text' : plain(said.type);
    const rules = `${flag('required', 'required')}${length('minLength', 'minlength')}${length('maxLength', 'maxlength')}`;
    const pattern = said.pattern === undefined ? '' : ` pattern="${escapeAttr(plain(said.pattern))}"`;
    control = kind === 'textarea' ? `${label}<textarea${named}${placeholder}${rules}></textarea>` : `${label}<input${named} type="${escapeAttr(kind)}"${placeholder}${rules}${pattern}>`;
  }
  return `<label ${marks} data-field="${escapeAttr(name)}">${control}${says}</label>`;
}

/** What marks a node drawn at `place`. */
const markOf = (id: string, place: Place): string =>
  place.owner === null ? `data-node="${escapeAttr(id)}"` : `data-of="${escapeAttr(place.owner)}" data-path="${escapeAttr(place.prefix + id)}"`;

/** A child of a node: one given to a slot is drawn where its instance is, as the node it was. */
function drawChild(child: Given, props: Record<string, Json>, drawing: Drawing, place: Place): string {
  return child[GIVEN] ? drawNode(child, {}, drawing, child[GIVEN_PLACE] ?? OWN) : drawNode(child, props, drawing, place);
}

/**
 * An instance: what `resolve` makes of it, drawn as plain nodes. Its top
 * element says the instance (`data-instance` and `data-node` where it is
 * the tree's own); what is inside is marked by the instance and its path;
 * what was given to its slots is drawn as the nodes they were, where the
 * instance is. An instance of no component, or of one being drawn
 * already, is drawn as a sentence in a dashed box instead.
 */
function drawInstance(node: Node, drawing: Drawing, place: Place): string {
  const name = String(node.props.component ?? '');
  const component = drawing.library.components.get(name);
  const marks = markOf(node.id, place) + (place.owner === null ? ` data-instance="${escapeAttr(node.id)}"` : '');
  if (!component || drawing.within.includes(name) || drawing.within.length >= DEEPEST_INSTANCE) {
    const why = !component ? `There is no component called ${name}.` : `${name} is drawn inside itself.`;
    return `<div class="n${(drawing.next += 1)}" ${marks} data-missing="${escapeAttr(name)}" style="border: 1px dashed currentColor; padding: 4px; font: 12px system-ui">${escapeText(why)}</div>`;
  }
  const given = (child: Record<string, Json>): Record<string, Json> => Object.assign(asNode(child), { [GIVEN]: true as const, [GIVEN_PLACE]: place }) as unknown as Record<string, Json>;
  const drawn = resolve(node, drawing.library.components, given).root;
  if (!drawn) return '';
  const inner: Place = place.owner === null ? { owner: node.id, prefix: '' } : { owner: place.owner, prefix: `${place.prefix}${node.id}/` };
  drawing.within.push(name);
  const top = asNode(drawn);
  const html = drawResolvedTop(top, drawing, inner, marks);
  drawing.within.pop();
  return html;
}

/** The top node of what an instance comes to, marked as the instance, and what is in it marked as inside it. */
function drawResolvedTop(top: Node, drawing: Drawing, inner: Place, marks: string): string {
  // A component whose top node is an instance is that instance, drawn inside this one.
  if (top.kind === 'instance') return drawNode(top, {}, drawing, inner).replace(/^<([a-z0-9]+) /, `<$1 ${marks} `);
  return drawNode(top, {}, drawing, inner, `${marks} data-component="${escapeAttr(String(drawing.within.at(-1) ?? ''))}"`);
}

/** `root` drawn where its component's props are `props`. */
export function drawTree(root: Node, props: Record<string, Json>, library: Library): Drawn {
  const drawing: Drawing = { library, breakpoints: breakpointsOf(library.tokens), rules: [], next: 0, within: [] };
  const html = drawNode(root, props, drawing);
  return { html, css: drawing.rules.join('\n') };
}

/** `component` drawn with `props` (each of its props' defaults where they say nothing). */
export function drawComponent(component: Component, props: Record<string, Json>, library: Library): Drawn {
  const drawing: Drawing = { library, breakpoints: breakpointsOf(library.tokens), rules: [], next: 0, within: [component.name] };
  const html = drawNode(component.root, { ...variantProps(component, null), ...props }, drawing);
  return { html, css: drawing.rules.join('\n') };
}

/** What every page drawn here starts from, so that a tree is drawn as its style says and as the browser's defaults do not. */
export const RESET = `*, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }
ul, ol { list-style: none; }
:where(button, input, textarea) { font: inherit; color: inherit; background: none; border: 0; }
a { color: inherit; text-decoration: none; }
img { display: block; max-width: 100%; }
:where([data-field]) { display: flex; flex-direction: column; gap: 4px; }
:where([data-field]:has(> input[type="checkbox"])) { flex-direction: row; flex-wrap: wrap; align-items: center; gap: 6px; }
:where([data-field] > input:not([type="checkbox"]), [data-field] > select, [data-field] > textarea) { padding: 6px 8px; border: 1px solid var(--color-border, currentColor); border-radius: var(--radius-sm, 4px); background: var(--color-surface, Canvas); }
:where(button[type="submit"]) { align-self: flex-start; padding: 8px 14px; border-radius: var(--radius-md, 6px); background: var(--color-accent, CanvasText); color: var(--color-on-accent, Canvas); cursor: pointer; }
:where([data-says]) { flex-basis: 100%; color: var(--color-danger, #b91c1c); }
:where([data-says]:empty) { display: none; }`;

/** A whole page: the tokens, the reset, what is drawn, and the theme it is shown in (`null`: the system's). */
export function page(tokens: Tokens | null, drawn: Drawn, theme: 'light' | 'dark' | null, more = ''): string {
  const themed = theme ? ` data-theme="${theme}"` : '';
  const variables = tokens ? tokensCss(tokens) : '';
  return `<!doctype html>\n<html lang="en"${themed}>\n<head>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">\n<style>\n${RESET}\n${variables}${more}\n${drawn.css}\n</style>\n</head>\n<body>${drawn.html}</body>\n</html>\n`;
}

/** The variants a component is shown in: those it names, or one of its defaults where it names none. */
export const variantsOf = (component: Component): { name: string; props: Record<string, Json> }[] =>
  component.variants.length ? component.variants : [{ name: 'Default', props: {} }];

/** What a page of variants lays them out by, beside the tokens: none of it a token's, so that it stays as it is whatever they are. */
const SHEET = `body { padding: 16px; background: var(--color-surface, Canvas); color: var(--color-text, CanvasText); font: 12px/1.3 system-ui, sans-serif; }
.variants { display: flex; flex-wrap: wrap; gap: 20px 24px; align-items: flex-start; }
.variant { display: flex; flex-direction: column; gap: 8px; min-width: 0; max-width: 100%; }
.variant > figcaption { opacity: 0.7; }`;

/** Every variant of `component`, each under its name, as one page in `theme`. */
export function variantsPage(component: Component, library: Library, theme: 'light' | 'dark'): string {
  const drawing: Drawing = { library, breakpoints: breakpointsOf(library.tokens), rules: [], next: 0, within: [component.name] };
  const figures = variantsOf(component).map((variant) => {
    const drawn = drawNode(component.root, { ...variantProps(component, null), ...variant.props }, drawing);
    return `<figure class="variant" data-variant="${escapeAttr(variant.name)}"><figcaption>${escapeText(variant.name)}</figcaption><div>${drawn}</div></figure>`;
  });
  return page(library.tokens, { html: `<div class="variants">${figures.join('')}</div>`, css: drawing.rules.join('\n') }, theme, SHEET);
}

/** What a prop is said as beside its component: its name, type and default. */
export const propLine = (prop: Prop): string =>
  `${prop.name}: ${prop.type === 'choice' ? prop.of.join(' | ') : prop.type} = ${JSON.stringify(prop.default)}`;

/** What a screen's page is laid out by beside the tokens: as tall as its device, on its surface. */
const SCREEN_SHEET = `html, body { height: 100%; }
body { background: var(--color-surface, Canvas); color: var(--color-text, CanvasText); }`;

/** A screen's tree as the page it is, in `theme`: what a frame of the canvas, and Play, show. */
export const screenPage = (root: Node, library: Library, theme: 'light' | 'dark'): string => page(library.tokens, drawTree(root, {}, library), theme, SCREEN_SHEET);

/** What a main component's page is laid out by: as large as what it draws, which its frame on the canvas is made. */
const COMPONENT_SHEET = `body { display: inline-block; vertical-align: top; min-width: 40px; background: var(--color-surface, Canvas); color: var(--color-text, CanvasText); }`;

/** A main component as the page its frame on the canvas shows, with its props' defaults, in `theme`. */
export const componentPage = (component: Component, library: Library, theme: 'light' | 'dark'): string =>
  page(library.tokens, drawComponent(component, {}, library), theme, COMPONENT_SHEET);

/**
 * The element a node of a screen's own tree is drawn as in `doc`: an
 * instance by what it drew (`data-instance`), anything else by its
 * `data-node` outside what any instance drew, where a component's nodes
 * are called what they are called in it.
 */
export function nodeElement(doc: Document, id: string): Element | null {
  const quoted = (said: string) => said.replace(/["\\]/g, '\\$&');
  const at = id.indexOf('/');
  // Inside an instance: by the instance and the path below it.
  if (at > 0) return doc.querySelector(`[data-of="${quoted(id.slice(0, at))}"][data-path="${quoted(id.slice(at + 1))}"]`);
  return doc.querySelector(`[data-instance="${quoted(id)}"]`) ?? doc.querySelector(`[data-node="${quoted(id)}"]`);
}
