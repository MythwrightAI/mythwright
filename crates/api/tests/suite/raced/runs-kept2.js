// std/runs-kept: keeps a project's runs, or the runs of nobody's: each
// night, at the time of day it is given with its zone (`03:00
// Europe/Zagreb`), it packs the runs that ended before the days the
// project keeps them whole into its archive (`runs.pack`), for at most so
// many minutes; what is left is packed the next night. A night that came
// while the factory was stopped is packed once, as it is back. Then it
// deletes, through the Trash, the packed runs that ended before the days
// the project keeps them (`runs.delete`, a year unless said), but those
// something live still needs, and none before the day the factory said
// it would first (version 2; an instance begun under 1 goes on as 2).
//
// Applied by each project's conductor, as itself, at the top under the
// key `runs-kept`, with what the project's `runs` settings say (and the
// factory's by its own conductor): nobody else applies it, and
// `runs.pack` and `runs.delete` are refused to anything else. Its own runs are packed the
// same way.

var meta = {
  name: "std/runs-kept",
  process_name: "Keeps the runs of ${params.project ? params.project : 'the factory'}",
  version: "2",
  description: "Packs the runs that ended before the days a project keeps them whole into its archive, each night at its time of day, then deletes through the Trash those that ended before the days it keeps them.",
  labels: ["keeper"],
  takes: [
    { name: "project", kind: "text", default: "", sentence: "The project whose runs it keeps, by its id; empty for the runs of nobody's." },
    { name: "at", kind: "text", default: "03:00 UTC", sentence: "The time of day it packs at, with its zone, whose days are counted and name the parts: `03:00 Europe/Zagreb`." },
    { name: "within", kind: "number", default: 60, sentence: "For how many minutes a night at most." },
  ],
  hears: [{ name: "night", at: "${params.at}" }],
  does: ["runs.pack", "runs.delete"],
  ends: ["done"],
  cases: [
    {
      name: "applied, it waits for its night",
      view: { about: { project: "shop", at: "03:00 UTC", within: 60 } },
      answer: { end: "done", said: {} },
    },
    {
      name: "its night came: it packs, in the days of its zone, for at most its minutes",
      view: { about: { project: "shop", at: "03:00 Europe/Zagreb", within: 30 }, heard: { topic: "timer", data: { at: 1 } } },
      answer: { do: [{ key: "pack", do: "runs.pack", with: { at: "03:00 Europe/Zagreb", within: 30 } }] },
    },
    {
      name: "a night packed goes on to delete, for as long as it has",
      view: {
        about: { project: "shop", at: "03:00 UTC", within: 60 },
        heard: { topic: "timer", data: { at: 1 } },
        done: [{ key: "pack", do: "runs.pack", status: "ended", output: { runs: 12, parts: 1 } }],
      },
      answer: { do: [
        { key: "pack", do: "runs.pack", with: { at: "03:00 UTC", within: 60 } },
        { key: "delete", do: "runs.delete", with: { at: "03:00 UTC", within: 60 } },
      ] },
    },
    {
      name: "a night packed and deleted says what it packed and what it deleted",
      view: {
        about: { project: "shop", at: "03:00 UTC", within: 60 },
        heard: { topic: "timer", data: { at: 1 } },
        done: [
          { key: "pack", do: "runs.pack", status: "ended", output: { runs: 12, parts: 1 } },
          { key: "delete", do: "runs.delete", status: "ended", output: { runs: 3, batches: 1 } },
        ],
      },
      answer: { end: "done", said: { runs: 12, parts: 1, deleted: { runs: 3, batches: 1 } } },
    },
    {
      name: "a night that could not delete fails, saying why, its packing kept",
      view: {
        about: { project: "shop", at: "03:00 UTC", within: 60 },
        heard: { topic: "timer", data: { at: 1 } },
        done: [
          { key: "pack", do: "runs.pack", status: "ended", output: { runs: 12, parts: 1 } },
          { key: "delete", do: "runs.delete", status: "failed", why: "the disk is full" },
        ],
      },
      answer: { do: [
        { key: "pack", do: "runs.pack", with: { at: "03:00 UTC", within: 60 } },
        { key: "delete", do: "runs.delete", with: { at: "03:00 UTC", within: 60 } },
        { key: "delete-failed", do: "fail", with: { message: "the disk is full" } },
      ] },
    },
    {
      name: "a night that could not pack fails, saying why",
      view: {
        about: { project: "shop", at: "03:00 UTC", within: 60 },
        heard: { topic: "timer", data: { at: 1 } },
        done: [{ key: "pack", do: "runs.pack", status: "failed", why: "the disk is full" }],
      },
      answer: { do: [
        { key: "pack", do: "runs.pack", with: { at: "03:00 UTC", within: 60 } },
        { key: "pack-failed", do: "fail", with: { message: "the disk is full" } },
      ] },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var heard = view.heard || {};
  if (!heard.topic) return { end: "done", said: {} };
  var asked = { at: about.at, within: about.within };
  var pack = { key: "pack", do: "runs.pack", with: asked };
  var done = view.done || [];
  var packed = done.filter(function (one) { return one.key === "pack"; })[0];
  var deleted = done.filter(function (one) { return one.key === "delete"; })[0];
  if (!packed || packed.status === "in hand") return { do: [pack] };
  if (packed.status !== "ended") return { do: [pack, { key: "pack-failed", do: "fail", with: { message: packed.why || "" } }] };
  var del = { key: "delete", do: "runs.delete", with: asked };
  if (!deleted || deleted.status === "in hand") return { do: [pack, del] };
  if (deleted.status !== "ended") return { do: [pack, del, { key: "delete-failed", do: "fail", with: { message: deleted.why || "" } }] };
  var said = packed.output || {};
  said.deleted = deleted.output || {};
  return { end: "done", said: said };
}
