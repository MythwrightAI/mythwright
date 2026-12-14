// Files on disk, git, and timing: what the sessions that need no factory stand on.

import { mkdirSync, readFileSync, writeFileSync, rmSync, readdirSync, statSync, existsSync } from "node:fs";
import { join, dirname } from "node:path";
import { spawnSync } from "node:child_process";

export function writeAll(dir, files) {
  for (const [path, text] of files) {
    mkdirSync(dirname(join(dir, path)), { recursive: true });
    writeFileSync(join(dir, path), text);
  }
}

/// Every file under `dir`, by its path from there; `.git` and `.pending` left out.
export function readAll(dir, within = "") {
  const out = new Map();
  if (!existsSync(join(dir, within))) return out;
  for (const name of readdirSync(join(dir, within))) {
    if (name === ".git" || name === ".pending") continue;
    const path = within ? `${within}/${name}` : name;
    if (statSync(join(dir, path)).isDirectory()) for (const [p, t] of readAll(dir, path)) out.set(p, t);
    else out.set(path, readFileSync(join(dir, path), "utf8"));
  }
  return out;
}

export function fresh(dir) {
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  return dir;
}

/// The paths an edit touched written from the files of the model as it is now; one the model no longer has, removed.
export function save(dir, layout, model, paths) {
  const texts = layout.files(model, paths);
  let bytes = 0;
  for (const path of paths) {
    const full = join(dir, path);
    if (texts.has(path)) {
      mkdirSync(dirname(full), { recursive: true });
      writeFileSync(full, texts.get(path));
      bytes += texts.get(path).length;
    } else rmSync(full, { force: true });
  }
  return { files: paths.size, bytes };
}

export function git(dir, ...args) {
  const ran = spawnSync("git", args, { cwd: dir, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 });
  return { code: ran.status, out: ran.stdout, err: ran.stderr };
}

/// A repository of its own, with a name and an address that are nobody's, so a commit never takes the machine's.
export function repo(dir) {
  git(dir, "init", "-q", "-b", "main");
  git(dir, "config", "user.name", "design-storage");
  git(dir, "config", "user.email", "design-storage@example.invalid");
  git(dir, "config", "commit.gpgsign", "false");
  git(dir, "config", "gc.auto", "0");
  git(dir, "config", "core.autocrlf", "false");
  return dir;
}

export function commit(dir, message) {
  git(dir, "add", "-A");
  return git(dir, "commit", "-q", "--allow-empty", "-m", message);
}

export const now = () => Number(process.hrtime.bigint()) / 1e6;

/// The middle of `n` timings of `act` (each after `prepare`), and how far apart the fastest and slowest were.
export function timed(n, prepare, act) {
  const times = [];
  let last;
  for (let i = 0; i < n; i++) {
    const state = prepare ? prepare(i) : undefined;
    const began = now();
    last = act(state, i);
    times.push(now() - began);
  }
  times.sort((a, b) => a - b);
  const median = times[Math.floor(times.length / 2)];
  return { median, min: times[0], max: times[times.length - 1], spread: median ? (times[times.length - 1] - times[0]) / median : 0, last };
}
