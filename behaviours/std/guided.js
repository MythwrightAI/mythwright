// std/guided: a guided process. A long piece of agent work as steps that are
// rows of a table of the project, which a person edits in the client, with
// `mw record` or from an application, and the next step reads (card 1419,
// decision 0044).
//
// A row is one step: where it stands (`order`, the lowest first), what it is
// called (`title`), what is to be done or learnt there (`learn`), who works it
// (`who`: an agent by its name, or `role:<role>`; the process's agent where it
// says none), which checks hold it (`checks`, as `file`) and the file it makes
// (`file`), whether a person gates it under `guided` (`gate`), whether what a person
// writes while it is worked is judged by its agent before its gate (`judges_words`), whether it
// spends, publishes or deletes and so waits for a person whatever the mode
// (`asks`), whether a person may skip it (`optional`) and how many rounds it is
// given (`rounds`):
//
//   mw record add shop steps title=Spec order=2 learn='Write the spec.' checks=file file=spec.md
//
// Each step is worked by `std/guided-step`, called once for each step the
// process comes to, so that no run of either comes near the 256 decisions one
// run may make: this one decides two things a step (reading the rows, and the
// call). The step it is at is known by its row's id, never its place, so rows
// reordered, added or taken away while a step is worked leave that step where it
// was; the next is the one after it as the rows stand once it ends, or, where its
// row was taken away, the first after it of those read before that are left.
//
// A step says where the process goes: the next, back to an earlier step (which
// withdraws every approval after it), past an optional one, or a stop. Past a
// hundred steps in one run, it hands the rest on to a call of itself.
//
//   mw apply std/guided --project shop --param title=Brief --param channel=shop

var FIELDS = {
  title: { type: "text", required: true },
  order: { type: "number" },
  learn: { type: "text" },
  // An agent by its name, or `role:<role>`: whoever works the step. The process's agent where it says none.
  who: { type: "text" },
  // The checks that hold the step, each a fixed thing with a sentence for each way it fails: `file`, `sections`,
  // `tickets`, `team`, `sim` (its file a simulation's model that keeps to the contract).
  checks: { type: "list" },
  file: { type: "text" },
  // The sections its file is to have (`sections`), and the milestones its plan's tickets may be for (`tickets`).
  sections: { type: "list" },
  milestones: { type: "list" },
  // What the step ends on where not its agent's answer: `page:<id>`, the page revised; `file:<path>`, the file changed.
  ends: { type: "text" },
  // Whether a person presses its gate under `guided`: yes where it says nothing. Switching it off, and clearing what the
  // step `asks` a person before, have fewer people asked, and take `gates:write` (decision 0047).
  gate: { type: "flag", eases: { to: [false], takes: "gates:write" } },
  asks: { type: "choice", of: ["spend", "publish", "delete"], eases: { from: ["spend", "publish", "delete"], takes: "gates:write" } },
  optional: { type: "flag" },
  rounds: { type: "number" },
  // Whether what a person writes in the channel while the step is worked is handed to its agent to judge before its
  // gate (card 1487): yes where it says nothing.
  judges_words: { type: "flag" },
};

// The rows the cases are shown: three steps, the last optional.
var ROWS = [
  { id: "r1", title: "Purpose", order: 1, learn: "Say what it is for.", who: "", checks: [], file: "", sections: [], milestones: [], ends: "", gate: true, asks: "", optional: false, rounds: 0 },
  { id: "r2", title: "Spec", order: 2, learn: "Write the spec.", who: "", checks: ["file"], file: "spec.md", sections: [], milestones: [], ends: "", gate: true, asks: "", optional: false, rounds: 0 },
  { id: "r3", title: "Plan", order: 3, learn: "Write the plan.", who: "", checks: [], file: "", sections: [], milestones: [], ends: "", gate: true, asks: "", optional: true, rounds: 0 },
];

var meta = {
  name: "std/guided",
  version: 2,
  description: "A guided process: steps that are rows of a table, each worked by an agent, checked, and gated as the project's mode says.",
  takes: [
    { name: "project", label: "Project", kind: "text", says: "The project whose process this is." },
    { name: "title", label: "Title", kind: "text", default: "", says: "What the process is called, as its agent and its gates say it." },
    { name: "table", label: "Table", kind: "text", default: "steps", says: "The table of its steps, made with its fields where there is none." },
    { name: "channel", label: "Channel", kind: "text", default: "", says: "The channel its gates and questions are asked in; the project's where none is named." },
    { name: "agent", label: "Agent", kind: "text", default: "", says: "The agent that works a step whose row names none: an agent by its name, or `role:<role>`." },
    { name: "mode", label: "Gate mode", choices: ["", "guided", "autopilot"], kind: "text", default: "", says: "How its gates are pressed, where it is not the project's mode (`run-mode`, read as it begins and at each gate): `guided`, a person presses each gate; `autopilot`, a gate passes as its checks pass and a person is asked only when rounds run out or for spending, publishing or deleting. It asks more people than the project's mode and never fewer: under the project's `guided` a person presses, whatever it says. Under the project's `agent` or `direct` it works no step." },
    { name: "rounds", label: "Rounds", kind: "number", default: 3, says: "How many rounds a step is given where its row says none." },
    { name: "within", label: "Time limit", kind: "text", default: "", says: "How long one round's turn may take, as `30m`; as long as it takes where none is said. An external agent is waited for the least of this and `waits`." },
    { name: "waits", label: "How long to wait", kind: "text", default: "1d", says: "How long an external agent, or a step that ends on a page or a file, is waited for in one round, as `1d`." },
    { name: "from", label: "Starting point", kind: "text", default: "", says: "The row it begins at, by its id: where a process handed on goes on. The first step where none is said." },
    { name: "approved", label: "Approved", kind: "list", default: [], says: "The steps already approved, by their rows' ids, where a process handed on goes on." },
    { name: "defaults", label: "Defaults", kind: "list", default: [], says: "The steps its table is given where it has none, each its cells as a row says them: what a blueprint built on it starts with, which a person then edits." },
    { name: "changes", label: "Changes", kind: "text", default: "", says: "What a person asked for, given to the first step it works: where a process built on it goes back to a step with changes." },
    { name: "fuel", label: "Fuel", kind: "number", default: 0, says: "How much one call of a model may spend where a step checks one (`sim`); the engine's usual where none is said. A process that makes a simulation hands on the fuel its sweep is given." },
  ],
  does: ["collection.ensure", "rows.read", "record.add"],
  holds: ["records", "projects", "blueprints"],
  ends: ["done", "stopped"],
  cases: [
    {
      name: "it makes its table, and reads its steps",
      view: { about: about({}), done: [ended("table", "collection.ensure", {})] },
      answer: { do: [tableOf(), readOf(0)] },
    },
    {
      name: "the first step is called first",
      view: { about: about({}), done: [ended("table", "collection.ensure", {}), ended("rows-0", "rows.read", { rows: ROWS })] },
      answer: { do: [tableOf(), readOf(0), stepOf(0, "r1", 1, [])] },
    },
    {
      name: "a step that went on is followed by the one after it as the rows stand now, its own place kept by its id",
      view: {
        about: about({}),
        done: [
          ended("table", "collection.ensure", {}), ended("rows-0", "rows.read", { rows: ROWS }),
          ended("step-0", "call", { went: "next" }),
          ended("rows-1", "rows.read", { rows: [ROWS[2], ROWS[0], ROWS[1]].map(function (row, at) { return over(row, { order: at + 1 }); }) }),
        ],
      },
      answer: { do: [
        tableOf(), readOf(0), stepOf(0, "r1", 1, []), readOf(1),
        stepOf(1, "r2", 3, [{ id: "r3", title: "Plan" }, { id: "r1", title: "Purpose" }], [over(ROWS[1], { order: 3 })]),
      ] },
    },
    {
      name: "going back withdraws every approval after the step gone back to",
      view: {
        about: about({}),
        done: [
          ended("table", "collection.ensure", {}), ended("rows-0", "rows.read", { rows: ROWS }), ended("step-0", "call", { went: "next" }),
          ended("rows-1", "rows.read", { rows: ROWS }), ended("step-1", "call", { went: "next" }),
          ended("rows-2", "rows.read", { rows: ROWS }), ended("step-2", "call", { went: "back", to: "r1" }),
          ended("rows-3", "rows.read", { rows: ROWS }),
        ],
      },
      answer: { do: [
        tableOf(), readOf(0), stepOf(0, "r1", 1, []), readOf(1), stepOf(1, "r2", 2, [{ id: "r1", title: "Purpose" }]),
        readOf(2), stepOf(2, "r3", 3, [{ id: "r1", title: "Purpose" }, { id: "r2", title: "Spec" }]), readOf(3),
        stepOf(3, "r1", 1, []),
      ] },
    },
    {
      name: "past the last step it is done, with what was approved",
      view: {
        about: about({}),
        done: [
          ended("table", "collection.ensure", {}), ended("rows-0", "rows.read", { rows: [ROWS[0]] }), ended("step-0", "call", { went: "next" }),
          ended("rows-1", "rows.read", { rows: [ROWS[0]] }),
        ],
      },
      answer: { end: "done", said: { approved: ["r1"], skipped: [], steps: 1 } },
    },
  ],
};

function about(more) {
  var given = { project: "shop", title: "Brief", table: "steps", channel: "shop", agent: "role:writer", mode: "autopilot", rounds: 3, within: "30m", waits: "1d", from: "", approved: [] };
  for (var key in more) given[key] = more[key];
  return given;
}
function over(row, more) {
  var copy = {};
  for (var key in row) copy[key] = row[key];
  for (var key2 in more) copy[key2] = more[key2];
  return copy;
}
function ended(key, does, output) {
  return { key: key, do: does, status: "ended", output: output };
}
function tableOf() {
  return { key: "table", must: true, do: "collection.ensure", with: {
    name: "steps", project: "shop", steers: "agents", fields: FIELDS, views: { steps: { kind: "table" } }, holds: false,
  } };
}
function readOf(n) {
  return { key: "rows-" + n, must: true, do: "rows.read", with: { project: "shop", collection: "steps", fill: { gate: true, judges_words: true } } };
}
function stepOf(n, id, place, earlier, rows) {
  var row = cells((rows || ROWS).filter(function (one) { return one.id === id; })[0]);
  return { key: "step-" + n, must: true, do: "call", with: { blueprint: "std/guided-step", as: "step-" + n, with: {
    project: "shop", process: "Brief", row: id, step: row, place: place, of: 3, earlier: earlier, channel: "shop",
    agent: "role:writer", mode: "autopilot", rounds: 3, within: "30m", waits: "1d",
  } } };
}


var WAIT = {};

// The project's mode, as its rows say it where it has any (`run-mode`); `autopilot` where it has none. Guided where any
// of them says so: a row added beside the project's never has fewer people asked (decision 0047).
function modeOf(read) {
  var rows = read && !read.failed ? read.rows || [] : [];
  if (rows.some(function (row) { return row.mode === "guided"; })) return "guided";
  var mode = rows.length ? rows[0].mode : "";
  return ["autopilot", "agent", "direct"].indexOf(mode) >= 0 ? mode : "autopilot";
}

function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, must: true, do: does, with: given });
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};
// One that may fail, its failure read as what it says: `{ failed: why }`.
Steps.prototype.tried = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given });
  var one = this.done[key];
  if (!one || one.status === "in hand") throw WAIT;
  if (one.status === "ended") return one.output || {};
  return { failed: one.why || "it failed" };
};

// How many steps one run comes to before it hands the rest on: two decisions each, well under 256.
var MOST_STEPS = 100;

// The rows in the order they stand: by `order`, then as they were read.
function ordered(rows) {
  return (rows || []).map(function (row, at) { return { row: row, at: at }; }).sort(function (a, b) {
    var x = typeof a.row.order === "number" ? a.row.order : 0, y = typeof b.row.order === "number" ? b.row.order : 0;
    return x !== y ? x - y : a.at - b.at;
  }).map(function (one) { return one.row; });
}

function placeOf(rows, id) {
  for (var i = 0; i < rows.length; i++) if (rows[i].id === id) return i;
  return -1;
}

// The step after `id` as the rows stand now; where its row was taken away, the first after it of those read before
// that are still there.
function after(rows, before, id) {
  var at = placeOf(rows, id);
  if (at >= 0) return rows[at + 1] || null;
  var was = placeOf(before, id);
  for (var i = was + 1; was >= 0 && i < before.length; i++) {
    var still = placeOf(rows, before[i].id);
    if (still >= 0) return rows[still];
  }
  return null;
}

// What a step is handed of its row: its cells, as it was read.
function cells(row) {
  var copy = {};
  for (var key in row) if (key !== "id") copy[key] = row[key];
  return copy;
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var table = about.table || "steps";
  try {
    s.need("table", "collection.ensure", {
      name: table, project: about.project, steers: "agents", fields: FIELDS,
      views: (function () { var v = {}; v[table] = { kind: "table" }; return v; })(),
      // Its steps are worked as it goes, and it ends with its last: it is not kept running for its table (card 1488).
      holds: false,
    });
    // A table with no steps is given the defaults it was handed, once: a person edits them from then on.
    if ((about.defaults || []).length) {
      var had = s.need("had", "rows.read", { project: about.project, collection: table });
      if (!(had.rows || []).length) {
        var seeded = { key: "seeded", must: true, do: "record.add", with: {}, each: about.defaults.map(function (row) {
          return { project: about.project, collection: table, fields: row };
        }) };
        s.decided.push(seeded);
        var one = s.done.seeded;
        if (!one || one.status !== "ended") throw WAIT;
      }
    }
    // Where its agent decides or a person directs the work, there is no guided process: it works no step.
    if (!about.mode) {
      var moded = s.tried("mode", "rows.read", { project: about.project, collection: "run-mode" });
      var mode = modeOf(moded);
      if (mode === "agent" || mode === "direct") return { end: "stopped", said: { approved: [], skipped: [], steps: 0, unguided: mode } };
    }
    var approved = (about.approved || []).slice();
    var skipped = [];
    var before = [];
    var at = null;
    for (var n = 0; ; n++) {
      var rows = ordered(s.need("rows-" + n, "rows.read", { project: about.project, collection: table, fill: { gate: true, judges_words: true } }).rows);
      var step;
      if (n === 0) step = about.from ? rows[placeOf(rows, about.from)] || null : rows[0] || null;
      else if (at.went === "back") step = rows[placeOf(rows, at.to)] || null;
      else if (at.went === "again") step = rows[placeOf(rows, at.row)] || after(rows, before, at.row);
      else step = after(rows, before, at.row);
      if (!step) return { end: "done", said: { approved: approved, skipped: skipped, steps: rows.length } };
      if (n >= MOST_STEPS) {
        var rest = s.need("rest", "call", { blueprint: "std/guided", as: "rest", with: {
          project: about.project, title: about.title, table: table, channel: about.channel, agent: about.agent,
          mode: about.mode, rounds: about.rounds, within: about.within, waits: about.waits, from: step.id, approved: approved,
          fuel: about.fuel || 0,
        } });
        return { end: rest.stopped ? "stopped" : "done", said: rest };
      }
      var place = placeOf(rows, step.id);
      var given = {
        project: about.project, process: about.title, row: step.id, step: cells(step), place: place + 1, of: rows.length,
        earlier: rows.slice(0, place).map(function (one) { return { id: one.id, title: one.title }; }),
        channel: about.channel, agent: about.agent, mode: about.mode, rounds: about.rounds, within: about.within,
        waits: about.waits,
      };
      if (n === 0 && about.changes) given.changes = about.changes;
      // What a model's check may spend, where the process was told (card 1489).
      if (about.fuel > 0) given.fuel = about.fuel;
      if (at && at.went === "again" && at.row === step.id) {
        if (at.reasons && at.reasons.length) given.reasons = at.reasons;
        if (at.changes) given.changes = at.changes;
      }
      var went = s.need("step-" + n, "call", { blueprint: "std/guided-step", as: "step-" + n, with: given });
      if (went.went === "stop") return { end: "stopped", said: { approved: approved, skipped: skipped, steps: rows.length, stopped: step.id } };
      if (went.went === "back") {
        // Going back withdraws the approval of the step gone back to and of every one after it.
        var to = placeOf(rows, went.to);
        var later = rows.slice(to >= 0 ? to : 0).map(function (one) { return one.id; });
        approved = approved.filter(function (id) { return later.indexOf(id) < 0; });
        skipped = skipped.filter(function (id) { return later.indexOf(id) < 0; });
      } else if (went.went === "skip") skipped.push(step.id);
      else if (went.went === "next" && approved.indexOf(step.id) < 0) approved.push(step.id);
      at = { went: went.went, to: went.to, row: step.id, reasons: went.reasons, changes: went.changes };
      before = rows;
    }
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
