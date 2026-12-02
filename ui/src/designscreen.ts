// A screen of a project's design (`design/screens/<name>.json`) and where
// its screens are laid out (`design/canvas.json`), read and checked as the
// daemon does (`design::screen`, `design::canvas`), sentence for sentence
// and case for case (`designcases.json`).

import type { Tokens } from './designtokens.ts';
import type { Node } from './designtree.ts';
import { checkedTree, isComponentName } from './designtree.ts';
import type { Json } from './designvalues.ts';
import { isMapping, isName, kindOf, listed, shown, sortedKeys } from './designvalues.ts';

export const SCREEN_SAID = ['name', 'title', 'notes', 'device', 'root'];

/** The devices a screen may be drawn at by name, each its width and height. */
export const DEVICES: Record<string, { width: number; height: number }> = {
  phone: { width: 390, height: 844 },
  tablet: { width: 834, height: 1194 },
  desktop: { width: 1440, height: 900 },
};
export const SMALLEST = 120;
export const LARGEST = 4000;

export interface Device {
  preset?: string;
  width: number;
  height: number;
}

export interface Screen {
  name: string;
  title?: string;
  notes?: string;
  device: Device;
  root: Node;
}

class Refused extends Error {}
const refuse = (sentence: string): never => {
  throw new Refused(sentence);
};
function caught<T>(work: () => T): T | { wrong: string } {
  try {
    return work();
  } catch (error) {
    if (error instanceof Refused) return { wrong: error.message };
    throw error;
  }
}

const DEVICE_SAID = '`phone`, `tablet`, `desktop`, or its `width` and `height`';

function deviceOf(said: Json | undefined): Device {
  if (said === undefined) return refuse(`The screen has no \`device\`: say ${DEVICE_SAID}.`);
  if (typeof said === 'string') {
    const preset = DEVICES[said];
    if (!Object.hasOwn(DEVICES, said) || !preset) return refuse(`The screen's device is \`${said}\`, which is none here: it is ${DEVICE_SAID}.`);
    return { preset: said, ...preset };
  }
  const size = (key: string): number | null => {
    const value = isMapping(said) ? said[key] : undefined;
    return typeof value === 'number' && Number.isInteger(value) && value >= SMALLEST && value <= LARGEST ? value : null;
  };
  const [width, height] = [size('width'), size('height')];
  if (!isMapping(said) || Object.keys(said).length !== 2 || width === null || height === null)
    return refuse(`The screen's device is no device: a device of its own is its \`width\` and \`height\`, and nothing else, whole pixels from ${SMALLEST} to ${LARGEST}.`);
  return { width, height };
}

/** The screen `text` holds, kept as `name`, or why it cannot be read. */
export function readScreen(name: string, text: string, tokens: Tokens | null): Screen | { wrong: string } {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch (error) {
    return { wrong: `The screen \`${name}\` is not JSON: ${(error as Error).message}.` };
  }
  return checkedScreen(name, value, tokens);
}

/** The screen `value` is, kept under `name`, checked against `tokens` where they are known. */
export const checkedScreen = (name: string, value: unknown, tokens: Tokens | null): Screen | { wrong: string } =>
  caught(() => {
    if (!isMapping(value)) refuse('A screen is a mapping with its `name`, its `device` and its `root`, and this is not one.');
    const map = value as Record<string, Json>;
    const other = sortedKeys(map).find((key) => !SCREEN_SAID.includes(key));
    if (other !== undefined) refuse(`The screen says \`${other}\`, which a screen does not: it says ${listed(SCREEN_SAID, 'and')}.`);
    const called = map.name === undefined ? '' : shown(map.name);
    if (!isComponentName(called)) refuse(`\`${called}\` is no screen's name: a name is small letters, digits and \`-\`, beginning with a letter.`);
    if (called !== name) refuse(`The screen is called \`${called}\` and is kept as \`${name}\`: its name is its file's.`);
    for (const key of ['title', 'notes']) if (map[key] !== undefined && typeof map[key] !== 'string') refuse(`The screen's \`${key}\` is text.`);
    const device = deviceOf(map.device);
    if (map.root === undefined) refuse('The screen has no `root`: the node it is drawn from.');
    const root = checkedTree(map.root, { props: [], tokens });
    if ('wrong' in root) refuse(root.wrong);
    return {
      name: called,
      ...(typeof map.title === 'string' ? { title: map.title } : {}),
      ...(typeof map.notes === 'string' ? { notes: map.notes } : {}),
      device,
      root: root as Node,
    };
  });

// ---- The canvas ----------------------------------------------------------------

export const MOST_PAGES = 100;
export const MOST_FRAMES = 500;
export const FARTHEST = 100_000;
export const LONGEST_PAGE_NAME = 60;

export interface Frame {
  /**
   * What the frame is known by on its page: a screen's name, or a main component's as
   * `component:<name>` (`frameKey`), which no screen's name can be, since a name holds no `:`.
   */
  screen: string;
  x: number;
  y: number;
}

/** The key a screen's frame at the breakpoint `at` is known by: another frame of the same screen (`home@tablet`). */
export const breakpointKey = (screen: string, at: string): string => `${screen}@${at}`;
/** The file a frame's key shows: a screen's name or `component:<name>`, without the breakpoint it is drawn at. */
export const fileKeyOf = (key: string): string => key.split('@')[0]!;
/** The breakpoint a frame's key is drawn at, where it says one. */
export const breakpointOfKey = (key: string): string | null => (key.includes('@') ? key.slice(key.indexOf('@') + 1) : null);

/** The key a frame showing the component `name` is known by. */
export const componentKey = (name: string): string => `component:${name}`;
/** The component a frame's key shows, where it shows one. */
export const componentOfKey = (key: string): string | null => (key.startsWith('component:') ? key.slice('component:'.length) : null);

/** A flow of a prototype: a named starting point, a screen framed on its page that Play begins at. */
export interface Flow {
  name: string;
  start: string;
  description?: string;
}

export const MOST_FLOWS = 50;

export interface Page {
  id: string;
  name: string;
  frames: Frame[];
  /** Its flows, where it has any. */
  flows?: Flow[];
}

/** The canvas `text` holds, each frame's screen one of `screens` (and its component one of `components`) where they are known, or why it cannot be read. */
export function readCanvas(text: string, screens: string[] | null, components: string[] | null = null): Page[] | { wrong: string } {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch (error) {
    return { wrong: `The canvas is not JSON: ${(error as Error).message}.` };
  }
  return checkedCanvas(value, screens, components);
}

/** The pages `value` holds, checked, or the first reason it cannot be. */
export const checkedCanvas = (value: unknown, screens: string[] | null, components: string[] | null = null): Page[] | { wrong: string } =>
  caught(() => {
    const wrong = 'The canvas is a mapping with its `pages`, a list, and this is not one.';
    if (!isMapping(value)) refuse(wrong);
    const map = value as Record<string, Json>;
    const other = sortedKeys(map).find((key) => key !== 'pages');
    if (other !== undefined) refuse(`The canvas says \`${other}\`, which a canvas does not: it says \`pages\`.`);
    if (!Array.isArray(map.pages)) refuse(wrong);
    const list = map.pages as Json[];
    if (list.length > MOST_PAGES) refuse(`The canvas has more than ${MOST_PAGES} pages.`);
    const pages: Page[] = [];
    list.forEach((one, at) => {
      const n = at + 1;
      if (!isMapping(one)) refuse(`Page ${n} of the canvas is ${kindOf(one)}, and a page is a mapping with its \`id\`, \`name\` and \`frames\`.`);
      const page = one as Record<string, Json>;
      const id = page.id;
      if (typeof id !== 'string' || !isName(id)) refuse(`Page ${n} of the canvas has no \`id\` of letters, digits, \`-\` and \`_\`.`);
      if (pages.some((was) => was.id === id)) refuse(`Two pages of the canvas are \`${id}\`.`);
      const extra = sortedKeys(page).find((key) => !['id', 'name', 'frames', 'flows'].includes(key));
      if (extra !== undefined) refuse(`The page \`${id}\` says \`${extra}\`, which a page does not: it says \`id\`, \`name\`, \`frames\` and \`flows\`.`);
      const name = typeof page.name === 'string' ? page.name.trim() : '';
      // eslint-disable-next-line no-control-regex
      if (name === '' || [...name].length > LONGEST_PAGE_NAME || /[\u0000-\u001f\u007f-\u009f]/.test(name))
        refuse(`The page \`${id}\` has no \`name\`: say what it is called, in ${LONGEST_PAGE_NAME} letters at most.`);
      if (page.frames !== undefined && !Array.isArray(page.frames)) refuse(`The page \`${id}\`'s \`frames\` is a list, each a screen and where it is.`);
      const frames = framesOf(id as string, (page.frames ?? []) as Json[], screens, components);
      const flows = flowsOf(id as string, page.flows, frames);
      pages.push({ id: id as string, name, frames, ...(flows.length ? { flows } : {}) });
    });
    return pages;
  });

function framesOf(id: string, list: Json[], screens: string[] | null, components: string[] | null): Frame[] {
  if (list.length > MOST_FRAMES) refuse(`The page \`${id}\` has more than ${MOST_FRAMES} frames.`);
  const frames: Frame[] = [];
  list.forEach((one, at) => {
    const n = at + 1;
    if (!isMapping(one) || !Object.keys(one).every((key) => ['screen', 'component', 'x', 'y', 'breakpoint'].includes(key)) || 'screen' in one === 'component' in one || ('component' in one && 'breakpoint' in one))
      refuse(`Frame ${n} of the page \`${id}\` is a mapping of its \`screen\` or its \`component\`, \`x\` and \`y\`, and a screen's \`breakpoint\`, and nothing else.`);
    const frame = one as Record<string, Json>;
    let screen: string;
    if ('component' in frame) {
      const component = shown(frame.component as Json);
      if (!isComponentName(component)) refuse(`Frame ${n} of the page \`${id}\` places the component \`${component}\`, which is no component's name.`);
      screen = componentKey(component);
      if (frames.some((was) => was.screen === screen)) refuse(`The page \`${id}\` places the component \`${component}\` twice: a component is one frame of a page.`);
      if (components && !components.includes(component)) refuse(`The page \`${id}\` places the component \`${component}\`, which is no component of the project.`);
    } else {
      const name = frame.screen === undefined ? '' : shown(frame.screen);
      if (!isComponentName(name)) refuse(`Frame ${n} of the page \`${id}\` places \`${name}\`, which is no screen's name.`);
      const at = frame.breakpoint === undefined ? null : shown(frame.breakpoint);
      if (at !== null && !isName(at)) refuse(`Frame ${n} of the page \`${id}\` draws \`${name}\` at \`${at}\`, which is no breakpoint's name.`);
      screen = at === null ? name : breakpointKey(name, at);
      if (frames.some((was) => was.screen === screen))
        refuse(at === null ? `The page \`${id}\` places \`${name}\` twice: a screen is one frame of a page.` : `The page \`${id}\` places \`${name}\` at \`${at}\` twice: a screen is one frame of a page at each breakpoint.`);
      if (screens && !screens.includes(name)) refuse(`The page \`${id}\` places \`${name}\`, which is no screen of the project.`);
    }
    const place = (['x', 'y'] as const).map((key) => {
      const said = frame[key] ?? null;
      if (typeof said !== 'number' || !Number.isFinite(said) || Math.abs(said) > FARTHEST)
        refuse(`\`${key}\` of frame ${n} of the page \`${id}\` is \`${shown(said)}\`: a place is a number from -100000 to 100000.`);
      return said as number;
    });
    frames.push({ screen, x: place[0] as number, y: place[1] as number });
  });
  return frames;
}

/** The flows a page says, each a name of its own and a screen framed on the page to start at. */
function flowsOf(id: string, said: Json | undefined, frames: Frame[]): Flow[] {
  if (said === undefined) return [];
  const wrong = `The page \`${id}\`'s \`flows\` is a list, each with its \`name\` and \`start\`.`;
  if (!Array.isArray(said)) refuse(wrong);
  const list = said as Json[];
  if (list.length > MOST_FLOWS) refuse(`The page \`${id}\` has more than ${MOST_FLOWS} flows.`);
  const flows: Flow[] = [];
  for (const one of list) {
    if (!isMapping(one)) refuse(wrong);
    const flow = one as Record<string, Json>;
    const name = typeof flow.name === 'string' ? flow.name.trim() : '';
    // eslint-disable-next-line no-control-regex
    if (name === '' || [...name].length > LONGEST_PAGE_NAME || /[\u0000-\u001f\u007f-\u009f]/.test(name))
      refuse(`A flow of the page \`${id}\` has no \`name\`: say what it is called, in ${LONGEST_PAGE_NAME} letters at most.`);
    const other = sortedKeys(flow).find((key) => !['name', 'start', 'description'].includes(key));
    if (other !== undefined) refuse(`The flow \`${name}\` says \`${other}\`, which a flow does not: it says \`name\`, \`start\` and \`description\`.`);
    if (flows.some((was) => was.name === name)) refuse(`Two flows of the page \`${id}\` are called \`${name}\`.`);
    const start = flow.start === undefined ? '' : shown(flow.start);
    if (componentOfKey(start) !== null || !frames.some((frame) => frame.screen === start)) refuse(`The flow \`${name}\` starts at \`${start}\`, which is no screen on the page \`${id}\`.`);
    if (flow.description !== undefined && typeof flow.description !== 'string') refuse(`The flow \`${name}\`'s \`description\` is text.`);
    flows.push({ name, start, ...(typeof flow.description === 'string' ? { description: flow.description } : {}) });
  }
  return flows;
}

/** The canvas as it is written: what a page changed here saves. */
export const canvasText = (pages: Page[]): string =>
  `${JSON.stringify({ pages: pages.map((page) => ({ id: page.id, name: page.name, frames: page.frames.map(({ screen, x, y }) => ({ ...(componentOfKey(screen) === null ? { screen: fileKeyOf(screen), ...(breakpointOfKey(screen) !== null ? { breakpoint: breakpointOfKey(screen) } : {}) } : { component: componentOfKey(screen) }), x: Math.round(x), y: Math.round(y) })), ...(page.flows?.length ? { flows: page.flows } : {}) })) }, null, 2)}\n`;
