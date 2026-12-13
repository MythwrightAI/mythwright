#!/usr/bin/env node
// What the redraw blueprint runs as its steps (session 6), from the project's folder:
//
//   node cli.mjs dependents --dir <layout folder> --entrant <E> --token <id or name> [--all | --scan]
//   node cli.mjs draw --dir <layout folder> --entrant <E> --unit <id or name> --to <folder>
//
// `dependents` prints, as one line of JSON, the units a token's change leaves to draw again: from the graph put
// together as the document is opened (A and C), or for B every unit (`--all`: there is nothing to ask) or those found
// by reading every file for the token's name (`--scan`). `draw` opens the document, draws one unit light and dark
// and writes it out as HTML: the export. Each is a process of its own, so each pays for opening the document.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { LAYOUTS } from "./layouts.mjs";
import { readAll } from "./disk.mjs";
import { build, dependents, render, indexes } from "./graph.mjs";
import { units } from "./model.mjs";

const argv = process.argv.slice(2);
const opt = (name) => {
  const at = argv.indexOf(`--${name}`);
  return at >= 0 ? argv[at + 1] : undefined;
};
const L = LAYOUTS[opt("entrant")];
const dir = opt("dir");

// The library of today lives in `design/` of the project, among its other files.
const read = () => (L.name === "B" ? readAll(dir, "design") : readAll(dir));

if (argv[0] === "dependents") {
  const files = read();
  const { model } = L.parse(files);
  const token = opt("token");
  let found;
  if (argv.includes("--all")) found = { units: new Set(units(model).map((u) => u.id)), visited: 0 };
  else {
    const graph = build(model);
    found = dependents(graph, [{ what: "token", id: token }]);
    if (!L.graph) found.visited += graph.visited;
  }
  console.log(JSON.stringify({ units: [...found.units], visited: found.visited, files_read: files.size }));
} else if (argv[0] === "draw") {
  const files = read();
  const { model } = L.parse(files);
  const unit = units(model).find((u) => u.id === opt("unit") || u.name === opt("unit"));
  if (!unit) {
    console.error(`no unit ${opt("unit")} in ${dir}`);
    process.exit(1);
  }
  const maps = indexes(model);
  const light = render(model, unit, maps, "light");
  const dark = render(model, unit, maps, "dark");
  const to = opt("to");
  mkdirSync(to, { recursive: true });
  writeFileSync(join(to, `${unit.name}.html`), `<!doctype html>\n<div data-theme="light">${light.html}</div>\n<div data-theme="dark">${dark.html}</div>\n`);
  console.log(JSON.stringify({ unit: unit.name, nodes: light.nodes }));
} else {
  console.error("say `dependents` or `draw`");
  process.exit(2);
}
