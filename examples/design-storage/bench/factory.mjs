// Speaking to the factory the experiment runs in, through `mw` and nothing else. Which program and which factory are
// the environment's: `MW` (the command, `mw` unless said) and whatever it reads (`MW_URL`, `MW_TOKEN`). The experiment
// never chooses an address itself.

import { spawnSync } from "node:child_process";
import { writeFileSync, mkdtempSync, rmSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const program = () => (process.env.MW || "mw").split(" ");

export function mw(args, { input, json = false, ok = true, env } = {}) {
  const [cmd, ...pre] = program();
  const all = [...pre, ...(json ? ["--json"] : []), ...args];
  const ran = spawnSync(cmd, all, { input, encoding: "utf8", maxBuffer: 256 * 1024 * 1024, env: env ? { ...process.env, ...env } : process.env });
  if (ok && ran.status !== 0) {
    throw new Error(`\`mw ${args.slice(0, 4).join(" ")}\` failed (${ran.status}): ${(ran.stderr || ran.stdout || "").trim().slice(0, 600)}`);
  }
  if (!json) return { code: ran.status, out: ran.stdout, err: ran.stderr };
  try {
    return JSON.parse(ran.stdout);
  } catch {
    return { code: ran.status, out: ran.stdout, err: ran.stderr };
  }
}

export function present() {
  const [cmd, ...pre] = program();
  const ran = spawnSync(cmd, [...pre, "status"], { encoding: "utf8" });
  return ran.status === 0;
}

let scratch = null;
function scratchFile(text) {
  scratch ??= mkdtempSync(join(tmpdir(), "design-storage-"));
  const path = join(scratch, `f${Math.random().toString(36).slice(2)}.json`);
  writeFileSync(path, text);
  return path;
}

export function cleanup() {
  if (scratch) rmSync(scratch, { recursive: true, force: true });
  scratch = null;
}

/// A file of the project written through the daemon's file route: checked there where it is a design file, and kept in
/// the design's history. A refusal is given back as its sentence, not thrown.
export function writeFile(project, path, text) {
  const from = scratchFile(text);
  const ran = mw(["file", "write", project, path, "--from", from], { ok: false });
  rmSync(from, { force: true });
  return ran.code === 0 ? null : (ran.err || ran.out).trim();
}

export function readFile(project, path) {
  const ran = mw(["file", "read", project, path], { ok: false });
  return ran.code === 0 ? ran.out : null;
}

export function removeFile(project, path) {
  return mw(["file", "remove", project, path], { ok: false }).code === 0;
}

/// Says one measurement, as the pipeline that fills the `design-storage` table hears it: with the key in the file
/// `DESIGN_STORAGE_KEY` names (one that may say `design-storage.measured` and nothing else), or as whoever is signed in.
export function emit(topic, data) {
  const file = process.env.DESIGN_STORAGE_KEY;
  const env = file ? { MW_TOKEN: readFileSync(file, "utf8").trim() } : undefined;
  return mw(["emit", topic, "--from", "design-storage", "--data", JSON.stringify(data)], { ok: false, env }).code === 0;
}
