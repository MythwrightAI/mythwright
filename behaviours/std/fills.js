// std/fills: a project's pipelines that fill a table, kept going. Each is
// a row of the project's `fills`: its name, its contract (TOML: where its
// rows come from, when, and what each field is made of) and whether it is
// on. For each that is on and can run, a `std/fill` is kept going, which
// hears the contract's event and fills a row by it; and for each file
// kept in sync by itself (on a timer, at a time of day or as it changes),
// a `std/synced`, which begins its rounds; and for each that keeps a table
// to its last days, a `std/retain`, which keeps it. One that hears an event,
// paused, has its `std/fill` kept paused; any other paused, and one taken
// away or refused, is stopped. A contract changed has what runs it started
// again with it.
//
// Applied for a project as its first pipeline that fills is set (`mw
// pipeline set`, or the Pipelines page, as whoever sets it), it declares
// the table. What each pipeline did is its `std/fill`'s runs.
//
//   mw apply std/fills --project shop --param project=shop --environment ''
//
// It is a keeper (its label): what a person acts on is the pipelines it
// keeps going, so a list of processes leaves it out unless asked, and sets
// what it keeps under the project's conductor. 3 hands a `std/synced` its
// pipeline by its name, as it hands a `std/fill`, and the row as `row`
// (card 901); 2 handed it the row as its pipeline. 4 keeps a `std/retain`
// going for each pipeline that keeps a table to its last days (card 887),
// handed its pipeline by its name, its row and when it keeps the table;
// for every other pipeline it decides what 3 did. 5 keeps the `std/fill` of a
// pipeline paused going, applied with `paused` (card 1637), where 4 stopped
// it: a paused one keeps its place among the events, and turned on it fills
// what was said meanwhile, where one stopped and started again began from
// then. One taken away is stopped, and set again begins from then.

var HISTORY = {
  "record.created": "{actor} added it",
  "record.updated": "{actor} changed its {changed}",
  "record.removed": "{actor} removed it",
};

function table(project) {
  return {
    name: "fills",
    project: project,
    title: "Pipelines that fill",
    description: "A row for each pipeline that fills a table: its contract says where the rows come from and what each field is made of.",
    model: "fill",
    beside: "board",
    fields: {
      title: { type: "text", required: true, takes: "blueprints:run" },
      // The contract, as TOML (`mw help pipeline`): checked as it is written.
      contract: { type: "text", required: true, takes: "blueprints:run" },
      // Whether it fills: paused, nothing is filled by it.
      on: { type: "flag", takes: "blueprints:run" },
    },
    views: { all: { kind: "table" } },
    history: HISTORY,
  };
}

var meta = {
  name: "std/fills",
  version: "5",
  labels: ["keeper"],
  process_name: "Keeps the pipelines that fill",
  description: "Keeps each of a project's pipelines that fill a table going, as the rows of its `fills` say.",
  takes: [{ name: "project", label: "Project", kind: "text", sentence: "The project whose pipelines these are." }],
  one_at_a_time: true,
  hears: [
    { name: "changed", on: "record.*", where: { project: "${params.project}", collection: "fills" } },
  ],
  does: ["collection.ensure", "fill.contracts"],
  holds: ["records", "projects", "blueprints", "board"],
  ends: ["on"],
  cases: [
    {
      name: "declares its table as it is applied, then starts what fills for each pipeline that is on",
      view: {
        about: { project: "shop" },
        done: [
          { key: "table", do: "collection.ensure", status: "ended", output: {} },
          { key: "read", do: "fill.contracts", status: "ended", output: { contracts: [
            { id: "shop-fills-1", pipeline: "Build times", runs: true, topic: "build.ran", says: "" },
            { id: "shop-fills-2", pipeline: "Old", runs: false, topic: "", says: "not yet" },
          ] } },
        ],
      },
      answer: { do: [
        { key: "table", do: "collection.ensure", with: table("shop") },
        { key: "read", do: "fill.contracts", with: { project: "shop" } },
        { key: "run-shop-fills-1", do: "start", with: {
          blueprint: "std/fill", as: "fill-shop-fills-1", with: { project: "shop", pipeline: "Build times", topic: "build.ran" },
        } },
        { key: "stop-shop-fills-2", do: "stop", with: { instance: "fill-shop-fills-2", missing_ok: true } },
      ] },
    },
    {
      name: "a pipeline changed has what fills for it started again, and nothing else",
      view: {
        about: { project: "shop" },
        heard: { topic: "record.updated", data: { id: "shop-fills-2", project: "shop", collection: "fills" } },
        done: [
          { key: "read", do: "fill.contracts", status: "ended", output: { contracts: [
            { id: "shop-fills-1", pipeline: "Build times", runs: true, topic: "build.ran", says: "" },
            { id: "shop-fills-2", pipeline: "Deployments", runs: true, topic: "release.installed", says: "" },
          ] } },
        ],
      },
      answer: { do: [
        { key: "read", do: "fill.contracts", with: { project: "shop" } },
        { key: "run-shop-fills-2", do: "start", with: {
          blueprint: "std/fill", as: "fill-shop-fills-2", with: { project: "shop", pipeline: "Deployments", topic: "release.installed" },
        } },
      ] },
    },
    {
      name: "a pipeline paused has what fills for it kept, paused, so that turned on it fills what it missed",
      view: {
        about: { project: "shop" },
        heard: { topic: "record.updated", data: { id: "shop-fills-2", project: "shop", collection: "fills" } },
        done: [
          { key: "read", do: "fill.contracts", status: "ended", output: { contracts: [
            { id: "shop-fills-2", pipeline: "Deployments", on: false, runs: false, paused: true, topic: "release.installed", says: "" },
          ] } },
        ],
      },
      answer: { do: [
        { key: "read", do: "fill.contracts", with: { project: "shop" } },
        { key: "run-shop-fills-2", do: "start", with: {
          blueprint: "std/fill", as: "fill-shop-fills-2", with: { project: "shop", pipeline: "Deployments", topic: "release.installed", paused: true },
        } },
      ] },
    },
    {
      name: "a file kept in sync by itself has what syncs it kept going, and one synced when asked has nothing",
      view: {
        about: { project: "shop" },
        done: [
          { key: "table", do: "collection.ensure", status: "ended", output: {} },
          { key: "read", do: "fill.contracts", status: "ended", output: { contracts: [
            { id: "shop-fills-3", pipeline: "Customers", runs: false, topic: "", says: "", synced: "every 1h" },
            { id: "shop-fills-4", pipeline: "Orders", runs: false, topic: "", says: "", synced: "" },
          ] } },
        ],
      },
      answer: { do: [
        { key: "table", do: "collection.ensure", with: table("shop") },
        { key: "read", do: "fill.contracts", with: { project: "shop" } },
        { key: "synced-shop-fills-3", do: "start", with: {
          blueprint: "std/synced", as: "synced-shop-fills-3", with: { project: "shop", pipeline: "Customers", row: "shop-fills-3", when: "every 1h" },
        } },
        { key: "stop-shop-fills-4", do: "stop", with: { instance: "synced-shop-fills-4", missing_ok: true } },
      ] },
    },
    {
      name: "a pipeline that keeps a table to its last days has what keeps it kept going, and one paused has it stopped",
      view: {
        about: { project: "shop" },
        done: [
          { key: "table", do: "collection.ensure", status: "ended", output: {} },
          { key: "read", do: "fill.contracts", status: "ended", output: { contracts: [
            { id: "shop-fills-5", pipeline: "Samples", runs: false, topic: "", says: "", retained: "every 6h" },
            { id: "shop-fills-6", pipeline: "Old samples", runs: false, topic: "", says: "", retained: "" },
          ] } },
        ],
      },
      answer: { do: [
        { key: "table", do: "collection.ensure", with: table("shop") },
        { key: "read", do: "fill.contracts", with: { project: "shop" } },
        { key: "retain-shop-fills-5", do: "start", with: {
          blueprint: "std/retain", as: "retain-shop-fills-5", with: { project: "shop", pipeline: "Samples", row: "shop-fills-5", when: "every 6h" },
        } },
        { key: "stop-shop-fills-6", do: "stop", with: { instance: "retain-shop-fills-6", missing_ok: true } },
      ] },
    },
    {
      name: "a pipeline taken away has what fills for it stopped",
      view: {
        about: { project: "shop" },
        heard: { topic: "record.removed", data: { id: "shop-fills-2", project: "shop", collection: "fills" } },
        done: [{ key: "read", do: "fill.contracts", status: "ended", output: { contracts: [] } }],
      },
      answer: { do: [
        { key: "read", do: "fill.contracts", with: { project: "shop" } },
        { key: "stop-shop-fills-2", do: "stop", with: { instance: "fill-shop-fills-2", missing_ok: true } },
        { key: "unsynced-shop-fills-2", do: "stop", with: { instance: "synced-shop-fills-2", missing_ok: true } },
        { key: "unretained-shop-fills-2", do: "stop", with: { instance: "retain-shop-fills-2", missing_ok: true } },
      ] },
    },
    {
      name: "once what it decided has ended, it rests",
      view: {
        about: { project: "shop" },
        heard: { topic: "record.removed", data: { id: "shop-fills-2", project: "shop", collection: "fills" } },
        done: [
          { key: "read", do: "fill.contracts", status: "ended", output: { contracts: [] } },
          { key: "stop-shop-fills-2", do: "stop", status: "ended", output: {} },
          { key: "unsynced-shop-fills-2", do: "stop", status: "ended", output: {} },
          { key: "unretained-shop-fills-2", do: "stop", status: "ended", output: {} },
        ],
      },
      answer: { end: "on" },
    },
  ],
};

// How many of a run's decisions may be in hand at once (the runner's `MOST_IN_HAND`).
var IN_HAND = 16;

function Steps(view) {
  var done = (this.done = {});
  var held = 0;
  (view.done || []).forEach(function (one) {
    done[one.key] = one;
    if (one.status === "in hand") held++;
  });
  this.held = held;
  this.decided = [];
  this.waiting = false;
}
// Decides `key`; what it came to once it has ended, or nothing meanwhile.
// A new one waits its turn while as many as a run may have are in hand.
Steps.prototype.decide = function (key, does, given) {
  var done = this.done[key];
  if (!done) {
    if (this.held >= IN_HAND) {
      this.waiting = true;
      return null;
    }
    this.held++;
  }
  this.decided.push({ key: key, do: does, with: given });
  if (!done || done.status === "in hand") {
    this.waiting = true;
    return null;
  }
  if (done.status !== "ended") throw new Error("`" + key + "` failed: " + (done.why || ""));
  return done.output || {};
};

// What fills for the pipeline of row `one` started, or stopped: one that keeps a table to its last days (`retained`,
// when it keeps it) has what keeps it, a file kept in sync by itself (`synced`, when it is read again) what syncs it,
// any other what hears its event.
function kept(steps, project, one) {
  if (one.retained !== undefined) {
    if (one.retained) {
      steps.decide("retain-" + one.id, "start", {
        blueprint: "std/retain", as: "retain-" + one.id, with: { project: project, pipeline: one.pipeline, row: one.id, when: one.retained },
      });
    } else {
      stopped(steps, one.id, "retain-");
    }
  } else if (one.synced) {
    steps.decide("synced-" + one.id, "start", {
      blueprint: "std/synced", as: "synced-" + one.id, with: { project: project, pipeline: one.pipeline, row: one.id, when: one.synced },
    });
  } else if (one.runs || one.paused) {
    var given = { project: project, pipeline: one.pipeline, topic: one.topic };
    if (!one.runs) given.paused = true;
    steps.decide("run-" + one.id, "start", { blueprint: "std/fill", as: "fill-" + one.id, with: given });
  } else {
    stopped(steps, one.id, one.synced === "" ? "synced-" : "fill-");
  }
}

// What a row no longer runs stopped: what hears its event, or what syncs its file (`kind`).
function stopped(steps, id, kind) {
  steps.decide("stop-" + id, "stop", { instance: (kind || "fill-") + id, missing_ok: true });
}

function next(view) {
  var about = view.about || {};
  var project = about.project;
  var steps = new Steps(view);
  var heard = view.heard;
  if (!heard && !steps.decide("table", "collection.ensure", table(project))) return { do: steps.decided };
  var read = steps.decide("read", "fill.contracts", { project: project });
  if (!read) return { do: steps.decided };
  var contracts = read.contracts || [];
  if (!heard) {
    contracts.forEach(function (one) { kept(steps, project, one); });
  } else {
    var id = (heard.data || {}).id;
    var one = contracts.filter(function (row) { return row.id === id; })[0];
    if (one) {
      kept(steps, project, one);
    } else {
      // Taken away: whatever ran it, what heard its event, what synced its file or what kept its table.
      stopped(steps, id);
      steps.decide("unsynced-" + id, "stop", { instance: "synced-" + id, missing_ok: true });
      steps.decide("unretained-" + id, "stop", { instance: "retain-" + id, missing_ok: true });
    }
  }
  return steps.waiting ? { do: steps.decided } : { end: "on" };
}
