// std/retain: a pipeline that keeps a table to the rows of its last days
// (card 887), one a pipeline whose contract says `[retain]`: its table,
// how many days, the date field a row is aged by (or when each was made),
// when it keeps the table, and whether the rows past it go to the Trash or
// are let go for good. Kept going by `std/fills` for each such pipeline
// that is on (`retain-<row>`), stopped as it is paused or taken away, and
// started again as its contract changes.
//
//   every   a timer (`std/later`, begun again each time it is over, a
//           while the daemon was stopped in waited out from where it was):
//           a round as it is over
//   at      the time of day (`std/pipeline-at`, a time that came while the
//           daemon was stopped said once as it is back): a round then
//
// Each round is one run of this (`on.waited` or `on.due`), which asks the
// daemon to keep the table (`retain.round`: the rows past its days sent
// to the Trash a window at a time, credited to the factory for the
// pipeline) and ends saying what it came to as any pipeline's round does:
// nothing added or changed, and how many removed, with each window's
// entry of the Trash as its diff. The pipeline's page counts it so.

var meta = {
  name: "std/retain",
  version: "1",
  labels: ["pipeline"],
  process_name: "${params.pipeline}",
  description: "Keeps a table to the rows of its last days, on a timer or at a time of day: those past them go to the Trash, or for good where its pipeline says so.",
  takes: [
    { name: "project", label: "Project", kind: "text", says: "The project whose pipeline it is." },
    { name: "pipeline", label: "Pipeline", kind: "text", says: "The pipeline, by its name." },
    { name: "row", label: "Row", kind: "text", says: "The row of the project's `fills` that holds the pipeline." },
    { name: "when", label: "Retention schedule", kind: "text", says: "When it keeps the table: `every 6h` or `at 03:00 Europe/Zagreb`, as its contract says." },
  ],
  one_at_a_time: true,
  hears: [
    // Its timer is over.
    { name: "waited", on: "instance.finished", scope: "own", where: { status: "done" } },
    // Its time of day came (`std/pipeline-at`).
    { name: "due", on: "pipeline.due", scope: "own" },
  ],
  steps: {
    waited: [{ key: "kept", says: "keep the table to its last days" }, { key: "again", says: "begin the timer again" }],
    due: [{ key: "kept", says: "keep the table to its last days" }],
  },
  does: ["retain.round"],
  holds: ["records", "projects", "blueprints"],
  ends: ["on", "kept"],
  cases: [
    {
      name: "every so long, it waits so long",
      view: { about: { project: "shop", pipeline: "Samples", row: "shop-fills-2", when: "every 6h" }, done: [] },
      answer: { do: [
        { key: "every", do: "start", with: { blueprint: "std/later", as: "every", with: { after: "6h", about: "shop-fills-2" } } },
        { key: "at", do: "stop", with: { instance: "at", missing_ok: true } },
      ] },
    },
    {
      name: "at a time of day, it hears that time and waits for nothing else",
      view: { about: { project: "shop", pipeline: "Samples", row: "shop-fills-2", when: "at 03:00 Europe/Zagreb" }, done: [] },
      answer: { do: [
        { key: "every", do: "stop", with: { instance: "every", missing_ok: true } },
        { key: "at", do: "start", with: { blueprint: "std/pipeline-at", as: "at", with: { project: "shop", row: "shop-fills-2", at: "03:00 Europe/Zagreb" } } },
      ] },
    },
    {
      name: "its timer over, it keeps the table and begins the timer again",
      view: {
        about: { project: "shop", pipeline: "Samples", row: "shop-fills-2", when: "every 6h" },
        by: "waited",
        heard: { topic: "instance.finished", source: { instance: "in_t1" }, data: { key: "every", status: "done" } },
        done: [],
      },
      answer: { do: [
        { key: "kept", do: "retain.round", with: { pipeline: "shop-fills-2", why: "every", later: "in_t1" } },
        { key: "again", do: "start", with: { blueprint: "std/later", as: "every", with: { after: "6h", about: "shop-fills-2" } } },
      ] },
    },
    {
      name: "its time of day come, it keeps the table, said when it was due",
      view: {
        about: { project: "shop", pipeline: "Samples", row: "shop-fills-2", when: "at 03:00 UTC" },
        by: "due",
        heard: { topic: "pipeline.due", data: { project: "shop", row: "shop-fills-2", at: 1767236400000 } },
        done: [],
      },
      answer: { do: [{ key: "kept", do: "retain.round", with: { pipeline: "shop-fills-2", why: "at", due: 1767236400000 } }] },
    },
    {
      name: "a round says what it came to as any pipeline's does: nothing added or changed, and how many removed",
      view: {
        about: { project: "shop", pipeline: "Samples", row: "shop-fills-2", when: "at 03:00 UTC" },
        by: "due",
        heard: { topic: "pipeline.due", data: { project: "shop", row: "shop-fills-2", at: 1767236400000 } },
        done: [{ key: "kept", do: "retain.round", status: "ended", output: {
          added: 0, changed: 0, removed: 1200, refused: [], none: "", windows: 2, table: "samples", before: "2025-12-02",
          took: 40, late: "", began: "at", diff: { added: [], changed: [], removed: [{ id: "1000 rows of Samples", trash: "trash-1" }, { id: "200 rows of Samples", trash: "trash-2" }] },
        } }],
      },
      answer: { end: "kept", said: {
        added: 0, changed: 0, removed: 1200, refused: [], none: "", windows: 2, table: "samples", before: "2025-12-02",
        took: 40, late: "", began: "at", diff: { added: [], changed: [], removed: [{ id: "1000 rows of Samples", trash: "trash-1" }, { id: "200 rows of Samples", trash: "trash-2" }] },
      } },
    },
    {
      name: "a round that cannot keep the table fails, saying why",
      view: {
        about: { project: "shop", pipeline: "Samples", row: "shop-fills-2", when: "at 03:00 UTC" },
        by: "due",
        heard: { topic: "pipeline.due", data: { project: "shop", row: "shop-fills-2", at: 1767236400000 } },
        done: [{ key: "kept", do: "retain.round", status: "failed", why: "`samples` has no field `date` to age its rows by" }],
      },
      answer: { do: [
        { key: "kept", do: "retain.round", with: { pipeline: "shop-fills-2", why: "at", due: 1767236400000 } },
        { key: "kept-failed", do: "fail", with: { message: "`samples` has no field `date` to age its rows by" } },
      ] },
    },
    {
      name: "the end of a timer that is not its own does nothing",
      view: {
        about: { project: "shop", pipeline: "Samples", row: "shop-fills-2", when: "at 03:00 UTC" },
        by: "waited",
        heard: { topic: "instance.finished", source: { instance: "in_t1" }, data: { key: "every", status: "done" } },
        done: [],
      },
      answer: { end: "on" },
    },
  ],
};

// What has been decided so far: what each gave once it has ended, or why it failed.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
  this.waiting = false;
}
Steps.prototype.tried = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given });
  var done = this.done[key];
  if (!done || done.status === "in hand") {
    this.waiting = true;
    return null;
  }
  if (done.status === "ended") return done.output || {};
  return { failed: done.why || "it failed" };
};

// When it keeps the table: the word, and what comes after it.
function when(about) {
  var said = String(about.when || "").trim();
  var at = said.indexOf(" ");
  return at < 0 ? { word: said, rest: "" } : { word: said.slice(0, at), rest: said.slice(at + 1).trim() };
}

function timer(about) {
  return { blueprint: "std/later", as: "every", with: { after: when(about).rest, about: about.row } };
}

// What waits for its rounds, made as `when` says; what waited otherwise stopped.
function setUp(s, about) {
  var said = when(about);
  if (said.word === "every") s.tried("every", "start", timer(about));
  else s.tried("every", "stop", { instance: "every", missing_ok: true });
  if (said.word === "at") s.tried("at", "start", { blueprint: "std/pipeline-at", as: "at", with: { project: about.project, row: about.row, at: said.rest } });
  else s.tried("at", "stop", { instance: "at", missing_ok: true });
  return s.waiting ? { do: s.decided } : { end: "on" };
}

// A round: the table kept, the timer begun again where it waits on one, and what the round came to said.
function round(s, about, asked, again) {
  var kept = s.tried("kept", "retain.round", asked);
  if (kept && kept.failed) {
    s.decided.push({ key: "kept-failed", do: "fail", with: { message: kept.failed } });
    return { do: s.decided };
  }
  if (again) s.tried("again", "start", timer(about));
  return s.waiting ? { do: s.decided } : { end: "kept", said: kept };
}

function next(view) {
  var about = view.about || {};
  var heard = view.heard;
  var s = new Steps(view);
  if (!heard) return setUp(s, about);
  var data = heard.data || {};
  switch (heard.topic) {
    case "instance.finished":
      if (data.key !== "every" || when(about).word !== "every") return { end: "on" };
      return round(s, about, { pipeline: about.row, why: "every", later: (heard.source || {}).instance || "" }, true);
    case "pipeline.due":
      return round(s, about, { pipeline: about.row, why: "at", due: data.at }, false);
    default:
      return { end: "on" };
  }
}
