// std/pipeline: what runs a project's pipelines, the rows of its
// `triggers`, each a pipeline (a blueprint of the project's,
// `pipelines/<name>`) and what runs it: somebody asking (`hand`), a branch
// of its repository moving (`branch`), a card coming to a column
// (`column`), so long after it last ran (`every`), or a time of day with
// its zone (`at`). It is a table, and not handlers each pipeline writes,
// because a pipeline run again is applied over, which would end its own
// handlers with it.
//
// A run is a call of the pipeline under the row's key and environment,
// handed only what the pipeline takes: which rows fire, under which key
// and with what is a block's (`triggers.fired`). Every run first asks the
// project's pool for pipelines for a place by its key, so a run under a
// key another run has waits for it, and no more than `at_once` go at
// once. Somebody who asks by hand is asked first whether they hold what
// the pipeline runs with: it runs with the authority of whoever applied
// this. What goes by the clock is a wait for each row of `every`
// (`std/later`, begun again each time it is over) and a child that hears
// the time of day for each row of `at` (`std/pipeline-at`).
//
// What `blueprints/std/pipeline.bp` and `std/pipeline-timed` did, as one
// behaviour. Its handlers take turns, but for a run's, which take turns
// by key.

var meta = {
  name: "std/pipeline",
  version: "5",
  takes: [
    { name: "project", kind: "text", sentence: "The project whose pipelines these are." },
    {
      name: "at_once", kind: "number", default: 2,
      sentence: "How many pipelines of the project run at once; one under a key another runs under always waits for it.",
    },
  ],
  one_at_a_time: true,
  hears: [
    // The rows are gone by as it is first there, as the daemon starts
    // (what follows branches is asked again then), and as one of them is
    // added, changed or taken away.
    { name: "first", on: "instance.active", scope: "own" },
    { name: "started", on: "system.started" },
    { name: "changed", on: "record.*", where: { project: "${params.project}", collection: "triggers" } },
    // Somebody asked for a pipeline to run, from outside.
    { name: "asked", on: "pipeline.asked", where: { project: "${params.project}" }, outside: true },
    // A branch of the project's repository moved to a commit.
    { name: "moved", on: "project.branch.moved", where: { project: "${params.project}" } },
    // A card came to a column.
    { name: "came", on: "board.item.moved", where: { project: "${params.project}" } },
    // The time of day a row says came (`std/pipeline-at`).
    { name: "due", on: "pipeline.due", scope: "own" },
    // So long after it last ran: what waited for a row of `every` is over.
    { name: "waited", on: "instance.finished", scope: "own", where: { status: "done" } },
    // A run's turn has come, by its key.
    { name: "go", on: "pipeline.fired", scope: "own", turn: "${event.data.key}" },
  ],
  does: [
    "collection.ensure", "rows.read", "triggers.fired", "triggers.timed", "triggers.refused", "actor.holds",
    "inbox.tell", "branches.follow", "approval.ask",
  ],
  holds: ["board", "channels", "agents", "shell", "projects", "secrets", "blueprints", "records", "fleet", "inbox"],
  ends: ["done"],
  cases: [
    {
      name: "a card come to a column fires what its rows say",
      view: {
        about: { project: "shop", at_once: 2 },
        heard: { topic: "board.item.moved", data: { id: "shop-1", to: "review" } },
        done: [
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "fired", do: "triggers.fired", status: "ended", output: {
            fires: [{ row: "r1", pipeline: "pipelines/gates", key: "gates", environment: "", with: {}, asks: false }],
            refused: [],
          } },
        ],
      },
      answer: { do: [
        { key: "rows", do: "rows.read", with: { project: "shop", collection: "triggers" } },
        { key: "fired", do: "triggers.fired", with: { rows: [], on: "column", column: "review", item: "shop-1" } },
        { key: "fire-1", do: "emit", with: {
          topic: "pipeline.fired", project: "shop", row: "r1", pipeline: "pipelines/gates", key: "gates",
          environment: "", with: {}, asks: false,
        } },
      ] },
    },
    {
      name: "a run asks its place first",
      view: {
        about: { project: "shop", at_once: 2 },
        heard: { topic: "pipeline.fired", data: { key: "gates", pipeline: "pipelines/gates", with: {} } },
      },
      answer: { do: [{ key: "place", do: "wait", with: {
        event: "pool.granted",
        where: "event.data.pool == 'shop/pipelines' && event.data.as == 'gates'",
        say: { topic: "pool.asked", pool: "shop/pipelines", as: "gates", about: "pipelines/gates" },
      } }] },
    },
  ],
};

var FIELDS = {
  title: { type: "text" },
  pipeline: { type: "text", required: true, takes: "blueprints:run" },
  on: { type: "choice", of: ["hand", "branch", "column", "every", "at"], required: true, takes: "blueprints:run" },
  branch: { type: "text", takes: "blueprints:run" },
  column: { type: "text", takes: "blueprints:run" },
  every: { type: "text", takes: "blueprints:run" },
  at: { type: "text", zoned: true, takes: "blueprints:run" },
  key: { type: "text", takes: "blueprints:run" },
  // The environment its runs are under. They are started as whoever
  // applied this, whom the environment's rule of who approves may name,
  // so saying it takes what saying that rule takes.
  environment: { type: "text", takes: ["blueprints:run", "environments:secrets"] },
  // Who last wrote it, which the factory writes: a run under an
  // environment whose rule says who approves waits for one of them
  // unless whoever wrote it is one of them (`triggers.fired`).
  environment_by: { type: "text", quiet: true, hidden: true, writer_of: "environment" },
  // What more the pipeline is handed, each `name=value`: a value may reach
  // a command or name a secret, so saying it takes what those take.
  with: { type: "list", takes: ["blueprints:run", "shell", "secrets:use"] },
  paused: { type: "flag", takes: "blueprints:run" },
};

var HISTORY = {
  "record.created": "{actor} added it",
  "record.updated": "{actor} changed its {changed}",
  "record.removed": "{actor} took it away",
};

function next(view) {
  var about = view.about || {};
  var heard = view.heard || {};
  var data = heard.data || {};
  var steps = new Steps(view);
  var project = about.project;
  switch (heard.topic) {
    case undefined:
    case null:
      return set_up(steps, about);
    case "instance.active":
      if ((heard.source || {}).instance !== (view.instance || {}).id) return ended();
      return timed(steps, project, "", "t") || ended();
    case "system.started":
      return timed(steps, project, "", "t") || ended();
    case "pipeline.asked":
      return asked(steps, project, heard);
    case "project.branch.moved":
      if (!data.to) return ended();
      return fired(steps, project, { on: "branch", branch: data.branch, commit: data.to }) || ended();
    case "board.item.moved":
      return fired(steps, project, { on: "column", column: data.to, item: data.id }) || ended();
    case "pipeline.due":
      return fired(steps, project, { on: "due", row: data.row }) || ended();
    case "instance.finished":
      return waited(steps, project, data);
    case "pipeline.fired":
      return go(steps, project, data);
    default:
      if (/^record\./.test(heard.topic || "")) return timed(steps, project, data.id || "", "t") || ended();
      return ended();
  }
}

function ended() {
  return { end: "done", said: {} };
}

// The table of what runs which pipeline, and the project's pool for
// pipelines, which every run asks for a place by its key.
function set_up(steps, about) {
  var table = {
    name: "triggers", project: about.project, fields: FIELDS, views: { triggers: { kind: "table" } },
    history: HISTORY,
  };
  if (!steps.need("table", "collection.ensure", table)) return steps.answer();
  var pool = { name: about.project + "/pipelines", project: about.project, limit: about.at_once };
  if (!steps.need("pool", "call", { blueprint: "std/pool", as: "pool", with: pool })) return steps.answer();
  return ended();
}

// What goes by the clock and by a branch, made so as the rows say. Called
// again with nothing changed it changes nothing: what waits goes on
// waiting. A row that no longer goes by the clock has what waited for it
// stopped. Nothing, once it is done; else the answer to give meanwhile.
function timed(steps, project, row, at) {
  var rows = steps.need(at + "-rows", "rows.read", { project: project, collection: "triggers" });
  if (!rows) return steps.answer();
  var timed = steps.need(at + "-timed", "triggers.timed", { rows: rows.rows, row: row });
  if (!timed) return steps.answer();
  var waiting = false;
  var each = function (key, does, given) {
    if (!steps.decide(key, does, given)) waiting = true;
  };
  if (timed.follows) each(at + "-followed", "branches.follow", {});
  (timed.every || []).forEach(function (one, n) {
    each(at + "-every-" + (n + 1), "start", {
      blueprint: "std/later", as: "every-" + one.id, with: { after: one.after, about: one.id },
    });
  });
  (timed.at || []).forEach(function (one, n) {
    each(at + "-at-" + (n + 1), "start", {
      blueprint: "std/pipeline-at", as: "at-" + one.id, with: { project: project, row: one.id, at: one.at },
    });
  });
  if (row && !timed.row_every) each(at + "-unwaited", "stop", { instance: "every-" + row, missing_ok: true });
  if (row && !timed.row_at) each(at + "-unheard", "stop", { instance: "at-" + row, missing_ok: true });
  (timed.wrong || []).forEach(function (one, n) {
    each(at + "-wrong-" + (n + 1), "emit", { topic: "pipeline.refused", project: project, row: one.id, says: one.says });
  });
  return waiting ? steps.answer() : null;
}

// Which rows fire for what was heard, each said for its run to ask its
// place (`pipeline.fired`), and each that cannot be run said with why.
// Nothing, once it is done; else the answer to give meanwhile.
function fired(steps, project, asked) {
  var rows = steps.need("rows", "rows.read", { project: project, collection: "triggers" });
  if (!rows) return steps.answer();
  var given = { rows: rows.rows };
  for (var name in asked) given[name] = asked[name];
  var fired = steps.need("fired", "triggers.fired", given);
  if (!fired) return steps.answer();
  var waiting = fire(steps, project, fired.fires, null);
  (fired.refused || []).forEach(function (one, n) {
    var said = { topic: "pipeline.refused", project: project, row: one.row, says: one.says };
    if (!steps.decide("refused-" + (n + 1), "emit", said)) waiting = true;
  });
  steps.fired = fired;
  return waiting ? steps.answer() : null;
}

// Each run that is due, said for the run to ask its place; whether any is
// still being said.
function fire(steps, project, fires, asked) {
  var waiting = false;
  (fires || []).forEach(function (one, n) {
    var said = {
      topic: "pipeline.fired", project: project, row: one.row, pipeline: one.pipeline, key: one.key,
      environment: one.environment, with: one.with, asks: one.asks,
    };
    if (asked !== null) said.asked = asked;
    if (!steps.decide("fire-" + (n + 1), "emit", said)) waiting = true;
  });
  return waiting;
}

// Somebody asked for a pipeline to run, from outside: it runs where a row
// runs it by hand and they hold what it runs with.
function asked(steps, project, heard) {
  var data = heard.data || {};
  var by = (heard.source || {}).actor;
  var pipeline = data.pipeline || "";
  var rows = steps.need("rows", "rows.read", { project: project, collection: "triggers" });
  if (!rows) return steps.answer();
  var fired = steps.need("fired", "triggers.fired", {
    rows: rows.rows, on: "hand", pipeline: pipeline, with: data.with === undefined ? null : data.with, by: by,
  });
  if (!fired) return steps.answer();
  var may = null;
  if (fired.says === "") {
    may = steps.decide("may", "actor.holds", { actor: by, scope: "blueprints:run", scopes: fired.holds });
    if (!may) return steps.answer();
  }
  var holds = may !== null && may.status === "ended" && (may.output || {}).holds;
  if (holds) {
    if (fire(steps, project, fired.fires, data.asked || "")) return steps.answer();
    return ended();
  }
  // Where nothing runs, why, in a sentence; said, and told to whoever asked.
  var lacks = may !== null && may.status === "ended" ? (may.output || {}).lacks || [] : [];
  var why = steps.need("why", "triggers.refused", { pipeline: pipeline, says: fired.says, lacks: lacks });
  if (!why) return steps.answer();
  var refused = {
    topic: "pipeline.refused", project: project, pipeline: pipeline, by: by, asked: data.asked || "",
    says: why.says, lacks: lacks,
  };
  if (!steps.need("refused", "emit", refused)) return steps.answer();
  if (!steps.decide("told", "inbox.tell", { to: by, says: why.says, why: "refused" })) return steps.answer();
  return ended();
}

// What waited for a row of `every` is over: it fires, and waits again
// where its row still says so.
function waited(steps, project, data) {
  var meanwhile = fired(steps, project, { on: "due", key: data.key || "" });
  if (meanwhile) return meanwhile;
  if (steps.fired && steps.fired.due !== "") return timed(steps, project, "", "again") || ended();
  return ended();
}

// A run's turn has come: a place in the project's pool by its key, a
// go-ahead first where its environment's rule says, the pipeline called
// under its key and environment, and the place given back however the
// run ended.
function go(steps, project, data) {
  var pool = project + "/pipelines";
  var place = steps.need("place", "wait", {
    event: "pool.granted",
    where: "event.data.pool == '" + pool + "' && event.data.as == '" + data.key + "'",
    say: { topic: "pool.asked", pool: pool, as: data.key, about: data.pipeline },
  });
  if (!place) return steps.answer();
  var approved = null;
  if (data.asks) {
    approved = steps.decide("approved", "approval.ask", {
      says: "A run of " + data.pipeline + " by a row of the project's triggers.", environment: data.environment,
    });
    if (!approved) return steps.answer();
  }
  if (approved === null || approved.status === "ended") {
    var call = { blueprint: data.pipeline, as: data.key, with: data.with || {} };
    if (data.environment) call.environment = data.environment;
    if (!steps.decide("ran", "call", call)) return steps.answer();
  }
  if (!steps.need("given", "emit", { topic: "pool.released", pool: pool, as: data.key })) return steps.answer();
  return ended();
}

// What has been decided so far, a step at a time: each decided only once
// the one before it has settled, as a text's steps go one after another.
function Steps(view) {
  this.done = {};
  var done = this.done;
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
  this.failing = null;
}
// Decides `key`, and gives what it came to once it has settled (ended or failed).
Steps.prototype.decide = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given || {} });
  var done = this.done[key];
  return done && done.status !== "in hand" ? done : null;
};
// The same, for what it cannot go on without: what it gave, once it has
// ended; where it failed, the run fails with what it said.
Steps.prototype.need = function (key, does, given) {
  var done = this.decide(key, does, given);
  if (!done) return null;
  if (done.status === "ended") return done.output || {};
  this.failing = { key: key, why: done.why || "" };
  return null;
};
Steps.prototype.answer = function () {
  if (this.failing) {
    this.decided.push({ key: this.failing.key + "-failed", do: "fail", with: { message: this.failing.why } });
  }
  return { do: this.decided };
};
