#!/usr/bin/env node
// The experiment, run: `node bench/run.mjs [--sessions 1,2,3,4,5,6,7] [--sizes page,app,large] [--entrants A,B,C1,C2,C3]
// [--repeats N] [--seed N] [--out DIR] [--project NAME] [--emit] [--run ID] [--restart COMMAND]`.
//
// Sessions 1 to 4 need nothing but Node and git. Sessions 5 to 7 need a factory, reached through `mw` (`MW` names
// another command), and a project of it to work in (`--project`). With `--emit` each measure is said as
// `design-storage.measured`, for the pipeline of `design-storage.toml` to make a row of. Whatever is said is also kept
// in `<out>/results.json`, which `report.mjs` makes tables of.

import { mkdirSync, writeFileSync, existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { tmpdir } from "node:os";
import { session1, session2, session3, session4 } from "./local.mjs";
import { ENTRANTS } from "./layouts.mjs";
import { emit, cleanup } from "./factory.mjs";

function args(argv) {
  const out = {};
  for (let i = 0; i < argv.length; i++) {
    const word = argv[i];
    if (!word.startsWith("--")) continue;
    const key = word.slice(2);
    const value = argv[i + 1] && !argv[i + 1].startsWith("--") ? argv[++i] : true;
    out[key] = value;
  }
  return out;
}

const given = args(process.argv.slice(2));
const list = (value, all) => (value && value !== true ? String(value).split(",") : all);
const run = given.run && given.run !== true ? String(given.run) : new Date().toISOString().replace(/[-:]/g, "").slice(0, 13);
const sessions = list(given.sessions, ["1", "2", "3", "4"]).map(Number);
const sizes = list(given.sizes, ["page", "app", "large"]);
const entrants = list(given.entrants, ENTRANTS);
const seed = Number(given.seed || 1);
const out = resolve(given.out && given.out !== true ? String(given.out) : join(tmpdir(), `design-storage-${run}`));
mkdirSync(out, { recursive: true });
const resultsFile = join(out, "results.json");
const rows = existsSync(resultsFile) ? JSON.parse(readFileSync(resultsFile, "utf8")) : [];
let unsaid = 0;

function say(entrant, size, session, measure, value, unit, timing) {
  const row = { run, entrant, size, session, measure, value: Math.round(value * 1000) / 1000, unit };
  if (timing?.note) row.note = timing.note;
  if (timing && typeof timing.min === "number") {
    row.repeats = timing.repeats ?? repeatsFor(size);
    row.spread = Math.round(timing.spread * 100) / 100;
    row.fastest = Math.round(timing.min * 1000) / 1000;
  }
  row.row = `${run}/${entrant}/${size}/${session}/${measure}`;
  row.title = `${entrant} · ${size} · ${measure}`;
  const at = rows.findIndex((r) => r.row === row.row);
  if (at >= 0) rows[at] = row;
  else rows.push(row);
  if (given.emit && !emit("design-storage.measured", { ...row, project: given.project })) unsaid++;
  const said = unit === "ms" ? `${row.value} ms (±${Math.round((row.spread || 0) * 50)}%)` : `${row.value} ${unit}`;
  console.log(`${String(session).padEnd(2)}${entrant.padEnd(3)} ${size.padEnd(6)} ${measure}: ${said}`);
}

function repeatsFor(size) {
  if (given.repeats && given.repeats !== true) return Number(given.repeats);
  return size === "large" ? 5 : 9;
}

const context = (size) => ({ size, seed, out, say, entrants, repeats: repeatsFor(size) });

try {
  if (given.prepare) {
    const { prepare } = await import("./daemon.mjs");
    const dir = resolve(String(given.prepare));
    prepare(dir, seed);
    console.log(`the document is in ${dir}, each layout committed; make it a project with \`mw project create <name> --path ${dir}\``);
    process.exit(0);
  }
  for (const size of sizes) {
    if (sessions.includes(1)) session1(context(size));
    if (sessions.includes(2)) session2({ ...context(size), rounds: size === "large" ? 30 : 60 });
    if (sessions.includes(3)) session3({ ...context(size), trials: size === "large" ? 6 : 12 });
    if (sessions.includes(4)) session4({ ...context(size), edits: Number(given.edits || 500) });
  }
  if (sessions.some((s) => s >= 5) && !given.prepare) {
    const project = given.project && given.project !== true ? String(given.project) : null;
    if (!project) throw new Error("sessions 5 to 7 work in a project of the factory: say which with `--project <name>`");
    const { factorySessions } = await import("./daemon.mjs");
    await factorySessions({ sessions, project, seed, out, say, entrants, run, restart: given.restart, given });
  }
} finally {
  writeFileSync(resultsFile, JSON.stringify(rows, null, 1) + "\n");
  cleanup();
  console.log(`\n${rows.length} measures kept in ${resultsFile}${unsaid ? `; ${unsaid} could not be said to the factory` : ""}`);
}
