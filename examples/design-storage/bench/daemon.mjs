// Sessions 5 to 7, which run in a factory: a change of several files landed with the daemon stopped and started part
// way (5), a token's dependents drawn again by a blueprint (6), and agents given tasks as cards (7).
//
// They work in a project whose folder is the experiment's own (`prepare`, then `mw project create <name> --path`):
// what is changed goes through the daemon (`mw file write`, the experiment's blueprints), and what is read to judge it
// is read from the folder.

import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { spawn } from "node:child_process";
import { existsSync, readFileSync, writeFileSync, mkdirSync, readdirSync, copyFileSync } from "node:fs";
import { generate, clone, units, problems } from "./model.mjs";
import { LAYOUTS, ENTRANTS, same, library } from "./layouts.mjs";
import * as E from "./edits.mjs";
import { writeAll, readAll, repo, commit, git, now } from "./disk.mjs";
import { mw, present, writeFile, removeFile } from "./factory.mjs";
import { cards } from "./cards.mjs";

const BENCH = dirname(fileURLToPath(import.meta.url));
const SIZE = "app";
const TOOLS = "tools/design-storage";
const sleep = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);

export const prefixOf = (e) => (e === "B" ? "" : `layouts/${e}/`);
export const readLayout = (dir, e) => (e === "B" ? readAll(dir, "design") : readAll(join(dir, "layouts", e)));

const FORMAT = {
  A: "One file, `document.json`: every token, page, component, screen and node is an entry of `nodes` by its stable id, and every link between them is a line of `edges`, `[from, kind, to]`: `root`, `child` (in order), `instance` (an instance's component), `alias` (a token standing for another), `style:<property>` (a style that names a token). `registry` says what each kind holds.",
  B: "The program's own design library in `design/` of the project: `tokens.json` (groups of tokens, light value in `$value`, dark in `$extensions.modes.dark`), `components/<name>.json`, `screens/<name>.json`, `canvas.json` (where each is laid out). A style names a token by its name, `{color.accent}`; an instance names its component by its name. A renamed component's file is renamed with it, and every file that names it changes.",
  C1: "A graph across files, a file per component or screen: `tokens.json` (tokens by stable id), `components/<id>.json`, `screens/<id>.json`, `pages/<id>.json`. A style names a token by id (`@color-accent-k3f9`); an instance names its component by id (`@button-1-x7pq`). A file's name is the id the thing was given when made, and never changes; its `name` inside may.",
  C2: "As C1, but a screen is a folder, `screens/<id>/`: `screen.json` holds the screen and its top frame, which lists its layer groups by id (`@n2f`), and each group is a file of its own, `<group id>.json`.",
  C3: "As C1, but a file per page, `pages/<id>.json`, holding every screen or component laid out on that page (`things`), and `tokens.json`.",
};

/// The experiment's folder made ready for a project: each layout of the app-sized document, committed.
export function prepare(dir, seed) {
  const master = generate(SIZE, seed);
  mkdirSync(dir, { recursive: true });
  if (!existsSync(join(dir, ".git"))) repo(dir);
  for (const e of ENTRANTS) {
    const files = LAYOUTS[e].files(master);
    writeAll(e === "B" ? dir : join(dir, "layouts", e), files);
  }
  const notes = ["# The layouts of the design-storage experiment", "", "The same document kept five ways. Each paragraph says how one is kept.", ""];
  for (const e of ENTRANTS) notes.push(`- **${e}** (${e === "B" ? "`design/`" : `\`layouts/${e}/\``}): ${FORMAT[e]}`, "");
  writeFileSync(join(dir, "LAYOUTS.md"), notes.join("\n"));
  // The programs a blueprint's step runs are copied into the folder: a step's command is walled, and shown its
  // project's folder, not wherever the experiment was checked out.
  mkdirSync(join(dir, TOOLS), { recursive: true });
  for (const name of readdirSync(BENCH)) if (name.endsWith(".mjs")) copyFileSync(join(BENCH, name), join(dir, TOOLS, name));
  writeFileSync(join(dir, ".gitignore"), `.pending/\nexports/\n${TOOLS}/\n`);
  commit(dir, "The design-storage experiment's document, in each layout");
  return master;
}

function restartDaemon(restart) {
  const began = now();
  mw(["down"], { ok: false });
  for (let i = 0; i < 300 && present(); i++) sleep(200);
  const child = spawn(restart, { shell: true, detached: true, stdio: "ignore" });
  child.unref();
  for (let i = 0; i < 600 && !present(); i++) sleep(200);
  if (!present()) throw new Error(`the daemon did not answer again after \`${restart}\``);
  return now() - began;
}

/// The number of the last thing that happened, and everything after one such number, as the factory recorded them.
function lastSeq() {
  const lines = mw(["events", "--limit", "1"], { json: true, ok: false });
  return typeof lines.seq === "number" ? lines.seq : 0;
}

function eventsSince(seq) {
  // The watcher says a file changed a moment after it did.
  sleep(1500);
  const ran = mw(["--json", "events", "--limit", "20000"], { ok: false });
  return ran.out.split("\n").filter(Boolean).map((line) => JSON.parse(line)).filter((e) => e.seq > seq);
}

function runOf(id) {
  return mw(["run", id], { json: true });
}

function waitRun(id, until, ms = 600000) {
  const began = now();
  for (;;) {
    const run = runOf(id);
    if (until(run)) return run;
    if (now() - began > ms) throw new Error(`run ${id} did not come to what was waited for in ${ms / 1000} s`);
    sleep(150);
  }
}

const ended = (run) => run && run.status && run.status !== "running" && run.finished;

/// A document as a reader finds it part way: as it was, as it will be, or some of each.
function classify(files, e, before, after) {
  const read = LAYOUTS[e].parse(files);
  const checks = read.problems.length + problems(read.model).length === 0 ? 1 : 0;
  const state = same(read.model, before) ? "as it was" : same(read.model, after) ? "as it will be" : "some of each";
  return { state, checks };
}

/// Under a change that is bound, a reader that finds its intent not yet done reads the staged files in place of those
/// they replace: the experiment's stand-in for a change that lands whole.
function boundReader(dir, e, rid) {
  const files = readLayout(dir, e);
  const intent = join(dir, ".pending", `${rid}.intent.json`);
  if (!existsSync(intent)) return files;
  const said = JSON.parse(readFileSync(intent, "utf8"));
  if (said.done) return files;
  const pre = prefixOf(e);
  for (const path of said.files) files.set(path.slice(pre.length), readFileSync(join(dir, said.staged, path), "utf8"));
  for (const path of said.removed) files.delete(path.slice(pre.length));
  return files;
}

// The library's files land in an order each of which checks: tokens, then components as they were made (a nested one
// first), then screens, then the canvas.
function landingOrder(e, model, paths) {
  if (e !== "B") return [...paths].sort();
  const rank = new Map(model.components.map((c, i) => [`design/components/${c.name}.json`, i]));
  const key = (p) => (p.endsWith("tokens.json") ? [0, 0] : p.includes("/components/") ? [1, rank.get(p) ?? 999] : p.includes("/screens/") ? [2, 0] : [3, 0]);
  return [...paths].sort((a, b) => key(a)[0] - key(b)[0] || key(a)[1] - key(b)[1] || (a < b ? -1 : 1));
}

function put(project, e, model, paths) {
  const L = LAYOUTS[e];
  const texts = L.files(model, new Set(paths));
  const refused = [];
  for (const p of landingOrder(e, model, paths)) {
    if (texts.has(p)) {
      const why = writeFile(project, prefixOf(e) + p, texts.get(p));
      if (why) refused.push(`${p}: ${why}`);
    }
  }
  for (const p of paths) if (!texts.has(p)) removeFile(project, prefixOf(e) + p);
  return refused;
}

// `search` is what B, with no graph, reads to know the files: every file for a name (`scan`), every screen for the
// instances of a component (`all`), or nothing where the files are named (`none`).
function landCase(ctx, e, name, before, after, touched, mode, search) {
  const { project, dir, restart, say, run } = ctx;
  const L = LAYOUTS[e];
  const { paths, scanned } = L.pathsOf(after, touched);
  const pre = prefixOf(e);
  const rid = `${run}-${e}-${name}-${mode}`.replace(/[^a-zA-Z0-9-]/g, "-");
  const texts = L.files(after, paths);
  const order = landingOrder(e, after, [...texts.keys()]);
  const removed = [...paths].filter((p) => !texts.has(p));
  const label = `${name}, ${mode}`;
  say(e, SIZE, 5, `${label}: files the change spans`, paths.size, "files");
  say(e, SIZE, 5, `${label}: told from the graph which files`, L.graph ? 1 : 0, "yes=1");
  say(e, SIZE, 5, `${label}: files read to know which`, L.graph ? 0 : search === "scan" ? scanned : search === "all" ? before.screens.length : 0, "files");
  for (const p of order) writeFile(project, `.pending/${rid}/${pre}${p}`, texts.get(p));
  const intent = mode === "bound" ? `.pending/${rid}.intent.json` : "";
  if (intent) writeFile(project, intent, JSON.stringify({ run: rid, staged: `.pending/${rid}/`, files: order.map((p) => pre + p), removed: removed.map((p) => pre + p), done: false }));
  const files = order.map((p) => ({ path: pre + p, from: `.pending/${rid}/${pre}${p}` }));
  const pause = restart && files.length > 1 ? Math.floor(files.length / 2) : 0;
  const seq = lastSeq();
  const applied = mw(["apply", "design-storage-land", "--project", project, "--key", `ds-${rid}`, "--no-wait",
    "--param", `project=${project}`, "--param", `via=${e === "B" ? "land" : "write"}`, "--param", `pause_after=${pause}`,
    "--param", `intent=${intent}`, "--param", `files=${JSON.stringify(files)}`], { json: true });
  if (!applied.run) throw new Error(`the land blueprint was not started: ${JSON.stringify(applied).slice(0, 300)}`);
  let restarted = 0;
  if (pause) {
    waitRun(applied.run, (r) => (r.steps || []).some((s) => s.decided?.key === "pause") || ended(r));
    const seen = classify(readLayout(dir, e), e, before, after);
    say(e, SIZE, 5, `${label}: a reader part way, the files as they are`, seen.state === "some of each" ? 1 : 0, "mixed=1");
    say(e, SIZE, 5, `${label}: a reader part way, that checks`, seen.checks, "yes=1");
    restarted = restartDaemon(restart);
    if (mode === "bound") {
      const bound = classify(boundReader(dir, e, rid), e, before, after);
      say(e, SIZE, 5, `${label}: a reader part way, honouring the intent`, bound.state === "some of each" ? 1 : 0, "mixed=1");
    }
    mw(["emit", "design-storage.go", "--from", "design-storage", "--data", JSON.stringify({ run: rid, project })]);
  }
  const finished = waitRun(applied.run, ended);
  for (const p of removed) removeFile(project, pre + p);
  const end = classify(readLayout(dir, e), e, before, after);
  const puts = (finished.steps || []).filter((s) => String(s.decided?.key).startsWith("put-"));
  say(e, SIZE, 5, `${label}: the run ended`, finished.status === "ok" ? 1 : 0, "ok=1");
  say(e, SIZE, 5, `${label}: whole at the end`, end.state === "as it will be" ? 1 : 0, "yes=1");
  say(e, SIZE, 5, `${label}: file steps`, puts.length, "steps");
  say(e, SIZE, 5, `${label}: steps run again after the restart`, (finished.steps || []).filter((s) => s.attempt > 1).length, "steps");
  const changed = new Set(eventsSince(seq).filter((x) => x.topic === "project.file.changed" && order.some((p) => x.data?.path === pre + p)).map((x) => x.data.path));
  say(e, SIZE, 5, `${label}: files whose change the factory recorded as its own event`, changed.size, `of ${order.length}`);
  if (e === "B") {
    const history = mw(["api", "GET", `/api/projects/${project}/design/history`], { json: true });
    const mine = (history.changes || []).filter((c) => c.through === applied.instance);
    say(e, SIZE, 5, `${label}: changes kept in the design's history through the run`, mine.length, "changes");
  }
  say(e, SIZE, 5, `${label}: file steps, time`, puts.reduce((sum, x) => sum + (x.finished || 0) - (x.started || x.finished || 0), 0), "ms");
  say(e, SIZE, 5, `${label}: the daemon stopped and started again`, restarted, "ms");
  // Back to the document as it was, for the next case.
  const refused = put(project, e, before, [...paths]);
  if (refused.length) say(e, SIZE, 5, `${label}: files that would not go back`, refused.length, "files");
}

function session5(ctx, master) {
  for (const e of ctx.entrants) {
    const comp = E.mostUsedComponent(master, 4);
    const screens = E.screensUsing(master, comp.id, 4);
    const other = master.components.find((c) => c.id !== comp.id);
    const cases = [
      ["rename", (m) => E.renameComponent(m, comp.id, `${comp.name}-renamed`), "scan"],
      ["swap", (m) => E.swapInstances(m, comp.id, other.id, screens), "all"],
    ];
    for (const [name, edit, search] of cases) {
      const after = clone(master);
      const touched = edit(after);
      const spans = LAYOUTS[e].pathsOf(after, touched).paths.size;
      for (const mode of spans > 1 ? ["unbound", "bound"] : ["one file"]) landCase(ctx, e, name, master, after, touched, mode, search);
    }
    const sweep = clone(master);
    const colour = master.tokens.find((t) => t.name === "color.surface-raised").id;
    const space = master.tokens.find((t) => t.name === "space.4").id;
    const touched = sweep.components.slice(0, 40).flatMap((c) => E.restyle(sweep, c.id, colour, space));
    landCase(ctx, e, "sweep of 40", master, sweep, touched, "each its own", "none");
  }
}

function session6(ctx, master) {
  const { project, dir, say, run } = ctx;
  const token = E.mostUsedToken(master);
  for (const e of ctx.entrants) {
    const L = LAYOUTS[e];
    const after = clone(master);
    const touched = E.tokenValue(after, token.id, "#0f766e");
    const [file] = L.pathsOf(after, touched).paths;
    writeFile(ctx.project, prefixOf(e) + file, L.files(after, new Set([file])).get(file));
    for (const ask of e === "B" ? ["all", "scan"] : ["graph"]) {
      const key = `redraw-${run}-${e}-${ask}`.replace(/[^a-zA-Z0-9-]/g, "-");
      const label = e === "B" ? (ask === "all" ? "draws every unit" : "reads every file to find") : "asks the graph";
      const seq = lastSeq();
      const applied = mw(["apply", "design-storage-redraw", "--project", project, "--key", key, "--no-wait",
        "--param", `entrant=${e}`, "--param", `layout=${e === "B" ? "." : `layouts/${e}`}`, "--param", `token=${e === "B" ? token.name : token.id}`,
        "--param", `ask=${ask}`, "--param", `bench=${TOOLS}`, "--param", `node=${process.execPath}`, "--param", `to=exports/${run}/${ask}`], { json: true });
      const done = waitRun(applied.run, ended);
      const steps = done.steps || [];
      const draws = steps.filter((s) => String(s.decided?.key).startsWith("draw-"));
      const happened = eventsSince(seq);
      const files = happened.filter((x) => x.topic === "project.file.changed" && String(x.data?.path).startsWith(`exports/${run}/${ask}/`));
      say(e, SIZE, 6, `${label}: events recorded, the run's own`, happened.filter((x) => JSON.stringify(x).includes(applied.instance)).length, "events");
      say(e, SIZE, 6, `${label}: events recorded, files written`, files.length, "events");
      say(e, SIZE, 6, `${label}: the run ended`, done.status === "ok" ? 1 : 0, "ok=1");
      say(e, SIZE, 6, `${label}: units drawn and exported`, draws.length, "units");
      say(e, SIZE, 6, `${label}: steps`, steps.length, "steps");
      say(e, SIZE, 6, `${label}: time`, done.finished - done.started, "ms");
      say(e, SIZE, 6, `${label}: step time, all steps together`, steps.reduce((sum, s) => sum + ((s.finished || 0) - (s.started || s.finished || 0)), 0), "ms");
      const exported = readAll(join(dir, "exports", run, ask, e));
      say(e, SIZE, 6, `${label}: files exported`, exported.size, "files");
    }
    put(project, e, master, [file]);
  }
}

export async function factorySessions({ sessions, project, seed, out, say, entrants, run, restart, given }) {
  const dir = resolve(String(given.folder || ""));
  if (!given.folder || given.folder === true || !existsSync(join(dir, ".git"))) {
    throw new Error("sessions 5 to 7 need the project's folder (`--folder <dir>`), made by `node bench/run.mjs --prepare <dir>`");
  }
  const master = generate(SIZE, seed);
  const ctx = { project, dir, restart: restart && restart !== true ? String(restart) : null, say, run, entrants, out, given };
  if (sessions.includes(5)) session5(ctx, master);
  if (sessions.includes(6)) session6(ctx, master);
  if (sessions.includes(7)) await cards(ctx, master, { prefixOf, readLayout, FORMAT, git, SIZE, library, sleep });
}
