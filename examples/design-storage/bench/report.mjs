#!/usr/bin/env node
// The measures of a run as tables, a table per session and size, an entrant a column:
// `node bench/report.mjs <results.json> [--run ID]`. Markdown, for `RESULTS.md` or a page of the factory.

import { readFileSync } from "node:fs";
import { ENTRANTS } from "./layouts.mjs";

const [file, ...rest] = process.argv.slice(2);
const only = rest.includes("--run") ? rest[rest.indexOf("--run") + 1] : null;
const rows = JSON.parse(readFileSync(file, "utf8")).filter((r) => !only || r.run === only);
const TITLES = {
  1: "Edits, opening and drawing again",
  2: "Undo and redo, a person and an agent in turn",
  3: "Two branches merged",
  4: "What git keeps",
  5: "A change of several files, the daemon stopped and started part way",
  6: "A token changed, and a blueprint draws again what depends on it",
  7: "Agents given the tasks as cards",
};

function cell(r) {
  if (!r) return "";
  const value = Number.isInteger(r.value) ? String(r.value) : r.value < 10 ? r.value.toFixed(2) : r.value.toFixed(0);
  if (r.unit === "ms" && r.spread != null) return `${value} (±${Math.round(r.spread * 50)}%)`;
  if (r.unit.startsWith("of ")) return `${value} ${r.unit}`;
  return value;
}

const out = [];
for (const session of [...new Set(rows.map((r) => r.session))].sort()) {
  for (const size of ["page", "app", "large"]) {
    const these = rows.filter((r) => r.session === session && r.size === size);
    if (!these.length) continue;
    const entrants = ENTRANTS.filter((e) => these.some((r) => r.entrant === e));
    out.push(`### ${session}. ${TITLES[session]} (${size})`, "");
    out.push(`| Measure | Unit | ${entrants.join(" | ")} |`, `|---|---|${entrants.map(() => "---:").join("|")}|`);
    for (const measure of [...new Set(these.map((r) => r.measure))]) {
      const said = these.find((r) => r.measure === measure).unit;
      const unit = said.startsWith("of ") ? "of trials" : said;
      out.push(`| ${measure} | ${unit} | ${entrants.map((e) => cell(these.find((r) => r.entrant === e && r.measure === measure))).join(" | ")} |`);
    }
    out.push("");
  }
}
console.log(out.join("\n"));
