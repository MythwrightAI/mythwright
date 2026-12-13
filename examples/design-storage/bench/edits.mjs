// The edits the sessions make, the same for every entrant. Each changes a model in place and says what it touched,
// as `{ what, id }` entries a layout turns into the files that hold them.

import { walk, units, placeOf, random } from "./model.mjs";

/// Ids for what an edit makes, from a seed of its own, never one the model has.
export function fresh(model, seed) {
  const rng = random(seed);
  const taken = new Set();
  for (const t of model.tokens) taken.add(t.id);
  for (const u of units(model)) for (const [n] of walk(u.root)) taken.add(n.id);
  for (const u of units(model)) taken.add(u.id);
  for (const p of model.pages) taken.add(p.id);
  return (slug) => {
    for (;;) {
      let tail = "";
      for (let i = 0; i < 4; i++) tail += "abcdefghijkmnpqrstuvwxyz23456789"[rng.int(32)];
      const id = slug ? `${slug}-${tail}` : `e${tail}`;
      if (!taken.has(id)) {
        taken.add(id);
        return id;
      }
    }
  };
}

export function tokenValue(model, tokenId, light) {
  const t = model.tokens.find((x) => x.id === tokenId);
  t.light = light;
  return [{ what: "token", id: t.id }];
}

export function tokenRename(model, tokenId, name) {
  const t = model.tokens.find((x) => x.id === tokenId);
  t.name = name;
  return [{ what: "token", id: t.id, renamed: true }];
}

/// A node moved to another parent of its screen (another layer group, where there is one).
export function moveNode(model, screenId, nodeId, toId, index = 0) {
  const place = placeOf(model);
  const { node, parent } = place.get(nodeId);
  const to = place.get(toId).node;
  parent.children.splice(parent.children.indexOf(node), 1);
  to.children.splice(Math.min(index, to.children.length), 0, node);
  return [{ what: "node", id: nodeId }, { what: "node", id: parent.id }, { what: "node", id: toId }];
}

export function styleNode(model, nodeId, prop, value) {
  const { node } = placeOf(model).get(nodeId);
  node.style[prop] = value;
  return [{ what: "node", id: nodeId }];
}

export function setText(model, nodeId, text) {
  const { node } = placeOf(model).get(nodeId);
  if (node.kind === "instance") node.props.props = { ...(node.props.props || {}), label: text };
  else node.props.text = text;
  return [{ what: "node", id: nodeId }];
}

/// A new screen of `groups` groups, each a few texts and instances, on the last page of screens.
export function addScreen(model, seed, groups = 4, named = null) {
  const rng = random(seed);
  const id = fresh(model, seed + 1);
  const page = [...model.pages].reverse().find((p) => p.kind === "screens");
  const colours = model.tokens.filter((t) => t.type === "color");
  const n = model.screens.length + 1;
  let name = named ?? `screen-${n}`;
  while (model.screens.some((s) => s.name === name)) name += "x";
  const kids = [];
  for (let g = 0; g < groups; g++) {
    const children = [];
    for (let k = 0; k < 5; k++) {
      if (k % 2 === 0 && model.components.length) {
        const c = rng.pick(model.components);
        children.push({ id: id(""), kind: "instance", name: c.title, props: { component: c.id, props: { label: `Item ${k}` } }, style: {} });
      } else children.push({ id: id(""), kind: "text", name: "Text", props: { tag: "p", text: `New text ${g}.${k}` }, style: { color: { t: rng.pick(colours).id } } });
    }
    kids.push({ id: id(""), kind: "frame", name: `Group ${g + 1}`, props: { tag: "section" }, style: { display: "flex" }, children });
  }
  const screen = {
    // Its title and its place from its own name and seed, never from what else there is: made on two branches at once,
    // each is what it would have been alone.
    id: id(name), kind: "screen", name, title: name.replace(/-/g, " "), device: "desktop", page: page.id,
    x: 1600 * (8 + rng.int(4000)), y: 0,
    root: { id: id(""), kind: "frame", name: "Screen", props: { tag: "main" }, style: { display: "flex", "flex-direction": "column" }, children: kids },
  };
  model.screens.push(screen);
  return [{ what: "unit", id: screen.id, whole: true, placed: true }, { what: "page", id: page.id }];
}

export function renameComponent(model, compId, name) {
  const c = model.components.find((x) => x.id === compId);
  const was = c.name;
  c.name = name;
  c.title = name.replace(/-/g, " ");
  return [{ what: "unit", id: compId, renamed: true, was }];
}

/// Each instance of `from` in `screens` made an instance of `to`.
export function swapInstances(model, fromId, toId, screenIds) {
  const touched = [];
  for (const screen of model.screens.filter((s) => screenIds.includes(s.id))) {
    for (const [node] of walk(screen.root)) {
      if (node.kind === "instance" && node.props.component === fromId) {
        node.props.component = toId;
        touched.push({ what: "node", id: node.id });
      }
    }
  }
  return touched;
}

/// A restyle of one component: its root's background and padding.
export function restyle(model, compId, colour, space) {
  const c = model.components.find((x) => x.id === compId);
  c.root.style.background = { t: colour };
  c.root.style.padding = { t: space };
  return [{ what: "node", id: c.root.id }];
}

// --- what the sessions pick ----------------------------------------------

export function mostUsedToken(model) {
  const count = new Map();
  for (const u of units(model)) for (const [n] of walk(u.root)) for (const v of Object.values(n.style || {})) if (v?.t) count.set(v.t, (count.get(v.t) || 0) + 1);
  const colour = model.tokens.filter((t) => t.type === "color" && !t.alias).sort((a, b) => (count.get(b.id) || 0) - (count.get(a.id) || 0) || (a.id < b.id ? -1 : 1));
  return colour[0];
}

export function mostUsedComponent(model, atLeast = 1) {
  const count = new Map();
  for (const s of model.screens) {
    const seen = new Set();
    for (const [n] of walk(s.root)) if (n.kind === "instance") seen.add(n.props.component);
    for (const c of seen) count.set(c, (count.get(c) || 0) + 1);
  }
  const list = model.components.filter((c) => (count.get(c.id) || 0) >= atLeast).sort((a, b) => (count.get(b.id) || 0) - (count.get(a.id) || 0) || (a.id < b.id ? -1 : 1));
  return list[0] || model.components[0];
}

/// The screens that hold an instance of `compId`, at most `n`.
export function screensUsing(model, compId, n) {
  return model.screens.filter((s) => [...walk(s.root)].some(([x]) => x.kind === "instance" && x.props.component === compId)).slice(0, n).map((s) => s.id);
}

/// A node of a screen that may move, and a group of the same screen to move it to (another, where there is one).
export function moveTarget(model, rng) {
  const screen = model.screens[rng.int(model.screens.length)];
  const groups = screen.root.children;
  const from = groups[rng.int(groups.length)];
  const to = groups.length > 1 ? groups[(groups.indexOf(from) + 1) % groups.length] : from;
  const node = from.children[rng.int(from.children.length)];
  return { screen: screen.id, node: node.id, to: to.id };
}

/// Something a person or an agent edits: a token's value, a node's text or a node's style, anywhere in the document.
export function anyEdit(model, rng, near) {
  const roll = rng.next();
  const pool = near ? units(model).filter((u) => u.id === near) : units(model);
  if (roll < 0.15) {
    const t = rng.pick(model.tokens.filter((x) => x.type === "color" && !x.alias));
    const value = "#" + rng.int(0xffffff).toString(16).padStart(6, "0");
    return { kind: "token", apply: (m) => tokenValue(m, t.id, value) };
  }
  const unit = rng.pick(pool.length ? pool : units(model));
  const nodes = [...walk(unit.root)].map(([n]) => n);
  const node = rng.pick(nodes);
  if (roll < 0.6 && (node.kind === "text" || node.kind === "instance")) {
    const text = `Text ${rng.int(1e6)}`;
    return { kind: "text", unit: unit.id, apply: (m) => setText(m, node.id, text) };
  }
  const t = rng.pick(model.tokens.filter((x) => x.type === "color"));
  return { kind: "style", unit: unit.id, apply: (m) => styleNode(m, node.id, "color", { t: t.id }) };
}
