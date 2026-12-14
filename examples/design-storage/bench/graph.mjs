// The graph of a document in memory: who names each token and each component, put together as it is opened, and
// what an edit leaves to be drawn again. Under A and C it is made once, as the document is opened, and kept; under B
// there is none to keep, so a question about dependents is answered by reading the whole document each time (what
// `visited` counts).

import { walk, units } from "./model.mjs";

export function build(model) {
  const unitOf = new Map();
  const tokenUsers = new Map();
  const aliases = new Map();
  const instancesOf = new Map();
  let visited = 0;
  const add = (map, key, value) => {
    if (!map.has(key)) map.set(key, new Set());
    map.get(key).add(value);
  };
  for (const t of model.tokens) {
    visited++;
    if (t.alias) add(aliases, t.alias, t.id);
  }
  for (const unit of units(model)) {
    for (const [node] of walk(unit.root)) {
      visited++;
      unitOf.set(node.id, unit.id);
      for (const v of Object.values(node.style || {})) if (v && typeof v === "object") add(tokenUsers, v.t, node.id);
      if (node.kind === "instance") add(instancesOf, node.props.component, node.id);
    }
  }
  return { unitOf, tokenUsers, aliases, instancesOf, visited };
}

/// The units to draw again after `touched` changed, and how many nodes were looked at to know it.
export function dependents(graph, touched) {
  const tokens = new Set();
  const queue = [];
  let visited = 0;
  for (const one of touched) if (one.what === "token") queue.push(one.id);
  while (queue.length) {
    const t = queue.shift();
    visited++;
    if (tokens.has(t)) continue;
    tokens.add(t);
    for (const a of graph.aliases.get(t) || []) queue.push(a);
  }
  const affected = new Set();
  for (const t of tokens) for (const node of graph.tokenUsers.get(t) || []) {
    visited++;
    affected.add(graph.unitOf.get(node));
  }
  for (const one of touched) {
    if (one.what === "node" && graph.unitOf.has(one.id)) affected.add(graph.unitOf.get(one.id));
    if (one.what === "unit") affected.add(one.id);
  }
  // A component drawn again is drawn again in every unit that holds an instance of it, and up.
  const work = [...affected];
  while (work.length) {
    const unit = work.shift();
    for (const inst of graph.instancesOf.get(unit) || []) {
      visited++;
      const holder = graph.unitOf.get(inst);
      if (!affected.has(holder)) {
        affected.add(holder);
        work.push(holder);
      }
    }
  }
  affected.delete(undefined);
  return { units: affected, visited };
}

/// A unit drawn as HTML in light and dark: its tokens resolved, each instance drawn from its component.
export function render(model, unit, maps = indexes(model), mode = "light") {
  let nodes = 0;
  const value = (v) => {
    if (!v || typeof v !== "object") return v;
    let t = maps.tokens.get(v.t);
    for (let hops = 0; t && t.alias && hops < 10; hops++) t = maps.tokens.get(t.alias);
    if (!t) return "unset";
    return (mode === "dark" && t.dark) || t.light;
  };
  const draw = (node, props, depth) => {
    nodes++;
    const css = Object.entries(node.style || {}).map(([k, v]) => `${k}:${value(v)}`).join(";");
    if (node.kind === "instance") {
      const comp = maps.components.get(node.props.component);
      if (!comp || depth > 8) return `<div data-missing="${node.props.component}"></div>`;
      return `<div data-instance="${node.id}" style="${css}">${draw(comp.root, { ...defaults(comp), ...(node.props.props || {}) }, depth + 1)}</div>`;
    }
    if (node.kind === "text") {
      const text = node.binds?.text ? props[node.binds.text] ?? "" : node.props.text;
      return `<${node.props.tag} data-node="${node.id}" style="${css}">${text}</${node.props.tag}>`;
    }
    if (node.kind === "image") return `<img data-node="${node.id}" src="${node.props.src}" alt="${node.props.alt}" style="${css}">`;
    return `<${node.props.tag} data-node="${node.id}" style="${css}">${(node.children || []).map((c) => draw(c, props, depth)).join("")}</${node.props.tag}>`;
  };
  const html = draw(unit.root, unit.kind === "component" ? defaults(unit) : {}, 0);
  return { html, nodes };
}

function defaults(comp) {
  return Object.fromEntries((comp.props || []).map((p) => [p.name, p.default]));
}

export function indexes(model) {
  return { tokens: new Map(model.tokens.map((t) => [t.id, t])), components: new Map(model.components.map((c) => [c.id, c])) };
}

/// Draws again what `ids` names, in both modes: the work an edit leaves.
export function recompute(model, ids) {
  const maps = indexes(model);
  const byId = new Map(units(model).map((u) => [u.id, u]));
  let nodes = 0;
  for (const id of ids) {
    const unit = byId.get(id);
    if (!unit) continue;
    nodes += render(model, unit, maps, "light").nodes;
    render(model, unit, maps, "dark");
  }
  return nodes;
}
