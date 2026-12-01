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

import type { Component, Node, Prop, Style } from './designtree.ts';
import { PROPERTIES, variantProps } from './designtree.ts';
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

/** How many components deep an instance is drawn inside another before it is drawn as a mark instead. */
export const DEEPEST_INSTANCE = 8;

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

/** A node's style, with what of `when` its props match laid over it, as declarations. */
export function declarations(style: Style): string[] {
  const said: string[] = [];
  for (const [property, value] of Object.entries(style)) {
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
  rules: string[];
  next: number;
  /** The components being drawn, outermost first: one that draws itself again is drawn as a mark. */
  within: string[];
}

/** A prop of `node` as it is drawn: the component's prop it binds, else its own. */
function propOf(node: Node, name: string, props: Record<string, Json>): string | null {
  const bound = node.binds[name];
  const value = bound !== undefined ? props[bound] : node.props[name];
  return value === undefined || value === null ? null : typeof value === 'string' ? value : JSON.stringify(value);
}

function drawNode(node: Node, props: Record<string, Json>, drawing: Drawing, filling: Node[] | null, extra: string[] = []): string {
  if (!matches(node.if, props)) return '';
  const own = `n${(drawing.next += 1)}`;
  const said = declarations(styleFor(node, props));
  // An instance's own style is laid over what its component's top node says: its rule is the stronger of the two.
  const selector = node.kind === 'instance' ? `.${own}.${own}` : `.${own}`;
  if (said.length) drawing.rules.push(`${selector} { ${said.join('; ')}; }`);
  const classes = [own, ...extra].join(' ');
  const marks = `class="${classes}" data-node="${escapeAttr(node.id)}"`;
  const attr = (name: string, as: string = name): string => {
    const value = propOf(node, name, props);
    return value === null ? '' : ` ${as}="${escapeAttr(value)}"`;
  };
  const inside = (nodes: Node[]): string => nodes.map((child) => drawNode(child, props, drawing, filling)).join('');
  switch (node.kind) {
    case 'text': {
      const tag = String(node.props.tag ?? 'span');
      return `<${tag} ${marks}${tag === 'a' ? attr('href') : ''}>${escapeText(propOf(node, 'text', props) ?? '')}</${tag}>`;
    }
    case 'image':
      // A picture with nowhere to come from yet is drawn as its box, not as a broken picture.
      return propOf(node, 'src', props) ? `<img ${marks}${attr('src')}${attr('alt')}>` : `<div ${marks} role="img"${attr('alt', 'aria-label')}></div>`;
    case 'slot':
      // What an instance was given is put in the first slot of what it draws; a slot given nothing draws what it holds.
      return `<div ${marks} data-slot="${escapeAttr(String(node.props.name ?? ''))}">${filling ? filling.map((child) => drawNode(child, props, drawing, null)).join('') : inside(node.children)}</div>`;
    case 'instance': {
      const name = String(node.props.component ?? '');
      const component = drawing.library.components.get(name);
      if (!component || drawing.within.includes(name) || drawing.within.length >= DEEPEST_INSTANCE) {
        const why = !component ? `There is no component called ${name}.` : `${name} is drawn inside itself.`;
        return `<div ${marks} data-missing="${escapeAttr(name)}" style="border: 1px dashed currentColor; padding: 4px; font: 12px system-ui">${escapeText(why)}</div>`;
      }
      const given = node.props.props;
      const theirs = { ...variantProps(component, null), ...(given && typeof given === 'object' && !Array.isArray(given) ? given : {}) };
      drawing.within.push(name);
      const drawn = drawNode(component.root, theirs, drawing, node.children.length ? node.children : null, [own]);
      drawing.within.pop();
      return drawn.replace(/^<([a-z0-9]+) /, `<$1 data-instance="${escapeAttr(node.id)}" `);
    }
    case 'frame': {
      const tag = String(node.props.tag ?? 'div');
      const attrs = `${attr('href')}${attr('label', 'aria-label')}${attr('placeholder')}${attr('type')}`;
      if (tag === 'input') return `<input ${marks}${attrs}>`;
      return `<${tag} ${marks}${attrs}>${tag === 'textarea' ? '' : inside(node.children)}</${tag}>`;
    }
  }
}

/** `root` drawn where its component's props are `props`. */
export function drawTree(root: Node, props: Record<string, Json>, library: Library): Drawn {
  const drawing: Drawing = { library, rules: [], next: 0, within: [] };
  const html = drawNode(root, props, drawing, null);
  return { html, css: drawing.rules.join('\n') };
}

/** `component` drawn with `props` (each of its props' defaults where they say nothing). */
export function drawComponent(component: Component, props: Record<string, Json>, library: Library): Drawn {
  const drawing: Drawing = { library, rules: [], next: 0, within: [component.name] };
  const html = drawNode(component.root, { ...variantProps(component, null), ...props }, drawing, null);
  return { html, css: drawing.rules.join('\n') };
}

/** What every page drawn here starts from, so that a tree is drawn as its style says and as the browser's defaults do not. */
export const RESET = `*, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }
ul, ol { list-style: none; }
button, input, textarea { font: inherit; color: inherit; background: none; border: 0; }
a { color: inherit; text-decoration: none; }
img { display: block; max-width: 100%; }`;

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
  const drawing: Drawing = { library, rules: [], next: 0, within: [component.name] };
  const figures = variantsOf(component).map((variant) => {
    const drawn = drawNode(component.root, { ...variantProps(component, null), ...variant.props }, drawing, null);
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

/**
 * The element a node of a screen's own tree is drawn as in `doc`: an
 * instance by what it drew (`data-instance`), anything else by its
 * `data-node` outside what any instance drew, where a component's nodes
 * are called what they are called in it.
 */
export function nodeElement(doc: Document, id: string): Element | null {
  const escaped = id.replace(/["\\]/g, '\\$&');
  return doc.querySelector(`[data-instance="${escaped}"]`) ?? [...doc.querySelectorAll(`[data-node="${escaped}"]`)].find((one) => !one.closest('[data-instance]')) ?? null;
}
