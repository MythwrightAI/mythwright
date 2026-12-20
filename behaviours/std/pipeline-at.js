// std/pipeline-at: says that a row of a project's `triggers` is due, at
// the time of day it says with its zone (`02:00 Europe/Zagreb`). Started
// for each such row by `std/pipeline`, which hears it and runs the row's
// pipeline. A time that came while the factory was stopped is said once,
// as it is back. What `blueprints/std/pipeline-at.bp` did, as a blueprint.
//
// That the time came is the factory's own saying (`triggers.due`), and not
// an event whoever applied what started this says: no `emit` is asked of
// them for it (4, card 1573). 3 said it with `emit`, which a key without
// `emit:pipeline.due` was refused as the row came due, and nobody was told.

var meta = {
  name: "std/pipeline-at",
  process_name: "At ${params.at}",
  version: "4",
  description: "Says that a row of a project's triggers is due at the time of day it names, for its pipeline to run.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project whose pipelines these are." },
    { name: "row", label: "Row", kind: "text", sentence: "The row, by its id." },
    { name: "at", label: "Time of day", kind: "text", sentence: "The time of day with its zone, as `02:00 Europe/Zagreb`." },
  ],
  hears: [{ name: "came", at: "${params.at}" }],
  does: ["triggers.due"],
  ends: ["done"],
  cases: [
    {
      name: "its time came",
      view: { about: { project: "shop", row: "r1", at: "02:00 UTC" }, heard: { topic: "time.came", data: { at: "x" } } },
      answer: { do: [{ key: "due", do: "triggers.due", with: { project: "shop", row: "r1", at: "x" } }] },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var heard = view.heard || {};
  if (!heard.topic) return { end: "done", said: {} };
  var due = { key: "due", do: "triggers.due", with: {
    project: about.project, row: about.row, at: (heard.data || {}).at,
  } };
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") return { do: [due] };
  if (done.status !== "ended") return { do: [due, { key: "due-failed", do: "fail", with: { message: done.why || "" } }] };
  return { end: "done", said: {} };
}
