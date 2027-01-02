// std/fill: one pipeline that fills a table, run as its contract says.
// Started by its project's `std/fills` for each pipeline that is on, it
// hears the event its contract names; each one heard is a round, one run:
//
//   1 Source  the event, said with a key that may say it (`mw emit`)
//   2 Reads   the contract, read and checked (`fill.contract`)
//   3 Shapes  what came made into the row's fields: by the project's own
//             shape blueprint first where the contract names one (`call`),
//             then by the contract's fields (`fill.shape`), a value that
//             does not fit left out and said
//   4 Writes  the row: found by the contract's key where it has one and
//             changed in the fields that differ, else added
//
// What the round came to is what its run says as it ends: how many rows
// it added, changed and removed, each value it left out with why, and,
// where the contract keeps history, its diff (the row added with its
// fields, or each field changed with what it was and is now). The table
// is made as the contract says where the project has none, kept by the
// pipeline alone (`by_hand: false`); a row is credited to the factory for
// the pipeline (`credit`): its history and who made it say the factory's
// bot did it, for the pipeline by its name. No agent is asked.
//
// Version 3 finds the row a key names through the daemon (`rows.keyed`, a
// window of the rows whose key cell says it), where 2 read every row of
// the table into the round (`rows.read`): a table whose rows came to more
// than a round may hold (64 MB) stopped every round (card 843). A round
// of 2 taken up mid-way goes on with what its `had` read.
//
// Version 5 says how many of an event's items its contract's `[source]
// where` passed over (`filtered`, card 1206): `fill.items` makes no row of
// them. Where the contract says no `where`, a round is 4's.
//
// Version 6 is paused by its setting `paused` (card 1637): its keeper applies
// it again with that setting as its pipeline is paused, rather than stopping
// it, and while it is paused it takes nothing and keeps its place among the
// events. Turned on again, it fills what was said meanwhile, in order, once
// each, and goes on. Stopped and started again, 5 began where it was started.
// It is carried over as it is applied again (`carried`): a round under way as
// it is paused, or its topic changes, ends on what it began with, and its
// handler goes over only then, from where it got to; the latest asking is the
// one that stands. Had its steps run again, a round under way was cancelled
// and its event filled by nobody (the analysts' A4).

var meta = {
  name: "std/fill",
  version: "6",
  labels: ["pipeline"],
  // Called by its pipeline's name (Build times), not by what runs it (card 901).
  process_name: "${params.pipeline}",
  description: "Fills a table as its pipeline's contract says: each event heard made into a row, written by its key.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project whose table it fills." },
    { name: "pipeline", label: "Pipeline", kind: "text", sentence: "The pipeline, by its name: the row of the project's `fills` that holds its contract." },
    { name: "topic", label: "Topic", kind: "text", sentence: "What it hears: the topic its contract's source names." },
    { name: "paused", label: "Paused", kind: "flag", default: false, sentence: "Whether its pipeline is paused: it fills nothing, and keeps its place among the events until it is not." },
  ],
  hears: [{ name: "heard", on: "${params.topic}", outside: true, paused: "params.paused" }],
  // Each event heard, step by step, as its process's page lays it out (card 904). Its own steps, which make the
  // table, are its housekeeping.
  steps: {
    heard: [
      { key: "contract", says: "read the contract" },
      { key: "shaped-by", says: "shape by its own blueprint" },
      { key: "shaped", says: "shape the fields" },
      { key: "had", says: "find the row by its key" },
      { key: "row", says: "write the row" },
      { key: "items", says: "write the rows of its items" },
    ],
  },
  // One event at a time: two said at once for one key are one row.
  one_at_a_time: true,
  // Applied again (paused, turned on, its topic changed), what it was doing ends first.
  carried: true,
  does: ["fill.contract", "fill.shape", "fill.items", "collection.ensure", "rows.keyed", "record.add", "record.update"],
  holds: ["records", "projects", "board", "blueprints"],
  ends: ["filled"],
  cases: [
    {
      name: "an event of many items is one step that writes them together, and the round says what it came to",
      view: {
        about: about(),
        heard: heard({ project: "shop", items: [{ id: "a" }, { id: "b" }], part: 1, of: 1 }),
        done: [listed(contract({ key: "id" }))],
      },
      answer: { do: [read(), { key: "items", must: true, do: "fill.items", with: { project: "shop", contract: items(keyed("id")) } }] },
    },
    {
      name: "a round of many items says how many it added, changed and refused, and those past the most it carries",
      view: {
        about: about(),
        heard: heard({ project: "shop", items: [], part: 1, of: 1 }),
        done: [
          listed(contract({ key: "id" })),
          { key: "items", do: "fill.items", status: "ended", output: {
            added: 2, changed: 1, refused: 1, over: 3, items: 1004, left: [{ item: 4, field: "id", why: "no id" }], diff: { added: [], changed: [] },
          } },
        ],
      },
      answer: { end: "filled", said: {
        added: 2, changed: 1, removed: 0, refused: [{ item: 4, field: "id", why: "no id" }], over: 3, items: 1004, filtered: 0, none: "",
        diff: { added: [], changed: [] },
      } },
    },
    {
      name: "a round of many items says how many its contract's where passed over",
      view: {
        about: about(),
        heard: heard({ project: "shop", items: [], part: 1, of: 1 }),
        done: [
          listed(contract({ key: "id" })),
          { key: "items", do: "fill.items", status: "ended", output: {
            added: 1, changed: 0, refused: 0, over: 0, items: 3, filtered: 2, left: [], diff: { added: [], changed: [] },
          } },
        ],
      },
      answer: { end: "filled", said: {
        added: 1, changed: 0, removed: 0, refused: [], over: 0, items: 3, filtered: 2, none: "",
        diff: { added: [], changed: [] },
      } },
    },
    {
      name: "as it is started it makes the table its contract fills where there is none",
      view: { about: about(), done: [contract({ made: false })] },
      answer: { do: [read(), { key: "table", must: true, do: "collection.ensure", with: { name: "build-times" } }] },
    },
    {
      name: "an event is made into a row by the contract's fields and added, and the round says so",
      view: {
        about: about(),
        heard: heard({ title: "build cli", secs: 201 }),
        done: [
          contract({}),
          { key: "shaped", do: "fill.shape", status: "ended", output: { fields: { title: "build cli", seconds: 201 }, refused: [] } },
          { key: "row", do: "record.add", status: "ended", output: { id: "shop-build-times-4" } },
        ],
      },
      answer: { end: "filled", said: {
        added: 1, changed: 0, removed: 0, refused: [], none: "",
        diff: { added: [{ id: "shop-build-times-4", fields: { title: "build cli", seconds: 201 } }], changed: [], removed: [] },
      } },
    },
    {
      name: "with a key the row it names is found and changed in the fields that differ, each with what it was",
      view: {
        about: about(),
        heard: heard({ release: "abcdef01", on_main: "yes" }),
        done: [
          contract({ key: "release" }),
          { key: "shaped", do: "fill.shape", status: "ended", output: { fields: { release: "abcdef01", on_main: "yes", commits: 3 }, key: "abcdef01", refused: [] } },
          { key: "had", do: "rows.keyed", status: "ended", output: { row: { id: "shop-trains-2", release: "abcdef01", on_main: "no", commits: 3 } } },
        ],
      },
      answer: { do: [
        read(),
        { key: "shaped", must: true, do: "fill.shape", with: { contract: keyed("release"), data: { release: "abcdef01", on_main: "yes" } } },
        { key: "had", must: true, do: "rows.keyed", with: { project: "shop", collection: "build-times", cell: "release", says: "abcdef01" } },
        { key: "row", must: true, do: "record.update", with: { id: "shop-trains-2", fields: { on_main: "yes" }, credit: "Build times" }, desired: { says: "a row of build-times keyed abcdef01", check: "id" } },
      ] },
    },
    {
      name: "a round of version 2 taken up mid-way goes on with the row its reading of the whole table found",
      view: {
        about: about(),
        heard: heard({ release: "abcdef01", on_main: "yes" }),
        done: [
          contract({ key: "release" }),
          { key: "shaped", do: "fill.shape", status: "ended", output: { fields: { release: "abcdef01", on_main: "yes", commits: 3 }, key: "abcdef01", refused: [] } },
          { key: "had", do: "rows.read", status: "ended", output: { chosen: [{ id: "shop-trains-2", release: "abcdef01", on_main: "no", commits: 3 }] } },
        ],
      },
      answer: { do: [
        read(),
        { key: "shaped", must: true, do: "fill.shape", with: { contract: keyed("release"), data: { release: "abcdef01", on_main: "yes" } } },
        { key: "had", must: true, do: "rows.keyed", with: { project: "shop", collection: "build-times", cell: "release", says: "abcdef01" } },
        { key: "row", must: true, do: "record.update", with: { id: "shop-trains-2", fields: { on_main: "yes" }, credit: "Build times" }, desired: { says: "a row of build-times keyed abcdef01", check: "id" } },
      ] },
    },
    {
      name: "a pipeline that makes no rows writes nothing where the row its key names is not kept, and says so",
      view: {
        about: about(),
        heard: heard({ release: "abcdef01", installed: "yes" }),
        done: [
          makesNone(contract({ key: "release" })),
          { key: "shaped", do: "fill.shape", status: "ended", output: { fields: { release: "abcdef01", installed: "yes" }, key: "abcdef01", refused: [] } },
          { key: "had", do: "rows.keyed", status: "ended", output: { row: null, rows: [], count: 0 } },
        ],
      },
      answer: { end: "filled", said: { added: 0, changed: 0, removed: 0, refused: [], none: "no row of release abcdef01 is kept, and this pipeline makes none" } },
    },
    {
      name: "a row that would not change is not written",
      view: {
        about: about(),
        heard: heard({ release: "abcdef01" }),
        done: [
          contract({ key: "release" }),
          { key: "shaped", do: "fill.shape", status: "ended", output: { fields: { release: "abcdef01" }, key: "abcdef01", refused: [] } },
          { key: "had", do: "rows.keyed", status: "ended", output: { row: { id: "shop-trains-2", release: "abcdef01" } } },
        ],
      },
      answer: { end: "filled", said: {
        added: 0, changed: 0, removed: 0, refused: [], none: "", diff: { added: [], changed: [], removed: [] },
      } },
    },
    {
      name: "the project's shape blueprint shapes what came first, and one that says to leave it out writes nothing",
      view: {
        about: about(),
        heard: heard({ commit: "abcdef0123" }),
        done: [
          contract({ shape: { blueprint: "insights-shaping", with: { epoch: "" } } }),
          { key: "shaped-by", do: "call", status: "ended", output: { none: "no train of abcdef01 is kept" } },
        ],
      },
      answer: { end: "filled", said: { added: 0, changed: 0, removed: 0, refused: [], none: "no train of abcdef01 is kept" } },
    },
    {
      name: "the shape blueprint is handed what came and the pipeline, with what the contract hands it",
      view: {
        about: about(),
        heard: heard({ commit: "abcdef0123" }),
        done: [contract({ shape: { blueprint: "insights-shaping", with: { epoch: "" } } })],
      },
      answer: { do: [
        read(),
        { key: "shaped-by", must: true, do: "call", with: {
          blueprint: "insights-shaping", with: { epoch: "", pipeline: "Build times", data: { commit: "abcdef0123" } },
        } },
      ] },
    },
  ],
};

function about() {
  return { project: "shop", pipeline: "Build times", topic: "build.ran" };
}

function heard(data) {
  return { topic: "build.ran", data: data };
}

function read() {
  return { key: "contract", must: true, do: "fill.contract", with: { project: "shop", pipeline: "Build times" } };
}

function keyed(key, shape) {
  var contract = { name: "Build times", fills: "build-times", source: { kind: "event", topic: "build.ran" }, sync: { when: "each", key: key || "", history: true }, fields: [] };
  if (shape) contract.shape = shape;
  return contract;
}

function contract(given) {
  return { key: "contract", do: "fill.contract", status: "ended", output: {
    contract: keyed(given.key, given.shape), on: true, made: given.made !== false, declare: { name: "build-times" },
  } };
}

function items(contract) {
  contract.source.items = "items";
  return contract;
}

function listed(step) {
  items(step.output.contract);
  return step;
}

function makesNone(step) {
  step.output.contract.sync.makes = false;
  return step;
}

var WAIT = {};

// Each decided in every answer, the next only once the one before has
// ended; every one must go well, or the run fails saying which.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
Steps.prototype.need = function (key, does, given, desired) {
  var decided = { key: key, must: true, do: does, with: given };
  // The state it is meant to reach, where this says one (card 904): what its run's page judges it by.
  if (desired) decided.desired = desired;
  this.decided.push(decided);
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};

// What writing the row is meant to reach: a row of the table, by its key
// where the contract has one; reached where the step gave back its id.
function written(contract, key) {
  return { says: "a row of " + contract.fills + (key ? " keyed " + key : ""), check: "id" };
}

function said(value) {
  return value !== undefined && value !== null && value !== "" && !(Array.isArray(value) && !value.length);
}

function same(a, b) {
  return JSON.stringify(said(a) ? a : null) === JSON.stringify(said(b) ? b : null);
}

// What a round came to: what it wrote, what it left out, and its diff
// where the contract keeps history.
function round(contract, wrote, refused, none) {
  wrote = wrote || { added: [], changed: [], removed: [] };
  var said = {
    added: wrote.added.length, changed: wrote.changed.length, removed: 0, refused: refused || [], none: none || "",
  };
  if (contract.sync && contract.sync.history !== false && !none) said.diff = wrote;
  return { end: "filled", said: said };
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  try {
    var got = s.need("contract", "fill.contract", { project: about.project, pipeline: about.pipeline });
    if (!got.made) s.need("table", "collection.ensure", got.declare);
    if (!view.heard) return { end: "filled" };
    var contract = got.contract;
    // Many rows in one event: one step writes them together, reading the items from the event itself.
    if ((contract.source || {}).items) {
      var filled = s.need("items", "fill.items", { project: about.project, contract: contract });
      var came = {
        added: filled.added || 0, changed: filled.changed || 0, removed: 0, refused: filled.left || [],
        over: filled.over || 0, items: filled.items || 0, filtered: filled.filtered || 0, none: "",
      };
      if (contract.sync && contract.sync.history !== false) came.diff = filled.diff || { added: [], changed: [] };
      return { end: "filled", said: came };
    }
    var data = (view.heard && view.heard.data) || {};
    if (contract.shape) {
      var given = {};
      for (var name in contract.shape.with || {}) given[name] = contract.shape.with[name];
      given.pipeline = about.pipeline;
      given.data = data;
      var made = s.need("shaped-by", "call", { blueprint: contract.shape.blueprint, with: given });
      if (made.none) return round(contract, null, [], made.none);
      data = made.data || {};
    }
    var shaped = s.need("shaped", "fill.shape", { contract: contract, data: data });
    if (shaped.none) return round(contract, null, shaped.refused, shaped.none);
    var wrote = { added: [], changed: [], removed: [] };
    var key = (contract.sync || {}).key;
    var had = null;
    if (key) {
      var found = s.need("had", "rows.keyed", { project: about.project, collection: contract.fills, cell: key, says: shaped.key });
      // A round of version 2 taken up mid-way read the table whole (`chosen`).
      had = found.row || (found.chosen || [])[0] || null;
    }
    if (had) {
      var now = {}, changes = {}, any = false;
      for (var field in shaped.fields) {
        if (same(had[field], shaped.fields[field])) continue;
        now[field] = shaped.fields[field];
        changes[field] = { was: said(had[field]) ? had[field] : null, now: shaped.fields[field] };
        any = true;
      }
      if (any) {
        s.need("row", "record.update", { id: had.id, fields: now, credit: about.pipeline }, written(contract, shaped.key));
        wrote.changed.push({ id: had.id, fields: changes });
      }
    } else if ((contract.sync || {}).makes === false) {
      return round(contract, null, shaped.refused, "no row of " + key + " " + shaped.key + " is kept, and this pipeline makes none");
    } else {
      var added = s.need("row", "record.add", { project: about.project, collection: contract.fills, fields: shaped.fields, credit: about.pipeline }, written(contract, key ? shaped.key : ""));
      wrote.added.push({ id: added.id, fields: shaped.fields });
    }
    return round(contract, wrote, shaped.refused);
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
