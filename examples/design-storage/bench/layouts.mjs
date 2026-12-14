// The entrants: five ways of keeping the same document in files.
//
// - A, one graph in one file: every node in one file, the edges between them typed and listed, a registry of what each
//   kind holds. The graph is the file.
// - B, a file per thing, no graph: the design library as the program keeps it today (`design/tokens.json`,
//   `components/<name>.json`, `screens/<name>.json`, `canvas.json`). A token or a component is named by its name,
//   and nothing knows who names it.
// - C, a graph across files: each file one thing and the subgraph it holds; what one file names in another it names
//   by stable id, so the edges between files are the graph's; the graph is put together in memory as the document is
//   opened. C1 is a file per component or screen, C2 a file per layer group of a screen, C3 a file per page.
//
// Each layout says the files of a model (all of them, or only some paths), reads a model back from files, and says
// which files hold the things an edit touched.

import { walk, units } from "./model.mjs";

const pretty = (value) => JSON.stringify(value, null, 2) + "\n";
const byId = (list) => new Map(list.map((x) => [x.id, x]));

// --- the trees, as C keeps them: references by id ------------------------

function treeOut(node) {
  const out = { id: node.id, kind: node.kind, name: node.name };
  const props = { ...node.props };
  if (node.kind === "instance") props.component = `@${props.component}`;
  out.props = props;
  if (node.binds) out.binds = node.binds;
  const style = {};
  for (const [k, v] of Object.entries(node.style || {})) style[k] = v && typeof v === "object" ? `@${v.t}` : v;
  out.style = style;
  if (node.children) out.children = node.children.map(treeOut);
  return out;
}

function treeIn(node) {
  const out = { id: node.id, kind: node.kind, name: node.name, props: { ...node.props } };
  if (node.kind === "instance") out.props.component = String(out.props.component).replace(/^@/, "");
  if (node.binds) out.binds = node.binds;
  out.style = {};
  for (const [k, v] of Object.entries(node.style || {})) out.style[k] = typeof v === "string" && v.startsWith("@") ? { t: v.slice(1) } : v;
  if (node.children) out.children = node.children.map(treeIn);
  return out;
}

function unitHead(unit) {
  const head = { id: unit.id, kind: unit.kind, name: unit.name, title: unit.title, page: unit.page, x: unit.x, y: unit.y };
  if (unit.kind === "component") head.props = unit.props;
  else head.device = unit.device;
  return head;
}

const tokenOut = (t) => {
  const out = { name: t.name, type: t.type };
  if (t.alias) out.alias = `@${t.alias}`;
  else {
    out.light = t.light;
    if (t.dark) out.dark = t.dark;
  }
  return out;
};
const tokenIn = (id, t) => ({ id, name: t.name, type: t.type, light: t.light ?? null, dark: t.dark ?? null, alias: t.alias ? t.alias.slice(1) : undefined });

function tokensFile(model) {
  const tokens = {};
  for (const t of model.tokens) tokens[t.id] = tokenOut(t);
  return pretty({ kind: "tokens", tokens });
}

function readTokens(text, into) {
  const read = JSON.parse(text);
  for (const [id, t] of Object.entries(read.tokens)) into.tokens.push(tokenIn(id, t));
}

const empty = () => ({ tokens: [], components: [], screens: [], pages: [] });
const settle = (model) => {
  for (const list of [model.components, model.screens, model.pages]) list.sort((a, b) => (a.order ?? 0) - (b.order ?? 0) || (a.id < b.id ? -1 : 1));
  for (const list of [model.components, model.screens, model.pages]) for (const x of list) delete x.order;
  return model;
};

// Units keep the order they were made in: a file says its place, so that a model read back is the one written.
function orderOf(model) {
  const order = new Map();
  units(model).forEach((u, i) => order.set(u.id, i));
  model.pages.forEach((p, i) => order.set(p.id, i));
  return order;
}

// --- C1, C2, C3 -----------------------------------------------------------

function c(granularity) {
  const name = { unit: "C1", group: "C2", page: "C3" }[granularity];
  const unitPath = (u) => (u.kind === "component" ? `components/${u.id}.json` : granularity === "group" ? `screens/${u.id}/screen.json` : `screens/${u.id}.json`);
  const pagePath = (p) => `pages/${p.id}.json`;

  function files(model, only) {
    const want = (path) => !only || only.has(path);
    const out = new Map();
    const order = orderOf(model);
    if (want("tokens.json")) out.set("tokens.json", tokensFile(model));
    if (granularity === "page") {
      for (const page of model.pages) {
        const path = pagePath(page);
        if (!want(path)) continue;
        const held = units(model).filter((u) => u.page === page.id).map((u) => ({ ...unitHead(u), order: order.get(u.id), root: treeOut(u.root) }));
        out.set(path, pretty({ id: page.id, kind: "page", name: page.name, holds: page.kind, order: order.get(page.id), things: held }));
      }
      return out;
    }
    for (const page of model.pages) {
      const path = pagePath(page);
      if (want(path)) out.set(path, pretty({ id: page.id, kind: "page", name: page.name, holds: page.kind, order: order.get(page.id) }));
    }
    for (const unit of units(model)) {
      const path = unitPath(unit);
      if (granularity === "group" && unit.kind === "screen") {
        const root = treeOut({ ...unit.root, children: [] });
        root.children = unit.root.children.map((g) => `@${g.id}`);
        if (want(path)) out.set(path, pretty({ ...unitHead(unit), order: order.get(unit.id), root }));
        for (const group of unit.root.children) {
          const gpath = `screens/${unit.id}/${group.id}.json`;
          if (want(gpath)) out.set(gpath, pretty({ group: group.id, of: unit.id, ...treeOut(group) }));
        }
        continue;
      }
      if (want(path)) out.set(path, pretty({ ...unitHead(unit), order: order.get(unit.id), root: treeOut(unit.root) }));
    }
    return out;
  }

  function parse(files) {
    const model = empty();
    const groups = new Map();
    const said = [];
    for (const [path, text] of files) {
      let read;
      try {
        read = JSON.parse(text);
      } catch (why) {
        said.push(`${path} is no JSON: ${why.message}`);
        continue;
      }
      if (path === "tokens.json") readTokens(text, model);
      else if (read.kind === "page") {
        model.pages.push({ id: read.id, name: read.name, kind: read.holds, order: read.order });
        for (const thing of read.things || []) model[thing.kind === "component" ? "components" : "screens"].push(unitIn(thing));
      } else if (read.group) groups.set(read.group, treeIn(read));
      else model[read.kind === "component" ? "components" : "screens"].push(unitIn(read));
    }
    // The groups put back where their screen names them, by id: an edge between two files.
    for (const screen of model.screens) {
      if (granularity !== "group") continue;
      screen.root.children = screen.root.children.map((ref) => {
        const id = String(ref.id ?? ref).replace(/^@/, "");
        const group = groups.get(id);
        if (!group) said.push(`${screen.name} names the group ${id}, which no file holds`);
        groups.delete(id);
        return group;
      }).filter(Boolean);
    }
    for (const id of groups.keys()) said.push(`the group ${id} is in no screen`);
    return { model: settle(model), problems: said };
  }

  function unitIn(read) {
    const unit = { id: read.id, kind: read.kind, name: read.name, title: read.title, page: read.page, x: read.x, y: read.y, order: read.order };
    if (read.kind === "component") unit.props = read.props;
    else unit.device = read.device;
    if (granularity === "group" && read.kind === "screen") {
      unit.root = treeIn({ ...read.root, children: [] });
      unit.root.children = read.root.children.map((ref) => ({ id: ref }));
    } else unit.root = treeIn(read.root);
    return unit;
  }

  // Which files hold what an edit touched. Found from where each thing is, by id: the graph says it.
  function pathsOf(model, touched) {
    const paths = new Set();
    const place = new Map();
    for (const unit of units(model)) {
      for (const [node, parent] of walk(unit.root)) {
        let path = unitPath(unit);
        if (granularity === "page") path = pagePath({ id: unit.page });
        else if (granularity === "group" && unit.kind === "screen" && parent) {
          const group = parent === unit.root ? node : groupOf(unit, node.id);
          path = `screens/${unit.id}/${group.id}.json`;
        }
        place.set(node.id, path);
      }
    }
    for (const one of touched) {
      if (one.what === "token") paths.add("tokens.json");
      // A page file lists nothing under C1 and C2: each thing says its own page. Under C3 the page holds them.
      else if (one.what === "page") {
        if (granularity === "page") paths.add(pagePath({ id: one.id }));
      }
      else if (one.what === "node") {
        if (place.has(one.id)) paths.add(place.get(one.id));
      } else if (one.what === "unit") {
        const unit = units(model).find((u) => u.id === one.id);
        if (!unit) continue;
        paths.add(granularity === "page" ? pagePath({ id: unit.page }) : unitPath(unit));
        if (one.whole) for (const [node] of walk(unit.root)) paths.add(place.get(node.id));
      }
    }
    return { paths, scanned: 0 };
  }

  function groupOf(unit, nodeId) {
    for (const group of unit.root.children) for (const [node] of walk(group)) if (node.id === nodeId) return group;
    return unit.root;
  }

  // What is read to draw one screen: its file (or folder, or page), the tokens, and each component it names, followed
  // by id. A component's file is known from its id, but on a page it could be on any page of components.
  function lazy(disk, screenId) {
    const read = [];
    const get = (path) => {
      read.push(path);
      return disk.get(path);
    };
    get("tokens.json");
    const pending = [];
    const seen = new Set();
    const collect = (tree) => {
      for (const [node] of walk(treeIn(tree))) if (node.kind === "instance" && !seen.has(node.props.component)) {
        seen.add(node.props.component);
        pending.push(node.props.component);
      }
    };
    if (granularity === "page") {
      // Pages are read until the screen is found, and then until each component it names, followed by id, is: an id
      // does not say which page holds it.
      const pages = [...disk.keys()].filter((p) => p.startsWith("pages/"));
      const held = new Map();
      const readPage = (path) => {
        for (const thing of JSON.parse(get(path)).things || []) held.set(thing.id, thing);
      };
      for (const path of pages) {
        if (held.has(screenId)) break;
        readPage(path);
      }
      if (held.has(screenId)) collect(held.get(screenId).root);
      while (pending.length) {
        const id = pending.shift();
        for (const path of pages) {
          if (held.has(id)) break;
          if (!read.includes(path)) readPage(path);
        }
        if (held.has(id)) collect(held.get(id).root);
      }
      return read;
    }
    if (granularity === "group") {
      const head = JSON.parse(get(`screens/${screenId}/screen.json`));
      for (const ref of head.root.children) collect(JSON.parse(get(`screens/${screenId}/${ref.slice(1)}.json`)));
    } else collect(JSON.parse(get(`screens/${screenId}.json`)).root);
    while (pending.length) collect(JSON.parse(get(`components/${pending.shift()}.json`)).root);
    return read;
  }

  return { name, files, parse, pathsOf, lazy, graph: true };
}

// --- A --------------------------------------------------------------------

const REGISTRY = {
  token: ["name", "type", "light", "dark"],
  page: ["name", "holds"],
  component: ["name", "title", "page", "x", "y", "props"],
  screen: ["name", "title", "page", "x", "y", "device"],
  frame: ["name", "props", "style"],
  text: ["name", "props", "style", "binds"],
  image: ["name", "props", "style"],
  instance: ["name", "props", "style"],
  edges: ["alias", "root", "child", "instance", "style:<property>"],
};

const A = {
  name: "A",
  graph: true,
  files(model) {
    const nodes = [];
    const edges = [];
    for (const t of model.tokens) {
      const n = { kind: "token", name: t.name, type: t.type };
      if (!t.alias) {
        n.light = t.light;
        if (t.dark) n.dark = t.dark;
      }
      nodes.push([t.id, n]);
      if (t.alias) edges.push([t.id, "alias", t.alias]);
    }
    for (const p of model.pages) nodes.push([p.id, { kind: "page", name: p.name, holds: p.kind }]);
    for (const unit of units(model)) {
      const head = unitHead(unit);
      delete head.id;
      nodes.push([unit.id, head]);
      edges.push([unit.id, "root", unit.root.id]);
      for (const [node] of walk(unit.root)) {
        const n = { kind: node.kind, name: node.name };
        const props = { ...node.props };
        if (node.kind === "instance") {
          edges.push([node.id, "instance", props.component]);
          delete props.component;
        }
        n.props = props;
        if (node.binds) n.binds = node.binds;
        const style = {};
        for (const k of Object.keys(node.style || {}).sort()) {
          const v = node.style[k];
          if (v && typeof v === "object") edges.push([node.id, `style:${k}`, v.t]);
          else style[k] = v;
        }
        n.style = style;
        nodes.push([node.id, n]);
        for (const child of node.children || []) edges.push([node.id, "child", child.id]);
      }
    }
    const lines = ["{", '  "format": "design-graph/1",', `  "registry": ${JSON.stringify(REGISTRY)},`, '  "nodes": {'];
    nodes.forEach(([id, n], i) => lines.push(`    ${JSON.stringify(id)}: ${JSON.stringify(n)}${i < nodes.length - 1 ? "," : ""}`));
    lines.push("  },", '  "edges": [');
    edges.forEach((e, i) => lines.push(`    ${JSON.stringify(e)}${i < edges.length - 1 ? "," : ""}`));
    lines.push("  ]", "}");
    return new Map([["document.json", lines.join("\n") + "\n"]]);
  },
  parse(files) {
    const said = [];
    const model = empty();
    let doc;
    try {
      doc = JSON.parse(files.get("document.json"));
    } catch (why) {
      return { model, problems: [`document.json is no JSON: ${why.message}`] };
    }
    const nodes = new Map(Object.entries(doc.nodes));
    const out = new Map();
    const made = new Map();
    for (const [from, kind, to] of doc.edges) {
      if (!out.has(from)) out.set(from, []);
      out.get(from).push([kind, to]);
      if (kind !== "child" && kind !== "root") continue;
      if (!nodes.has(to)) said.push(`${from} has the ${kind} ${to}, which is no node`);
    }
    const tree = (id) => {
      const n = nodes.get(id);
      if (!n) return null;
      if (made.has(id)) said.push(`the node ${id} is in two places`);
      made.set(id, true);
      const node = { id, kind: n.kind, name: n.name, props: { ...n.props } };
      if (n.binds) node.binds = n.binds;
      node.style = { ...n.style };
      for (const [kind, to] of out.get(id) || []) {
        if (kind === "instance") node.props = { component: to, ...node.props };
        else if (kind.startsWith("style:")) node.style[kind.slice(6)] = { t: to };
      }
      // A node's style in the order its kind lists it: literal and named alike, by property name.
      node.style = Object.fromEntries(Object.entries(node.style).sort(([a], [b]) => (a < b ? -1 : 1)));
      if (n.kind === "frame") node.children = (out.get(id) || []).filter(([k]) => k === "child").map(([, to]) => tree(to)).filter(Boolean);
      return node;
    };
    for (const [id, n] of nodes) {
      if (n.kind === "token") {
        const alias = (out.get(id) || []).find(([k]) => k === "alias");
        model.tokens.push({ id, name: n.name, type: n.type, light: n.light ?? null, dark: n.dark ?? null, alias: alias ? alias[1] : undefined });
      } else if (n.kind === "page") model.pages.push({ id, name: n.name, kind: n.holds });
      else if (n.kind === "component" || n.kind === "screen") {
        const unit = { id, kind: n.kind, name: n.name, title: n.title, page: n.page, x: n.x, y: n.y };
        if (n.kind === "component") unit.props = n.props;
        else unit.device = n.device;
        const root = (out.get(id) || []).find(([k]) => k === "root");
        unit.root = root ? tree(root[1]) : null;
        model[n.kind === "component" ? "components" : "screens"].push(unit);
      }
    }
    return { model, problems: said };
  },
  pathsOf: () => ({ paths: new Set(["document.json"]), scanned: 0 }),
  lazy: () => ["document.json"],
};

// --- B: the library as it is kept today -----------------------------------

const B = {
  name: "B",
  graph: false,
  files(model, only) {
    const want = (path) => !only || only.has(path);
    const tokens = byId(model.tokens);
    const comps = byId(model.components);
    const out = new Map();
    const ref = (id) => `{${tokens.get(id)?.name ?? id}}`;
    const tree = (node) => {
      const n = { id: node.id, kind: node.kind, name: node.name };
      const props = { ...node.props };
      if (node.kind === "instance") props.component = comps.get(props.component)?.name ?? props.component;
      if (node.kind === "image") props.src = props.src.replace(/^asset:(.*)$/, "/assets/$1.png");
      n.props = props;
      if (node.binds) n.binds = node.binds;
      const style = {};
      // In the order of the properties' names, as the program draws them.
      for (const k of Object.keys(node.style || {}).sort()) {
        const v = node.style[k];
        style[k] = v && typeof v === "object" ? ref(v.t) : v;
      }
      n.style = style;
      if (node.children) n.children = node.children.map(tree);
      return n;
    };
    if (want("design/tokens.json")) {
      const doc = {};
      for (const t of model.tokens) {
        const [group, name] = t.name.split(".");
        doc[group] ??= { $type: t.type };
        const token = { $value: t.alias ? ref(t.alias) : t.light };
        if (t.dark) token.$extensions = { modes: { dark: t.dark } };
        doc[group][name] = token;
      }
      out.set("design/tokens.json", pretty(doc));
    }
    for (const unit of model.components) {
      const path = `design/components/${unit.name}.json`;
      if (want(path)) out.set(path, pretty({ name: unit.name, title: unit.title, props: unit.props, root: tree(unit.root) }));
    }
    for (const unit of model.screens) {
      const path = `design/screens/${unit.name}.json`;
      if (want(path)) out.set(path, pretty({ name: unit.name, title: unit.title, device: unit.device, root: tree(unit.root) }));
    }
    if (want("design/canvas.json")) {
      const pages = model.pages.map((p) => ({
        id: p.id,
        name: p.name,
        frames: units(model).filter((u) => u.page === p.id).map((u) => ({ [u.kind]: u.name, x: u.x, y: u.y })),
      }));
      out.set("design/canvas.json", pretty({ pages }));
    }
    return out;
  },
  parse(files) {
    const said = [];
    const model = empty();
    const read = (path) => {
      try {
        return JSON.parse(files.get(path));
      } catch (why) {
        said.push(`${path} is no JSON: ${why.message}`);
        return null;
      }
    };
    const tokens = read("design/tokens.json") || {};
    for (const [group, held] of Object.entries(tokens)) {
      for (const [name, t] of Object.entries(held)) {
        if (name.startsWith("$")) continue;
        const alias = typeof t.$value === "string" && t.$value.startsWith("{") ? t.$value.slice(1, -1) : undefined;
        model.tokens.push({ id: `${group}.${name}`, name: `${group}.${name}`, type: held.$type, light: alias ? null : t.$value, dark: t.$extensions?.modes?.dark ?? null, alias });
      }
    }
    const tree = (n) => {
      const node = { id: n.id, kind: n.kind, name: n.name, props: { ...n.props } };
      if (n.kind === "image") node.props.src = node.props.src.replace(/^\/assets\/(.*)\.png$/, "asset:$1");
      if (n.binds) node.binds = n.binds;
      node.style = {};
      for (const [k, v] of Object.entries(n.style || {})) node.style[k] = typeof v === "string" && /^\{[^}]+\}$/.test(v) ? { t: v.slice(1, -1) } : v;
      if (n.children) node.children = n.children.map(tree);
      return node;
    };
    const canvas = read("design/canvas.json") || { pages: [] };
    const placed = new Map();
    for (const p of canvas.pages) {
      model.pages.push({ id: p.id, name: p.name, kind: p.frames.some((f) => f.screen) ? "screens" : "components" });
      p.frames.forEach((f) => placed.set(`${f.screen ? "screen" : "component"}:${f.screen ?? f.component}`, { page: p.id, x: f.x, y: f.y }));
    }
    for (const [path] of files) {
      const m = path.match(/^design\/(components|screens)\/(.+)\.json$/);
      if (!m) continue;
      const doc = read(path);
      if (!doc) continue;
      const kind = m[1] === "components" ? "component" : "screen";
      const at = placed.get(`${kind}:${doc.name}`) || {};
      const unit = { id: doc.name, kind, name: doc.name, title: doc.title, page: at.page, x: at.x, y: at.y };
      if (kind === "component") unit.props = doc.props;
      else unit.device = doc.device;
      unit.root = tree(doc.root);
      model[m[1]].push(unit);
    }
    // A file per thing keeps no order of its own: the canvas's is the order.
    const order = new Map([...placed.keys()].map((k, i) => [k, i]));
    for (const list of [model.components, model.screens]) list.sort((a, b) => (order.get(`${a.kind}:${a.name}`) ?? 1e9) - (order.get(`${b.kind}:${b.name}`) ?? 1e9));
    return { model, problems: said };
  },
  // A token or a component renamed is named by its name in other files, and nothing knows which: every file is read
  // to find them (`scanned`).
  pathsOf(model, touched) {
    const paths = new Set();
    let scanned = 0;
    const unitPath = (u) => `design/${u.kind === "component" ? "components" : "screens"}/${u.name}.json`;
    const where = new Map();
    for (const unit of units(model)) for (const [node] of walk(unit.root)) where.set(node.id, unit);
    for (const one of touched) {
      if (one.what === "token") {
        paths.add("design/tokens.json");
        if (one.renamed) {
          scanned = units(model).length;
          for (const unit of units(model)) for (const [node] of walk(unit.root)) for (const v of Object.values(node.style || {})) if (v?.t === one.id) paths.add(unitPath(unit));
          for (const t of model.tokens) if (t.alias === one.id) paths.add("design/tokens.json");
        }
      } else if (one.what === "page") paths.add("design/canvas.json");
      else if (one.what === "node") {
        const unit = where.get(one.id);
        if (unit) paths.add(unitPath(unit));
      } else if (one.what === "unit") {
        const unit = units(model).find((u) => u.id === one.id);
        if (!unit) continue;
        paths.add(unitPath(unit));
        if (one.placed || one.renamed || one.whole) paths.add("design/canvas.json");
        if (one.was) paths.add(`design/${unit.kind === "component" ? "components" : "screens"}/${one.was}.json`);
        if (one.renamed) {
          scanned = units(model).length;
          for (const other of units(model)) for (const [node] of walk(other.root)) if (node.kind === "instance" && node.props.component === unit.id) paths.add(unitPath(other));
        }
      }
    }
    return { paths, scanned };
  },
  // A file per thing is named by the thing's name, so a screen's components are found from their names.
  lazy(disk, screenId) {
    const read = [];
    const get = (path) => {
      read.push(path);
      return disk.get(path);
    };
    get("design/tokens.json");
    const name = [...disk.keys()].find((p) => p === `design/screens/${screenId}.json`) ? screenId : null;
    const pending = [JSON.parse(get(`design/screens/${name ?? screenId}.json`)).root];
    const seen = new Set();
    while (pending.length) {
      for (const [node] of walk(pending.shift())) {
        if (node.kind !== "instance" || seen.has(node.props.component)) continue;
        seen.add(node.props.component);
        pending.push(JSON.parse(get(`design/components/${node.props.component}.json`)).root);
      }
    }
    return read;
  },
};

export const LAYOUTS = { A, B, C1: c("unit"), C2: c("group"), C3: c("page") };
export const ENTRANTS = Object.keys(LAYOUTS);

/// The one form every entrant's document can be set side by side in: the library's own files, by names.
export function library(model) {
  return B.files(model);
}

/// Whether two documents hold the same: the same files of the library, where the order frames are listed in on a page
/// of the canvas is no difference.
export function same(a, b) {
  const settled = (files) => {
    const canvas = JSON.parse(files.get("design/canvas.json"));
    for (const page of canvas.pages) page.frames.sort((f, g) => (JSON.stringify(f) < JSON.stringify(g) ? -1 : 1));
    files.set("design/canvas.json", JSON.stringify(canvas));
    return files;
  };
  const x = settled(library(a));
  const y = settled(library(b));
  if (x.size !== y.size) return false;
  for (const [path, text] of x) if (y.get(path) !== text) return false;
  return true;
}
