// The design document every entrant stores: one model in memory, made from
// a seed, and the edits the sessions make to it. Nothing here knows how a
// document is kept in files; that is `layouts.mjs`.
//
// A document is tokens (light and dark), components and screens, each a
// tree of nodes, laid out on pages. Every token, component, screen, page
// and node has a stable id, given once and never changed. A style value
// that names a token is `{ t: <token id> }`; an instance names its
// component by id (`props.component`). An image names its pixels by their
// content hash; the pixels are never in a file.

export function random(seed) {
  let a = seed >>> 0;
  const next = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  const rng = {
    next,
    int: (n) => Math.floor(next() * n),
    pick: (list) => list[Math.floor(next() * list.length)],
    chance: (p) => next() < p,
  };
  return rng;
}

// Roughly 50, 500 and 5,000 nodes (tokens counted).
export const SIZES = {
  page: { tokens: 6, components: 3, screens: 1, groups: [3, 3], perGroup: [4, 6], screensPerPage: 4, componentsPerPage: 10, images: 0 },
  app: { tokens: 20, components: 40, screens: 12, groups: [3, 4], perGroup: [3, 5], screensPerPage: 4, componentsPerPage: 10, images: 0.1 },
  large: { tokens: 50, components: 150, screens: 140, groups: [4, 5], perGroup: [4, 6], screensPerPage: 4, componentsPerPage: 10, images: 0.25 },
};

const WORDS = (
  "account order basket price plan team report invoice search filter detail summary profile setting " +
  "message notice review task project calendar upload export import share archive history payment " +
  "delivery address product catalogue offer member group status chart total balance week month"
).split(" ");

function sentence(rng, n) {
  const words = [];
  for (let i = 0; i < n; i++) words.push(rng.pick(WORDS));
  const text = words.join(" ");
  return text[0].toUpperCase() + text.slice(1);
}

function hex(rng) {
  return "#" + rng.int(0xffffff).toString(16).padStart(6, "0");
}

// A stable id: what the thing was first called, and four letters of the seed's.
export function ider(rng) {
  const taken = new Set();
  return (slug) => {
    for (;;) {
      let tail = "";
      for (let i = 0; i < 4; i++) tail += "abcdefghijkmnpqrstuvwxyz23456789"[rng.int(32)];
      const id = `${slug}-${tail}`;
      if (!taken.has(id)) {
        taken.add(id);
        return id;
      }
    }
  };
}

function tokensOf(rng, id, extra) {
  const tokens = [];
  const add = (name, type, light, dark, alias) => tokens.push({ id: id(name.replace(".", "-")), name, type, light, dark, alias });
  for (const name of ["accent", "on-accent", "surface", "surface-raised", "text", "text-muted", "border", "danger", "success"]) {
    add(`color.${name}`, "color", hex(rng), hex(rng));
  }
  add("color.focus", "color", null, null, tokens[0].id);
  for (let i = 1; i <= 8; i++) add(`space.${i}`, "dimension", `${i * 4}px`, null);
  for (const [name, px] of [["sm", 2], ["md", 6], ["lg", 12]]) add(`radius.${name}`, "dimension", `${px}px`, null);
  for (const [name, px] of [["small", 13], ["body", 15], ["title", 22]]) add(`size.${name}`, "dimension", `${px}px`, null);
  for (let i = 0; i < extra; i++) add(`color.c${i + 1}`, "color", hex(rng), hex(rng));
  // A few that stand for another, so that a token's dependents are found through tokens too.
  for (let i = 0; i < Math.floor(extra / 5); i++) add(`color.alias${i + 1}`, "color", null, null, tokens[rng.int(9)].id);
  return tokens;
}

export function counter() {
  let n = 0;
  return () => `n${(n++).toString(36)}`;
}

function colours(tokens) {
  return tokens.filter((t) => t.type === "color");
}

function dims(tokens, prefix) {
  return tokens.filter((t) => t.name.startsWith(prefix));
}

function frame(nid, name, tag, style, children) {
  return { id: nid(), kind: "frame", name, props: { tag }, style, children };
}

// One component: a few nodes, its label bound to a prop, and perhaps an instance of an earlier one.
function componentOf(rng, ctx, i, earlier) {
  const { tokens, nid, id } = ctx;
  const kinds = ["button", "badge", "card", "row", "field", "tile", "banner", "chip", "menu", "stat"];
  const kind = kinds[i % kinds.length];
  const name = `${kind}-${i + 1}`;
  const colour = () => ({ t: rng.pick(colours(tokens)).id });
  const space = () => ({ t: rng.pick(dims(tokens, "space.")).id });
  const label = { id: nid(), kind: "text", name: "Label", props: { tag: "span", text: "" }, binds: { text: "label" }, style: { color: colour(), "font-size": { t: rng.pick(dims(tokens, "size.")).id } } };
  const children = [label];
  for (let k = 0; k < 1 + rng.int(4); k++) {
    children.push({ id: nid(), kind: "text", name: `Line ${k + 1}`, props: { tag: "p", text: sentence(rng, 3) }, style: { color: colour() } });
  }
  if (earlier.length && rng.chance(0.4)) {
    const inner = rng.pick(earlier);
    children.push({ id: nid(), kind: "instance", name: inner.title, props: { component: inner.id, props: { label: sentence(rng, 1) } }, style: {} });
  }
  const root = frame(nid, "Root", "div", { display: "flex", "flex-direction": "column", gap: space(), padding: space(), background: colour(), "border-color": colour(), "border-radius": { t: rng.pick(dims(tokens, "radius.")).id } }, children);
  return { id: id(name), kind: "component", name, title: name.replace("-", " "), props: [{ name: "label", type: "text", default: sentence(rng, 2) }], root };
}

function screenOf(rng, ctx, i, size) {
  const { tokens, nid, id, components } = ctx;
  const name = `screen-${i + 1}`;
  const colour = () => ({ t: rng.pick(colours(tokens)).id });
  const groups = [];
  const nGroups = size.groups[0] + rng.int(size.groups[1] - size.groups[0] + 1);
  for (let g = 0; g < nGroups; g++) {
    const kids = [];
    const n = size.perGroup[0] + rng.int(size.perGroup[1] - size.perGroup[0] + 1);
    for (let k = 0; k < n; k++) {
      const roll = rng.next();
      if (roll < 0.45 && components.length) {
        const c = rng.pick(components);
        kids.push({ id: nid(), kind: "instance", name: c.title, props: { component: c.id, props: { label: sentence(rng, 2) } }, style: {} });
      } else if (roll < 0.45 + size.images) {
        const hash = Array.from({ length: 16 }, () => rng.int(256).toString(16).padStart(2, "0")).join("");
        kids.push({ id: nid(), kind: "image", name: "Picture", props: { src: `asset:${hash}`, alt: sentence(rng, 2) }, style: { width: "100%" } });
      } else {
        kids.push({ id: nid(), kind: "text", name: "Text", props: { tag: rng.pick(["p", "h2", "span"]), text: sentence(rng, 4) }, style: { color: colour() } });
      }
    }
    const tag = g === 0 ? "header" : g === nGroups - 1 ? "footer" : "section";
    groups.push(frame(nid, `Group ${g + 1}`, tag, { display: "flex", gap: { t: rng.pick(dims(tokens, "space.")).id }, background: colour() }, kids));
  }
  const root = frame(nid, "Screen", "main", { display: "flex", "flex-direction": "column", background: colour() }, groups);
  return { id: id(name), kind: "screen", name, title: `Screen ${i + 1}`, device: rng.pick(["desktop", "phone"]), root };
}

function paginate(things, per, prefix, id, kind) {
  const pages = [];
  things.forEach((thing, i) => {
    if (i % per === 0) pages.push({ id: id(`${prefix}-${pages.length + 1}`), name: `${kind === "screens" ? "Screens" : "Components"} ${pages.length + 1}`, kind });
    thing.page = pages[pages.length - 1].id;
    thing.x = (i % per) * 1600;
    thing.y = 0;
  });
  return pages;
}

export function generate(sizeName, seed = 1) {
  const size = SIZES[sizeName];
  const rng = random(seed * 7919 + sizeName.length);
  const id = ider(rng);
  const nid = counter();
  const tokens = tokensOf(rng, id, size.tokens);
  const ctx = { tokens, nid, id, components: [] };
  for (let i = 0; i < size.components; i++) ctx.components.push(componentOf(rng, ctx, i, ctx.components.slice(0, i)));
  const screens = [];
  for (let i = 0; i < size.screens; i++) screens.push(screenOf(rng, ctx, i, size));
  const pages = [
    ...paginate(ctx.components, size.componentsPerPage, "components", id, "components"),
    ...paginate(screens, size.screensPerPage, "screens", id, "screens"),
  ];
  return { tokens, components: ctx.components, screens, pages, next: { node: nid, id, rng } };
}

// --- reading a model ------------------------------------------------------

export const clone = (value) => JSON.parse(JSON.stringify(value, (k, v) => (k === "next" ? undefined : v)));

export function* walk(node, parent = null) {
  yield [node, parent];
  for (const child of node.children || []) yield* walk(child, node);
}

export function units(model) {
  return [...model.components, ...model.screens];
}

export function unitOf(model, id) {
  return units(model).find((u) => u.id === id);
}

export function nodeCount(model) {
  let n = model.tokens.length;
  for (const unit of units(model)) for (const _ of walk(unit.root)) n++;
  return n;
}

/// Where every node is: its unit and its parent.
export function placeOf(model) {
  const place = new Map();
  for (const unit of units(model)) for (const [node, parent] of walk(unit.root)) place.set(node.id, { unit, node, parent });
  return place;
}

/// What is wrong with a model: a token, component or node it names that it has not, an id twice, an instance that comes
/// back to its own component. Each a sentence; none is a document that checks.
export function problems(model) {
  const said = [];
  const tokens = new Map(model.tokens.map((t) => [t.id, t]));
  const comps = new Map(model.components.map((c) => [c.id, c]));
  const seen = new Set();
  for (const t of model.tokens) {
    if (seen.has(t.id)) said.push(`the id ${t.id} is twice`);
    seen.add(t.id);
    if (t.alias && !tokens.has(t.alias)) said.push(`token ${t.name} stands for ${t.alias}, which is no token`);
    if (!t.alias && t.light == null) said.push(`token ${t.name} has no value`);
  }
  const names = new Set();
  for (const unit of units(model)) {
    if (seen.has(unit.id)) said.push(`the id ${unit.id} is twice`);
    seen.add(unit.id);
    const key = `${unit.kind}:${unit.name}`;
    if (names.has(key)) said.push(`two ${unit.kind}s are called ${unit.name}`);
    names.add(key);
    if (!unit.root) {
      said.push(`${unit.name} has no tree`);
      continue;
    }
    // A node's id is one in its tree, as the library's checks hold it.
    const inTree = new Set();
    for (const [node] of walk(unit.root)) {
      if (inTree.has(node.id)) said.push(`the node ${node.id} is twice in ${unit.name}`);
      inTree.add(node.id);
      for (const [prop, value] of Object.entries(node.style || {})) {
        if (value && typeof value === "object" && !tokens.has(value.t)) said.push(`${unit.name}/${node.id} ${prop} names ${value.t}, which is no token`);
      }
      if (node.kind === "instance" && !comps.has(node.props.component)) said.push(`${unit.name}/${node.id} is of ${node.props.component}, which is no component`);
      if (node.kind === "instance" && node.props.component === unit.id) said.push(`${unit.name} holds itself`);
    }
  }
  return said;
}

/// The document as a value to compare: units and tokens by id, in id order, so two orders of the same are equal.
export function canonical(model) {
  const sort = (list) => [...list].sort((a, b) => (a.id < b.id ? -1 : 1));
  const strip = (v) => JSON.parse(JSON.stringify(v, (k, x) => (k === "next" ? undefined : x)));
  return JSON.stringify(strip({ tokens: sort(model.tokens), components: sort(model.components), screens: sort(model.screens), pages: sort(model.pages) }));
}
