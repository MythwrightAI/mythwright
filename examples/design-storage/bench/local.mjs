// Sessions 1 to 4, which need no factory: edits, loading and drawing again (1), undo and redo with a person and an
// agent taking turns (2), two branches merged (3), and what each edit leaves in git (4). Each measure is said to `say`
// as one row.

import { join } from "node:path";
import { readFileSync, rmSync } from "node:fs";
import { generate, clone, random, walk, units, problems } from "./model.mjs";
import { LAYOUTS, same } from "./layouts.mjs";
import { build, dependents, recompute } from "./graph.mjs";
import * as E from "./edits.mjs";
import { writeAll, readAll, fresh, save, git, repo, commit, timed } from "./disk.mjs";

const KB = (bytes) => Math.round((bytes / 1024) * 10) / 10;

/// The edits of session 1, picked from the document the same way for every entrant.
export function editsOf(master, seed) {
  const token = E.mostUsedToken(master);
  const comp = E.mostUsedComponent(master);
  const other = master.tokens.find((t) => t.type === "color" && !t.alias && t.id !== token.id);
  const move = E.moveTarget(master, random(seed + 3));
  return {
    "token-value": (m) => E.tokenValue(m, token.id, "#0f766e"),
    "token-rename": (m) => E.tokenRename(m, token.id, `${token.name.split(".")[0]}.brand`),
    "node-move": (m) => E.moveNode(m, move.screen, move.node, move.to, 0),
    "component-edit": (m) => E.styleNode(m, comp.root.id, "background", { t: other.id }),
    "add-screen": (m) => E.addScreen(m, seed + 5),
    "component-rename": (m) => E.renameComponent(m, comp.id, `${comp.name}-renamed`),
  };
}

/// Files under `dir` read only as they are asked for, as an editor opening one screen reads them.
class OnDisk {
  constructor(dir, paths) {
    this.dir = dir;
    this.paths = paths;
    this.bytes = 0;
  }
  keys() {
    return this.paths[Symbol.iterator]();
  }
  get(path) {
    const text = readFileSync(join(this.dir, path), "utf8");
    this.bytes += text.length;
    return text;
  }
  *[Symbol.iterator]() {
    for (const p of this.paths) yield [p, undefined];
  }
}

function restore(dir, files, paths) {
  for (const path of paths) {
    if (files.has(path)) writeAll(dir, new Map([[path, files.get(path)]]));
    else rmSync(join(dir, path), { force: true });
  }
}

export function session1({ size, seed, repeats, out, say, entrants }) {
  const master = generate(size, seed);
  const edits = editsOf(master, seed);
  for (const e of entrants) {
    const L = LAYOUTS[e];
    const dir = fresh(join(out, size, e, "s1"));
    const files = L.files(master);
    writeAll(dir, files);
    let bytes = 0;
    for (const t of files.values()) bytes += t.length;
    say(e, size, 1, "document files", files.size, "files");
    say(e, size, 1, "document size", KB(bytes), "KB");
    const load = timed(repeats, null, () => {
      const { model } = L.parse(readAll(dir));
      if (L.graph) build(model);
      return model;
    });
    say(e, size, 1, "load", load.median, "ms", load);
    const key = e === "B" ? master.screens[0].name : master.screens[0].id;
    let read = [];
    let reader;
    const open = timed(repeats, () => (reader = new OnDisk(dir, [...files.keys()])), (disk) => {
      read = L.lazy(disk, key);
      if (e === "A") JSON.parse(disk.get("document.json"));
    });
    say(e, size, 1, "open one screen", open.median, "ms", open);
    say(e, size, 1, "open one screen: files read", new Set(read).size, "files");
    say(e, size, 1, "open one screen: read", KB(reader.bytes), "KB");
    // The graph A and C keep from opening; B has none to keep.
    const graph = L.graph ? build(master) : null;
    for (const [name, edit] of Object.entries(edits)) {
      let last = { paths: new Set() };
      let wrong = 0;
      const t = timed(
        repeats,
        () => {
          restore(dir, files, last.paths);
          return clone(master);
        },
        (model) => {
          const touched = edit(model);
          const { paths, scanned } = L.pathsOf(model, touched);
          const asked = graph ?? build(model);
          const dep = dependents(asked, touched);
          const nodes = recompute(model, dep.units);
          const wrote = save(dir, L, model, paths);
          last = { paths, scanned, dep, nodes, wrote, model, visited: dep.visited + (graph ? 0 : asked.visited) };
          return last;
        },
      );
      // What the edit wrote is what the layout says the whole document now is: nothing missed, nothing extra.
      const now = readAll(dir);
      const want = L.files(last.model);
      for (const [p, text] of want) if (now.get(p) !== text) wrong++;
      for (const p of now.keys()) if (!want.has(p)) wrong++;
      say(e, size, 1, `${name}: time`, t.median, "ms", t);
      say(e, size, 1, `${name}: files written`, last.wrote.files, "files");
      say(e, size, 1, `${name}: written`, KB(last.wrote.bytes), "KB");
      say(e, size, 1, `${name}: units drawn again`, last.dep.units.size, "units");
      say(e, size, 1, `${name}: nodes drawn again`, last.nodes, "nodes");
      say(e, size, 1, `${name}: nodes looked at to know`, last.visited, "nodes");
      if (last.scanned) say(e, size, 1, `${name}: files read to find who names it`, last.scanned, "files");
      if (wrong) say(e, size, 1, `${name}: files left wrong`, wrong, "files");
      // Back to the document as it was, for the next edit.
      fresh(dir);
      writeAll(dir, files);
    }
  }
}

// --- session 2: undo and redo, a person and an agent in turn ---------------

function entities(model) {
  const all = new Map();
  for (const t of model.tokens) all.set(t.id, t);
  for (const u of units(model)) for (const [n] of walk(u.root)) all.set(n.id, n);
  return all;
}

const FIELDS = ["name", "light", "dark", "props", "style", "binds"];
const eq = (a, b) => JSON.stringify(a) === JSON.stringify(b);

/// Undoing one's own edit at the level of the nodes and fields it changed: each field put back where nobody changed it
/// since, as the program's own undo of a design file does by node id (`design::merged::undone`).
export function nodeUndo(now, before, after, touched) {
  const n = entities(now);
  const b = entities(before);
  const a = entities(after);
  for (const one of touched) {
    const [x, was, made] = [n.get(one.id), b.get(one.id), a.get(one.id)];
    if (!x || !was || !made) continue;
    for (const f of FIELDS) if (eq(x[f], made[f])) x[f] = clone({ v: was[f] }).v;
  }
  return now;
}

export function session2({ size, seed, rounds, out, say, entrants }) {
  const master = generate(size, seed);
  for (const e of entrants) {
    const L = LAYOUTS[e];
    const rng = random(seed * 31 + 2);
    const dir = repo(fresh(join(out, size, e, "s2")));
    const base = L.files(master);
    writeAll(dir, base);
    commit(dir, "base");
    git(dir, "tag", "base");
    const counts = { file: 0, fileRedo: 0, git: 0, gitConflict: 0, node: 0, nodeRedo: 0, sameField: 0, rounds: 0, sameFile: 0 };
    for (let r = 0; r < rounds; r++) {
      const person = E.anyEdit(master, rng);
      const agent = E.anyEdit(master, rng, rng.chance(0.5) ? person.unit : null);
      const m1 = clone(master);
      const pTouched = person.apply(m1);
      const m2 = clone(m1);
      const gTouched = agent.apply(m2);
      const expected = clone(master);
      agent.apply(expected);
      const pPaths = L.pathsOf(m1, pTouched).paths;
      const gPaths = L.pathsOf(m2, gTouched).paths;
      // Both changed the same field of the same thing: what is right to keep is not clear, and the round is left out.
      const clash = pTouched.some((p) => gTouched.some((g) => g.id === p.id)) && person.kind === agent.kind;
      if (clash) {
        counts.sameField++;
        continue;
      }
      counts.rounds++;
      if ([...pPaths].some((p) => gPaths.has(p))) counts.sameFile++;
      const f1 = L.files(m1);
      const f2 = L.files(m2);
      // Undone by putting back the files the person's edit wrote.
      const undoneFiles = new Map(f2);
      for (const p of pPaths) base.has(p) ? undoneFiles.set(p, base.get(p)) : undoneFiles.delete(p);
      const byFile = L.parse(undoneFiles).model;
      if (!same(byFile, expected)) counts.file++;
      const redoneFiles = new Map(undoneFiles);
      for (const p of pPaths) f1.has(p) ? redoneFiles.set(p, f1.get(p)) : redoneFiles.delete(p);
      const redoExpected = clone(expected);
      person.apply(redoExpected);
      if (!same(L.parse(redoneFiles).model, redoExpected)) counts.fileRedo++;
      // Undone by reverting the person's commit in git, the agent's after it.
      git(dir, "reset", "-q", "--hard", "base");
      save(dir, L, m1, pPaths);
      commit(dir, "person");
      save(dir, L, m2, gPaths);
      commit(dir, "agent");
      const reverted = git(dir, "revert", "--no-edit", "HEAD~1");
      if (reverted.code !== 0) {
        counts.gitConflict++;
        git(dir, "revert", "--abort");
      } else if (!same(L.parse(readAll(dir)).model, expected)) counts.git++;
      git(dir, "reset", "-q", "--hard", "base");
      // Undone node by node, as the graph knows them.
      const byNode = nodeUndo(clone(m2), master, m1, pTouched);
      if (!same(byNode, expected)) counts.node++;
      const redone = nodeUndo(clone(byNode), m1, master, pTouched);
      if (!same(redone, redoExpected)) counts.nodeRedo++;
    }
    say(e, size, 2, "rounds", counts.rounds, "rounds");
    say(e, size, 2, "rounds where both wrote one file", counts.sameFile, "rounds");
    say(e, size, 2, "wrong undos, files put back", counts.file, "undos");
    say(e, size, 2, "wrong redos, files put back", counts.fileRedo, "redos");
    say(e, size, 2, "undos git could not revert", counts.gitConflict, "undos");
    say(e, size, 2, "wrong undos, git revert", counts.git, "undos");
    say(e, size, 2, "wrong undos, node by node", counts.node, "undos");
    say(e, size, 2, "wrong redos, node by node", counts.nodeRedo, "redos");
    say(e, size, 2, "rounds left out (same field)", counts.sameField, "rounds");
  }
}

// --- session 3: two branches ----------------------------------------------

function addInstance(model, screenId, compId, seed) {
  const id = E.fresh(model, seed);
  const screen = model.screens.find((s) => s.id === screenId);
  const group = screen.root.children[0];
  const node = { id: id(""), kind: "instance", name: "Added", props: { component: compId, props: { label: "Added" } }, style: {} };
  group.children.push(node);
  return [{ what: "node", id: node.id }, { what: "node", id: group.id }];
}

function scenarios(master, rng, n) {
  const textNodes = (u) => [...walk(u.root)].map(([x]) => x).filter((x) => x.kind === "text" && !x.binds);
  const out = [];
  for (let i = 0; i < n; i++) {
    const [u1, u2] = [rng.pick(master.screens), rng.pick(units(master))];
    const a = rng.pick(textNodes(u1));
    const otherUnit = u2.id === u1.id ? master.components[0] : u2;
    const b = rng.pick(textNodes(otherUnit)) || rng.pick(textNodes(master.screens[0]));
    out.push(["different things", (m) => E.setText(m, a.id, `X ${i}`), (m) => E.setText(m, b.id, `Y ${i}`)]);
    const nodes = textNodes(u1);
    const c = nodes[(nodes.indexOf(a) + 1 + rng.int(nodes.length - 1)) % nodes.length];
    out.push(["same screen, other nodes", (m) => E.setText(m, a.id, `X ${i}`), (m) => E.setText(m, c.id, `Y ${i}`)]);
    out.push(["both add a screen", (m) => E.addScreen(m, 100 + i, 4, `screen-x${i}`), (m) => E.addScreen(m, 200 + i, 4, `screen-y${i}`)]);
    out.push(["both add a screen of one name", (m) => E.addScreen(m, 100 + i), (m) => E.addScreen(m, 200 + i)]);
    out.push(["same node, same field", (m) => E.setText(m, a.id, `X ${i}`), (m) => E.setText(m, a.id, `Y ${i}`)]);
    const comp = rng.pick(master.components);
    const screen = rng.pick(master.screens);
    out.push(["rename beside a new use", (m) => E.renameComponent(m, comp.id, `${comp.name}-b${i}`), (m) => addInstance(m, screen.id, comp.id, 300 + i)]);
  }
  return out;
}

export function session3({ size, seed, trials, out, say, entrants }) {
  const master = generate(size, seed);
  const cases = scenarios(master, random(seed * 17 + 3), trials);
  for (const e of entrants) {
    const L = LAYOUTS[e];
    const dir = repo(fresh(join(out, size, e, "s3")));
    writeAll(dir, L.files(master));
    commit(dir, "base");
    const tally = new Map();
    for (const [name, x, y] of cases) {
      const t = tally.get(name) || { trials: 0, conflicts: 0, files: 0, checks: 0, right: 0 };
      tally.set(name, t);
      t.trials++;
      const mx = clone(master);
      const px = L.pathsOf(mx, x(mx)).paths;
      const my = clone(master);
      const py = L.pathsOf(my, y(my)).paths;
      git(dir, "checkout", "-q", "-B", "x", "main");
      save(dir, L, mx, px);
      commit(dir, "x");
      git(dir, "checkout", "-q", "-B", "y", "main");
      save(dir, L, my, py);
      commit(dir, "y");
      git(dir, "checkout", "-q", "x");
      const merged = git(dir, "merge", "--no-edit", "y");
      if (merged.code !== 0) {
        t.conflicts++;
        t.files += git(dir, "diff", "--name-only", "--diff-filter=U").out.trim().split("\n").filter(Boolean).length;
        git(dir, "merge", "--abort");
      } else {
        const read = L.parse(readAll(dir));
        if (!read.problems.length && !problems(read.model).length) t.checks++;
        const both = clone(master);
        x(both);
        y(both);
        if (same(read.model, both)) t.right++;
      }
      git(dir, "checkout", "-q", "main");
      git(dir, "reset", "-q", "--hard", "main");
    }
    for (const [name, t] of tally) {
      say(e, size, 3, `${name}: merges that conflicted`, t.conflicts, `of ${t.trials}`);
      say(e, size, 3, `${name}: files in conflict`, t.files, "files");
      say(e, size, 3, `${name}: clean merges that check`, t.checks, `of ${t.trials - t.conflicts}`);
      say(e, size, 3, `${name}: clean merges that are both edits`, t.right, `of ${t.trials - t.conflicts}`);
    }
  }
}

// --- session 4: what git keeps ----------------------------------------------

export function session4({ size, seed, edits: count, out, say, entrants }) {
  const master = generate(size, seed);
  const edits = editsOf(master, seed);
  for (const e of entrants) {
    const L = LAYOUTS[e];
    const dir = repo(fresh(join(out, size, e, "s4")));
    writeAll(dir, L.files(master));
    commit(dir, "base");
    for (const [name, edit] of Object.entries(edits)) {
      const m = clone(master);
      const touched = edit(m);
      const { paths } = L.pathsOf(m, touched);
      save(dir, L, m, paths);
      git(dir, "add", "-A");
      const numstat = git(dir, "diff", "--cached", "--numstat", "-M").out.trim().split("\n").filter(Boolean);
      const lines = numstat.reduce((sum, line) => sum + (Number(line.split("\t")[0]) || 0) + (Number(line.split("\t")[1]) || 0), 0);
      const hunks = (git(dir, "diff", "--cached", "-M").out.match(/^@@/gm) || []).length;
      // A diff reads well where each path it changes names what changed: a unit by its name or id, or the tokens.
      const things = touched.map((t) => {
        if (t.what === "token") return ["tokens"];
        const unit = units(m).find((u) => u.id === t.id || [...walk(u.root)].some(([n]) => n.id === t.id));
        return unit ? [unit.id, unit.name, t.was].filter(Boolean) : ["canvas", "pages/"];
      });
      const changed = numstat.map((l) => l.split("\t")[2]);
      const named = changed.length > 0 && changed.every((p) => things.some((keys) => keys.some((k) => p.includes(k)))) ? 1 : 0;
      say(e, size, 4, `${name}: diff lines`, lines, "lines");
      say(e, size, 4, `${name}: diff hunks`, hunks, "hunks");
      say(e, size, 4, `${name}: paths name what changed`, named, "yes=1");
      git(dir, "reset", "-q", "--hard", "main");
      git(dir, "clean", "-qfd");
    }
    // A session of edits, each a commit, and what the repository holds after it.
    const rng = random(seed * 13 + 4);
    const m = clone(master);
    let written = 0;
    for (let i = 0; i < count; i++) {
      const roll = rng.next();
      let touched;
      if (roll < 0.03) touched = E.addScreen(m, 1000 + i, 2);
      else if (roll < 0.05) {
        const c = rng.pick(m.components);
        touched = E.renameComponent(m, c.id, `${c.name.replace(/-r\d+$/, "")}-r${i}`);
      } else if (roll < 0.15) {
        const c = rng.pick(m.components);
        touched = E.restyle(m, c.id, rng.pick(m.tokens.filter((t) => t.type === "color")).id, rng.pick(m.tokens.filter((t) => t.name.startsWith("space."))).id);
      } else if (roll < 0.25) {
        const t = E.moveTarget(m, rng);
        touched = E.moveNode(m, t.screen, t.node, t.to, rng.int(3));
      } else touched = E.anyEdit(m, rng).apply(m);
      const { paths } = L.pathsOf(m, touched);
      written += save(dir, L, m, paths).bytes;
      commit(dir, `edit ${i}`);
    }
    const objects = (text) => Object.fromEntries(text.trim().split("\n").map((l) => l.split(": ")).map(([k, v]) => [k, Number(v)]));
    const loose = objects(git(dir, "count-objects", "-v").out);
    git(dir, "gc", "-q", "--aggressive", "--prune=now");
    const packed = objects(git(dir, "count-objects", "-v").out);
    say(e, size, 4, `${count} edits: written`, KB(written), "KB");
    say(e, size, 4, `${count} edits: repository, loose`, loose.size, "KB");
    say(e, size, 4, `${count} edits: repository, packed`, packed["size-pack"], "KB");
    const read = L.parse(readAll(dir));
    say(e, size, 4, `${count} edits: document checks after`, read.problems.length + problems(read.model).length === 0 && same(read.model, m) ? 1 : 0, "yes=1");
  }
}
