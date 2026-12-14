// A topic's page settings, as plain values (`kernel::topics::page`, case
// for case: `pagesettingcases.json`): how its page is drawn where a
// project's site shows it, kept with the topic as fields of its row and
// chosen in its drawer's Page tab (`views/topicpagetab.tsx`).
//
//   page_template      a component of the design library with a slot
//   page_width         a dimension token of the library (`width.wide`), or `full`
//   page_hero          band | title | none: how its cover is shown
//   page_backgrounds   header=color.surface-raised; footer=color.accent
//   page_web           true | false: drawn as a web page in the factory (card 1221's Web page switch)
//   page_scheme        scheme.dark: a colour scheme of the library (card 1221's This page)
//   page_typeface      font.family.serif: a typeface, a font family token of the library
//   page_text          text.large: a text size of the library (a typography or a dimension)
//
// Nothing said is the template's own. What a name names is the design
// library's; the site says what names nothing there.

/** The fields of a topic's page settings. */
export const TEMPLATE = 'page_template';
export const WIDTH = 'page_width';
export const HERO = 'page_hero';
export const BACKGROUNDS = 'page_backgrounds';
/** Whether the page is drawn as a web page where it is read in the factory, a flag (`kernel::topics::page::WEB`). */
export const WEB = 'page_web';
/** Its colour scheme, typeface and text size, each a token of the library (`kernel::topics::page::SCHEME`, …). */
export const SCHEME = 'page_scheme';
export const TYPEFACE = 'page_typeface';
export const TEXT = 'page_text';

/** The width that is the page's whole width. */
export const FULL = 'full';
/** How a cover is shown, and what each is called. */
export const HEROES = ['band', 'title', 'none'] as const;
export type Hero = (typeof HEROES)[number];
export const HERO_NAMES: Record<Hero, string> = { band: 'A band over the words', title: 'The title over it', none: 'None' };
export const MOST_BACKGROUNDS = 24;
const LONGEST = 120;

const isName = (name: string): boolean => name.length <= LONGEST && /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(name);

/** Each part of a template and the colour token it is given, in the order written; or what is wrong with them. */
export function backgroundsOf(said: string): [string, string][] | { wrong: string } {
  const pairs: [string, string][] = [];
  for (const part of said.split(';').map((one) => one.trim()).filter(Boolean)) {
    const at = part.indexOf('=');
    if (at < 0) return { wrong: `\`${part}\` is no part's colour: write each as <part>=<colour token>, \`header=color.surface-raised\`, apart by \`;\`.` };
    const [node, token] = [part.slice(0, at).trim(), part.slice(at + 1).trim()];
    if (!isName(node) || !isName(token)) return { wrong: `\`${part}\` is no part's colour: a part and a token are named by letters, digits, \`.\`, \`-\` and \`_\`.` };
    if (pairs.some(([one]) => one === node)) return { wrong: `\`${node}\` is given two colours: a part has one.` };
    pairs.push([node, token]);
  }
  return pairs.length > MOST_BACKGROUNDS ? { wrong: `A page colours ${MOST_BACKGROUNDS} parts at most.` } : pairs;
}

/** The backgrounds as the field keeps them. */
export const backgroundsWritten = (pairs: readonly (readonly [string, string])[]): string => pairs.map(([node, token]) => `${node}=${token}`).join('; ');

/** What is wrong with what a field of a page's settings says, or nothing. */
export function settingWrong(field: string, said: string): string | null {
  const value = said.trim();
  if (value === '') return null;
  if (field === TEMPLATE && !isName(value)) return `\`${value}\` is no template: a page is drawn in a component of the design library, named by small letters, digits and \`-\`.`;
  if (field === WIDTH && value !== FULL && !isName(value)) return `\`${value}\` is no width: say a dimension token of the design library, \`width.wide\`, or \`${FULL}\`.`;
  if (field === HERO && !(HEROES as readonly string[]).includes(value)) return `\`${value}\` is no way to show a cover: it is \`band\`, \`title\` or \`none\`.`;
  if (field === BACKGROUNDS) {
    const read = backgroundsOf(value);
    return 'wrong' in read ? read.wrong : null;
  }
  if (field === SCHEME && !isName(value)) return `\`${value}\` is no colour scheme: say a scheme of the design library, \`scheme.dark\`.`;
  if (field === TYPEFACE && !isName(value)) return `\`${value}\` is no typeface: say a font family token of the design library, \`font.family.serif\`.`;
  if (field === TEXT && !isName(value)) return `\`${value}\` is no text size: say a text size of the design library, \`text.large\`.`;
  return null;
}

/** A topic's page settings, each nothing where it says nothing or says what does not read. */
export interface PageSettings {
  template: string | null;
  width: string | null;
  hero: Hero | null;
  backgrounds: [string, string][];
  /** Drawn as a web page in the factory (its Web page switch); a site draws it so whatever it says. */
  web: boolean;
  /** Its colour scheme, typeface and text size, each a token of the library, drawn here and on its site alike. */
  scheme: string | null;
  typeface: string | null;
  text: string | null;
}

/** The settings a topic's row holds. */
export function settingsOf(data: Record<string, unknown>): PageSettings {
  const said = (field: string): string | null => {
    const value = typeof data[field] === 'string' ? (data[field] as string).trim() : '';
    return value !== '' && settingWrong(field, value) === null ? value : null;
  };
  const backgrounds = said(BACKGROUNDS);
  const read = backgrounds === null ? [] : backgroundsOf(backgrounds);
  return { template: said(TEMPLATE), width: said(WIDTH), hero: said(HERO) as Hero | null, backgrounds: 'wrong' in read ? [] : read, web: data[WEB] === true, scheme: said(SCHEME), typeface: said(TYPEFACE), text: said(TEXT) };
}

/** What a page's settings offer of its project's design library: the templates, the widths, the colours, a template's parts. */
export interface Offers {
  /** The components with a slot, each its name and title. */
  templates: { name: string; title: string }[];
  /** The dimension tokens under `width`, each its path and value. */
  widths: { path: string; value: string }[];
  /** The colour tokens, by their paths. */
  colours: string[];
  /** The colour schemes: each group under `scheme` of colour tokens saying a background and a text, by its path (`scheme.dark`). */
  schemes: string[];
  /** The typefaces: the font family tokens, by their paths. */
  typefaces: string[];
  /** The text sizes: the typography tokens under `text`, by their paths. */
  texts: string[];
}

/** What the library's tokens offer a page's settings. */
export function offersOf(tokens: { tokens: ReadonlyMap<string, { path: string; type: string; value: unknown }> } | null, templates: { name: string; title: string }[]): Offers {
  const all = [...(tokens?.tokens.values() ?? [])];
  return {
    templates,
    widths: all.filter((token) => token.type === 'dimension' && token.path.startsWith('width.')).map((token) => ({ path: token.path, value: String(token.value) })),
    colours: all.filter((token) => token.type === 'color').map((token) => token.path),
    schemes: [...new Set(all.filter((token) => token.type === 'color' && token.path.startsWith('scheme.') && token.path.endsWith('.background')).map((token) => token.path.slice(0, -'.background'.length)))].filter((group) => tokens?.tokens.get(`${group}.text`)?.type === 'color'),
    typefaces: all.filter((token) => token.type === 'fontFamily').map((token) => token.path),
    texts: all.filter((token) => token.type === 'typography' && token.path.startsWith('text.')).map((token) => token.path),
  };
}

/** The parts of a template a page colours: its top and each frame directly in it, by id, with the name it is called. */
export function partsOf(root: { id: string; kind: string; name?: string; children?: readonly { id: string; kind: string; name?: string }[] }): { id: string; name: string }[] {
  const frames = (root.children ?? []).filter((child) => child.kind === 'frame');
  return [root, ...frames].map((node) => ({ id: node.id, name: node.name || node.id }));
}
