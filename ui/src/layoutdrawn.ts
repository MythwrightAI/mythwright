// The layout blocks of a page drawn (`layouts.ts` reads them), by the one
// renderer of what somebody wrote (`prosedrawn.ts`), so that columns, a
// section, cards, a button, a gallery, a component and a form are drawn the
// same in the factory (reading, and in the block editor) and on a project's
// site. A block's keys (`blockstyles.ts`) are drawn as custom properties
// each place's sheet reads. What each place draws its own way is the
// drawing's `own`: what a token's variable is called there, where a route leads from there, a picture, and a
// component or a form, which is drawn by the design's renderer from the
// tree made of it here (`embedOf`): the client's (`designrender.ts`) in the
// factory, the daemon's (`design::render`) on the site, held to each other
// by the cases of `designsitecases.json`.

import { keysRead, styleMarks } from './blockstyles.ts';
import type { StyleKey, StyleLibrary, Styled } from './blockstyles.ts';
import { fieldName, layoutOf } from './layouts.ts';
import type { Layout, LayoutLanguage } from './layouts.ts';

/** The variable a token of the page's project's library is in the factory: as `PageTokens` puts them on the page. */
export const tokenVariable = (path: string): string => `--page-${path.replace(/\./g, '-')}`;

/** What a block in `lang` wears of its keys where tokens are the variables `variable` names: `data-keys`, and its style. */
export function keysWorn(keys: readonly StyleKey[], variable: (path: string) => string): { 'data-keys'?: string; style?: Record<string, string> } {
  const marks = styleMarks(keys, variable);
  return marks.keys === '' ? {} : { 'data-keys': marks.keys, style: marks.style };
}

/** A node of a design's tree, as its file holds one (`design.md`, The tree of nodes). */
export type TreeNode = Record<string, unknown>;

/** What a component or a form block is drawn from: the tree the design's renderer draws. */
export interface Embed {
  /** Which it is: a component of the library, or a form. */
  is: 'component' | 'form';
  /** The tree drawn: an instance of the component, or the form with its fields. */
  node: TreeNode;
}

/** A value of a prop as a component takes it: `true` and `false` a flag, a number a number, anything else words. */
function propValue(said: string): unknown {
  if (said === 'true' || said === 'false') return said === 'true';
  return /^-?\d+(\.\d+)?$/.test(said) ? Number(said) : said;
}

/** The tree a component or a form block is drawn from; nothing for any other. */
export function embedOf(layout: Layout): Embed | null {
  if (layout.is === 'component') {
    const props = Object.fromEntries(layout.props.map(([key, value]) => [key, propValue(value)]));
    return { is: 'component', node: { id: 'component', kind: 'instance', props: { component: layout.name, ...(layout.variant ? { variant: layout.variant } : {}), props } } };
  }
  if (layout.is !== 'form') return null;
  const taken = new Set<string>();
  const fields = layout.fields.map((field) => {
    const first = fieldName(field.label);
    let name = first;
    for (let n = 2; taken.has(name); n += 1) name = `${first}-${n}`;
    taken.add(name);
    const props: Record<string, unknown> = { name, label: field.label, ...(field.required ? { required: true } : {}) };
    if (field.type === 'select') return { id: `field-${name}`, kind: 'select', props: { ...props, options: field.options } };
    if (field.type === 'checkbox') return { id: `field-${name}`, kind: 'checkbox', props };
    return { id: `field-${name}`, kind: 'input', props: { ...props, type: field.type } };
  });
  const said = Object.fromEntries((['table', 'url', 'sent'] as const).flatMap((key) => (layout[key] === null ? [] : [[key, layout[key]]])));
  const node: TreeNode = {
    id: 'form',
    kind: 'form',
    props: { name: layout.name, ...said },
    style: { display: 'flex', 'flex-direction': 'column', gap: 12 },
    children: [...fields, { id: 'send', kind: 'submit', props: { text: layout.submit ?? 'Send' } }],
  };
  return { is: 'form', node };
}

/** What a layout block draws through its place's maker. */
export interface LayoutDrawing<N> {
  el(tag: string, attrs: Record<string, unknown> | null, kids?: N[]): N;
  text(words: string): N;
  /** Text of blocks, drawn as any text is where the layout is drawn. */
  blocks(text: string): N;
  /** The custom property a token of the design library is where it is drawn (`--color-accent`). */
  variable(path: string): string;
  /** The design library the page's keys are held to where it is known here; nothing where it is not. */
  library?: StyleLibrary | null;
  /** A key of a block drawn as if it were not there, said in a sentence where the place says such things. */
  askew?(lang: string, key: StyleKey): void;
  /** What a link to a route of the site, or to an address, is marked with where it is drawn; nothing where it leads nowhere there. */
  route(to: string): Record<string, unknown> | null;
  /** A picture, as a figure of its own. */
  picture(picture: Extract<Layout, { is: 'gallery' }>['pictures'][number]): N;
  /** A component or a form, drawn by the design's renderer. */
  embed(embed: Embed): N;
  /** A block that cannot be read, as its code with what is wrong with it. */
  undrawn(lang: string, text: string, wrong: string): N;
}

/** A layout block as it is drawn; one that cannot be read as its code, with what is wrong with it. */
export function layoutDrawn<N>(lang: LayoutLanguage, text: string, d: LayoutDrawing<N>): N {
  const found = layoutOf(lang, text);
  if ('wrong' in found) return d.undrawn(lang, text, found.wrong);
  const layout = found.layout;
  // Its id, where it says one, is how the Design panel finds it drawn, in the factory and on the site (`chosenblock.ts`).
  const marked: Record<string, unknown> = { class: `laid laid-${lang}`, 'data-layout': lang, ...(layout.id === undefined ? {} : { 'data-block': layout.id }) };
  if ('keys' in layout) {
    const keys = d.library ? keysRead(lang as Styled, layout.keys, d.library) : layout.keys;
    for (const key of keys) if (key.wrong !== undefined) d.askew?.(lang, key);
    Object.assign(marked, keysWorn(keys, d.variable));
  }
  switch (layout.is) {
    case 'columns':
      return d.el('div', { ...marked, 'data-count': layout.columns.length }, layout.columns.map((column, at) => d.el('div', { class: 'laid-column', key: at }, [d.blocks(column)])));
    case 'cards':
      return d.el('div', marked, layout.cards.map((card, at) => d.el('div', { class: 'laid-card', key: at }, [d.blocks(card)])));
    case 'section': {
      const background = layout.keys.find((one) => one.key === 'background' && one.wrong === undefined)?.value;
      return d.el('section', { ...marked, 'data-background': background }, [d.el('div', { class: 'laid-section-inner' }, [d.blocks(layout.text)])]);
    }
    case 'button': {
      const leads = d.route(layout.to);
      const tone = { class: `laid-button-link tone-${layout.tone}`, 'data-to': layout.to };
      const button = leads ? d.el('a', { ...tone, ...leads }, [d.text(layout.text)]) : d.el('span', { ...tone, role: 'link', 'aria-disabled': 'true', title: `On the site this leads to ${layout.to}` }, [d.text(layout.text)]);
      return d.el('div', marked, [button]);
    }
    case 'gallery':
      return d.el('div', { ...marked, 'data-count': layout.pictures.length }, layout.pictures.map((picture) => d.picture({ ...picture, place: 'across' })));
    case 'component':
    case 'form':
      return d.el('div', { ...marked, ...(layout.is === 'component' ? { 'data-component': layout.name } : { 'data-form': layout.name }) }, [d.embed(embedOf(layout)!)]);
  }
}
