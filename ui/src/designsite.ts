// A project's site (`design/site.json`), as the daemon has it
// (`design::site`), sentence for sentence (`designsitecases.json`): its
// pages (a route, the screen it draws, its title, description, social
// picture and what it draws of a table; or the topic or the wiki of the
// factory's it draws, in a template: `design::topical`), its navigation
// and the screen drawn where no page is; and which page an address is.

import type { Data } from './designbound.ts';
import { dataOf } from './designbound.ts';
import { isAddress } from './designforms.ts';
import { isLink } from './designprototype.ts';
import type { Json } from './designvalues.ts';
import { isMapping, isName, kindOf, listed, shown, sortedKeys } from './designvalues.ts';

export const SITE_FILE = 'design/site.json';
export const SAID = ['title', 'lang', 'url', 'pages', 'nav', 'notFound'];
export const PAGE_SAID = ['route', 'screen', 'page', 'wiki', 'template', 'title', 'description', 'image', 'data'];
/** What a page of a site said for the page of the factory it draws before topics were called pages: read as `page` (`design::site::WAS_PAGE`). */
const WAS_PAGE = 'topic';
export const MOST_PAGES = 500;
export const MOST_LINKS = 50;
export const LONGEST_ROUTE = 200;

export interface SitePage {
  route: string;
  /** The screen it draws: none (empty) where it draws a topic or a wiki. */
  screen: string;
  /** The page of the factory it draws, by its id (`page` in the file). */
  topic?: string;
  /** The wiki it draws: the page at the route, and every page under it at its own address below. */
  wiki?: string;
  /** The component a topic or a wiki is drawn in, its words in the component's slot. */
  template?: string;
  title?: string;
  description?: string;
  image?: string;
  data?: Data;
}

export interface Link {
  label: string;
  to: string;
}

export interface Site {
  title?: string;
  lang: string;
  url?: string;
  pages: SitePage[];
  nav: Link[];
  notFound?: string;
}

class Refused extends Error {}
const refuse = (sentence: string): never => {
  throw new Refused(sentence);
};

const isScreenName = (name: string): boolean => name.length <= 64 && /^[a-z][a-z0-9-]*$/.test(name);
const isPart = (part: string): boolean => part !== '' && part !== '.' && part !== '..' && /^[A-Za-z0-9._~-]+$/.test(part);

/** Whether `id` is a topic's: `@-topics-` and its number. */
/**
 * Whether a route names a page: of a wiki (`@-topics-12`), or of a project's library (card 735: `shop-docs`, a folder
 * or a document of it, `shop-docs:guides:install`), as the daemon reads one (`design::site::is_topic`).
 */
export const isTopic = (id: string): boolean => {
  if (id.startsWith('@-topics-')) return /^@-topics-[0-9]{1,18}$/.test(id);
  const [library = '', ...parts] = id.split(':');
  return id.length <= 512 && /^[a-z0-9_][a-z0-9_-]*-[a-z0-9_-]+$/.test(library) && parts.every((part) => part !== '' && part !== '.' && part !== '..' && !/[/\\]/.test(part));
};

/** Each component, by its name and its tree, and whether it has a slot: what a page's `template` is checked against. */
export type Slotted = [string, boolean][];

/** The name of a route's param, where it has one. */
export const paramOf = (route: string): string | null => route.split('/').find((part) => part.startsWith(':'))?.slice(1) ?? null;

/** Why `route` is no route, where it is not one. */
export function routeWrong(route: string): string | null {
  const form = 'a route is `/`, or parts after `/` of letters, digits, `-`, `_`, `.` and `~`, or `:` and the name of a param, like `/blog/:slug`';
  if (route === '/') return null;
  if (!route.startsWith('/') || route.endsWith('/') || route.length > LONGEST_ROUTE) return `\`${route}\` is no route: ${form}.`;
  const params: string[] = [];
  for (const part of route.slice(1).split('/')) {
    if (part.startsWith(':')) {
      const param = part.slice(1);
      if (!isName(param)) return `\`${route}\` has the param \`:${param}\`, which is no param's name: a param is \`:\` and letters, digits, \`-\` and \`_\`.`;
      if (params.includes(param)) return `\`${route}\` says the param \`${param}\` twice: a param is one part of a route.`;
      params.push(param);
    } else if (!isPart(part)) return `\`${route}\` is no route: ${form}.`;
  }
  return params.length > 1 ? `\`${route}\` has ${params.length} params: a page draws one record, picked by one param.` : null;
}

const shape = (route: string): string =>
  route
    .split('/')
    .map((part) => (part.startsWith(':') ? ':' : part))
    .join('/');

function textOf(who: string, map: Record<string, Json>, key: string): string | undefined {
  const said = map[key];
  if (said === undefined) return undefined;
  if (typeof said !== 'string') refuse(`${who}'s \`${key}\` is text.`);
  return said as string;
}

/** The site `text` holds, each page's screen one of `screens` and its template one of `components` where they are known, or why it cannot be read. */
export function readSite(text: string, screens: string[] | null, components: Slotted | null = null): Site | { wrong: string } {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch (error) {
    return { wrong: `The site is not JSON: ${(error as Error).message}.` };
  }
  return checkedSite(value, screens, components);
}

/** The site `value` is, checked, or the first reason it is not one. */
export function checkedSite(value: unknown, screens: string[] | null, components: Slotted | null = null): Site | { wrong: string } {
  try {
    return siteOf(value, screens, components);
  } catch (error) {
    if (error instanceof Refused) return { wrong: error.message };
    throw error;
  }
}

/** The topic or wiki a page says, where it says one: its id, checked. */
function topicOf(who: string, page: Record<string, Json>, key: 'page' | 'wiki'): string | undefined {
  const said = page[key];
  if (said === undefined) return undefined;
  if (typeof said === 'string' && isTopic(said)) return said;
  if (key === 'page') return refuse(`${who} draws the page \`${shown(said)}\`, which is no page's id: a page of the factory is named by its id, like \`@-topics-12\`, or a library's document like \`shop-docs:guides:install\`.`);
  return refuse(`${who} draws the wiki \`${shown(said)}\`, which is no page's id: a wiki is named by the id of its top page, like \`@-topics-12\`, or a library's like \`shop-docs\`.`);
}

/** The template a page says, checked against the components where they are known. */
function templateOf(who: string, said: Json, components: Slotted | null): string {
  const name = shown(said);
  if (typeof said !== 'string' || !isScreenName(name)) refuse(`${who} is drawn in \`${name}\`, which is no component's name.`);
  const found = components?.find(([one]) => one === name);
  if (components && !found) refuse(`${who} is drawn in \`${name}\`, which is no component of the project.`);
  if (found && !found[1]) refuse(`${who} is drawn in \`${name}\`, which has no slot for the page's words: give the component a slot, or choose another.`);
  return name;
}

function siteOf(value: unknown, screens: string[] | null, components: Slotted | null): Site {
  if (!isMapping(value)) refuse('The site is a mapping with its `pages`, and its `title`, `lang`, `url`, `nav` and `notFound`, and this is not one.');
  const map = value as Record<string, Json>;
  const other = sortedKeys(map).find((key) => !SAID.includes(key));
  if (other !== undefined) refuse(`The site says \`${other}\`, which a site does not: it says ${listed(SAID, 'and')}.`);
  const screen = (who: string, said: Json | undefined): string => {
    const name = said === undefined ? 'null' : shown(said);
    if (typeof said !== 'string' || !isScreenName(name)) refuse(`${who} draws \`${name}\`, which is no screen's name.`);
    if (screens && !screens.includes(name)) refuse(`${who} draws \`${name}\`, which is no screen of the project.`);
    return name;
  };
  const title = textOf('The site', map, 'title');
  const lang = textOf('The site', map, 'lang') ?? 'en';
  const url = textOf('The site', map, 'url');
  if (lang === '' || lang.length > 35 || !/^[A-Za-z0-9-]+$/.test(lang)) refuse(`The site's \`lang\` is \`${lang}\`, which is no language: write its tag, like \`en\` or \`pt-BR\`.`);
  if (url !== undefined && (!isAddress(url) || url.endsWith('/'))) refuse(`The site's \`url\` is \`${url}\`: it is the \`https://\` address it is published at, with no \`/\` at its end.`);
  const site: Site = { ...(title !== undefined ? { title } : {}), lang, ...(url !== undefined ? { url } : {}), pages: [], nav: [] };
  if (map.pages !== undefined && !Array.isArray(map.pages)) refuse('The site\'s `pages` is a list, each with its `route` and `screen`.');
  const pages = (map.pages ?? []) as Json[];
  if (pages.length > MOST_PAGES) refuse(`The site has more than ${MOST_PAGES} pages.`);
  pages.forEach((one, at) => {
    const n = at + 1;
    if (!isMapping(one)) refuse(`Page ${n} of the site is ${kindOf(one)}, and a page is a mapping with its \`route\` and \`screen\`.`);
    const written = one as Record<string, Json>;
    // A page of before topics were called pages says `topic`, which is read as `page`.
    const { [WAS_PAGE]: older, ...rest } = written;
    const page: Record<string, Json> = written.page === undefined && older !== undefined ? { ...rest, page: older } : written;
    if (typeof page.route !== 'string') refuse(`Page ${n} of the site has no \`route\`: say its address, like \`/pricing\`.`);
    const route = page.route as string;
    const who = `The page \`${route}\``;
    const why = routeWrong(route);
    if (why !== null) refuse(why);
    const extra = sortedKeys(page).find((key) => !PAGE_SAID.includes(key));
    if (extra !== undefined) refuse(`${who} says \`${extra}\`, which a page does not: it says ${listed(PAGE_SAID, 'and')}.`);
    const was = site.pages.find((one) => shape(one.route) === shape(route));
    if (was) refuse(was.route === route ? `Two pages are \`${route}\`: a route is one page's.` : `\`${was.route}\` and \`${route}\` are one route: a route is one page's.`);
    const said = (['screen', 'page', 'wiki'] as const).filter((key) => page[key] !== undefined);
    if (said.length > 1) refuse(`${who} says \`${said[0]}\` and \`${said[1]}\`: a page draws one screen, one page of the factory or one wiki.`);
    const topic = topicOf(who, page, 'page');
    const wiki = topicOf(who, page, 'wiki');
    const words = topic !== undefined ? 'page' : wiki !== undefined ? 'wiki' : null;
    const drawn = words ? '' : screen(who, page.screen ?? null);
    let template: string | undefined;
    if (page.template !== undefined) {
      if (!words) refuse(`${who} draws the screen \`${drawn}\`, which is drawn as it is: a \`template\` is for a page that draws a page of the factory or a wiki.`);
      template = templateOf(who, page.template, components);
    }
    if (words && page.data !== undefined) refuse(`${who} draws a ${words}, which draws no record of a table: it says no \`data\`.`);
    if (words && paramOf(route) !== null) refuse(`${who} draws a ${words}, which is no record's page: its route has no param.`);
    let data: Data | undefined;
    if (page.data !== undefined) {
      const read = dataOf(who, 'data', page.data, true);
      if ('wrong' in read) refuse(read.wrong);
      data = read as Data;
    }
    const param = paramOf(route);
    const by = data?.by ?? null;
    if (param !== null && by === null) refuse(`${who} has the param \`${param}\`, and draws no record by it: say the table in \`data\`, and the field \`by\` that the param is.`);
    if (param === null && by !== null) refuse(`${who} picks its record by \`${by}\`, and its route has no param to pick it by: write one, like \`${route}/:${by}\`.`);
    const [title, description, image] = (['title', 'description', 'image'] as const).map((key) => textOf(who, page, key));
    site.pages.push({ route, screen: drawn, ...(topic !== undefined ? { topic } : {}), ...(wiki !== undefined ? { wiki } : {}), ...(template !== undefined ? { template } : {}), ...(title !== undefined ? { title } : {}), ...(description !== undefined ? { description } : {}), ...(image !== undefined ? { image } : {}), ...(data ? { data } : {}) });
  });
  if (map.nav !== undefined) {
    if (!Array.isArray(map.nav) || map.nav.length > MOST_LINKS) refuse(`The site's \`nav\` is a list of at most ${MOST_LINKS} links, each its \`label\` and where it goes \`to\`.`);
    (map.nav as Json[]).forEach((one, at) => {
      const fine = isMapping(one) && Object.keys(one).length === 2 && typeof one.label === 'string' && one.label.trim() !== '' && typeof one.to === 'string';
      if (!fine) refuse(`Link ${at + 1} of the site's \`nav\` is a mapping of its \`label\` and where it goes \`to\`, and nothing else.`);
      const link = one as { label: string; to: string };
      const routed = site.pages.some((page) => page.route === link.to && paramOf(page.route) === null);
      if (!routed && !isLink(link.to)) refuse(`The link \`${link.label}\` goes to \`${link.to}\`, which is no page of the site: it goes to a route with no param, or an \`https://\` address.`);
      site.nav.push({ label: link.label, to: link.to });
    });
  }
  if (map.notFound !== undefined) site.notFound = screen("The site's `notFound`", map.notFound);
  return site;
}

/** The page of `pages` the address `path` is, and its param's value where its route has one: fixed routes first, then a wiki the address is under, its param what is under it (`intro/setup`). */
export function matched(pages: SitePage[], path: string): { page: SitePage; param: string | null } | null {
  const trimmed = path.replace(/\/+$/, '');
  const parts = trimmed === '' ? [] : trimmed.slice(1).split('/');
  if (!path.startsWith('/') || parts.some((part) => part === '')) return null;
  const fits = (page: SitePage): { param: string | null } | null => {
    const route = page.route === '/' ? [] : page.route.slice(1).split('/');
    if (route.length !== parts.length) return null;
    let param: string | null = null;
    for (let at = 0; at < route.length; at += 1) {
      const want = route[at]!;
      if (want.startsWith(':')) {
        try {
          param = decodeURIComponent(parts[at]!);
        } catch {
          param = parts[at]!;
        }
      } else if (want !== parts[at]) return null;
    }
    return { param };
  };
  for (const page of [...pages.filter((one) => paramOf(one.route) === null), ...pages.filter((one) => paramOf(one.route) !== null)]) {
    const fit = fits(page);
    if (fit) return { page, param: fit.param };
  }
  const unwritten = (part: string) => {
    try {
      return decodeURIComponent(part);
    } catch {
      return part;
    }
  };
  for (const page of pages.filter((one) => one.wiki !== undefined)) {
    const route = page.route === '/' ? [] : page.route.slice(1).split('/');
    if (parts.length > route.length && route.every((want, at) => want === parts[at])) return { page, param: parts.slice(route.length).map(unwritten).join('/') };
  }
  return null;
}

/** The site as it is written: what the Site panel saves. */
export function siteText(site: Site): string {
  const data = (one: Data): Record<string, Json> => ({
    table: one.table,
    ...(Object.keys(one.filter).length ? { filter: one.filter } : {}),
    ...(one.sort ? { sort: `${one.sort[1] ? '-' : ''}${one.sort[0]}` } : {}),
    ...(one.limit !== null ? { limit: one.limit } : {}),
    ...(one.by !== null ? { by: one.by } : {}),
  });
  const pages = site.pages.map((page) => ({ route: page.route, ...(page.screen ? { screen: page.screen } : {}), ...(page.topic !== undefined ? { page: page.topic } : {}), ...(page.wiki !== undefined ? { wiki: page.wiki } : {}), ...(page.template !== undefined ? { template: page.template } : {}), ...(page.title !== undefined ? { title: page.title } : {}), ...(page.description !== undefined ? { description: page.description } : {}), ...(page.image !== undefined ? { image: page.image } : {}), ...(page.data ? { data: data(page.data) } : {}) }));
  const out = { ...(site.title !== undefined ? { title: site.title } : {}), lang: site.lang, ...(site.url !== undefined ? { url: site.url } : {}), pages, ...(site.nav.length ? { nav: site.nav } : {}), ...(site.notFound !== undefined ? { notFound: site.notFound } : {}) };
  return `${JSON.stringify(out, null, 2)}\n`;
}
