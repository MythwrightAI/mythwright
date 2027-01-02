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
// blueprint. Its handlers take turns, but for a run's, which take turns
// by key.
//
// What is said for each of the rows is one decision over them (`fire`,
// `refused`, `wrong`), however many rows there are. What is started for
// each row of the clock is a decision of its own, since a start is the
// run's own and never one of a list: those are begun sixteen at a time,
// as many as a run may have in hand, the next as each before has begun.
//
// A row that goes by the clock and runs nothing as it comes due is told in
// the inbox of whoever applied this, and not only said among failed runs:
// one whose pipeline cannot be run (`missed`), and a run of what keeps the
// clock's rows that failed (`slipped`).

// What the cases are given: twenty rows that go by the clock, and what
// waits for one of them.
var EVERY = [];
for (var row = 1; row <= 20; row++) EVERY.push({ id: "r" + row, after: "1h" });
function later(one, n) {
  return { key: "t-every-" + (n + 1), do: "start", with: {
    blueprint: "std/later", as: "every-" + one.id, with: { after: one.after, about: one.id },
  } };
}

// What it says (`pipeline.*`, and asking its pool for a place and giving it back), what its pool says (`std/pool`) and
// what waits for a row of `every` says as it is over (`std/later`), each as whoever applied it.
var SAYS = [
  "pipeline.fired", "pipeline.refused", "pool.asked", "pool.released",
  "pool.granted", "pool.waiting", "pool.listening", "pool.paused", "pool.open", "pool.fill", "later.over",
];

var meta = {
  name: "std/pipeline",
  // 7: each field of `triggers` said in words, shown only where how it runs needs it, and the table declared again as
  // the instance comes up, so a factory from before reads it so (card 1092). 8: it requires `emit` of whoever applies
  // it, and holds `secrets:use`, a scope there is, in place of `secrets` (card 1570). 9: what comes due is said by the
  // factory (`std/pipeline-at` 4), it requires each topic it and its children say and not the whole of `emit`, and a
  // row of the clock that runs nothing as it comes due is told whoever applied it (card 1573). 11: what somebody hands a
  // pipeline as they ask for it is asked of them, by where the asking came from too, and a run is due only where this
  // says so itself, never where a pipeline it runs does (card 1917).
  version: "11",
  // A keeper: what a person acts on is the pipelines it runs, each a process of its own labelled `pipeline` (card 901).
  labels: ["keeper"],
  process_name: "Runs the pipelines of its triggers",
  description: "Runs a project's pipelines as the rows of its triggers say: by hand, as a branch moves, as a card comes to a column, on a timer or at a time of day.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project whose pipelines these are." },
    {
      name: "at_once", label: "At once", kind: "number", default: 2,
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
    // A run of its own or of what it started failed: one of what goes by the clock is told whoever applied this.
    { name: "slipped", on: "run.failed", scope: "own" },
  ],
  does: [
    "collection.ensure", "rows.read", "triggers.fired", "triggers.timed", "triggers.refused", "actor.holds",
    "inbox.tell", "branches.follow", "approval.ask",
  ],
  holds: ["board", "channels", "agents", "shell", "projects", "secrets:use", "blueprints", "records", "fleet", "inbox"],
  // What it, the pool it asks and its timers say is said as whoever applied it, so they hold each topic, and may put a
  // line in their own inbox (what is refused them and what comes due and runs nothing): asked as it is applied, and
  // refused there by name, never first found wanting as a row comes due (card 1570). Each topic by its name, so a key
  // that holds just those is let in (card 1573); that the time of day came is the factory's own (`triggers.due`).
  requires: SAYS.map(function (topic) { return "emit:" + topic; }).concat(["inbox:write"]),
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
        { key: "fire", do: "emit", with: { topic: "pipeline.fired", project: "shop" }, each: [
          { row: "r1", pipeline: "pipelines/gates", key: "gates", environment: "", with: {}, asks: false },
        ] },
      ] },
    },
    {
      name: "what fires and what cannot be run are each one decision, however many rows",
      view: {
        about: { project: "shop", at_once: 2 },
        heard: { topic: "board.item.moved", data: { id: "shop-1", to: "review" } },
        done: [
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "fired", do: "triggers.fired", status: "ended", output: {
            fires: [
              { row: "r1", pipeline: "pipelines/a", key: "a", environment: "", with: {}, asks: false },
              { row: "r2", pipeline: "pipelines/b", key: "b", environment: "", with: {}, asks: false },
            ],
            refused: [{ row: "r3", says: "No." }, { row: "r4", says: "Nor this." }],
          } },
        ],
      },
      answer: { do: [
        { key: "rows", do: "rows.read", with: { project: "shop", collection: "triggers" } },
        { key: "fired", do: "triggers.fired", with: { rows: [], on: "column", column: "review", item: "shop-1" } },
        { key: "fire", do: "emit", with: { topic: "pipeline.fired", project: "shop" }, each: [
          { row: "r1", pipeline: "pipelines/a", key: "a", environment: "", with: {}, asks: false },
          { row: "r2", pipeline: "pipelines/b", key: "b", environment: "", with: {}, asks: false },
        ] },
        { key: "refused", do: "emit", with: { topic: "pipeline.refused", project: "shop" }, each: [
          { row: "r3", says: "No." }, { row: "r4", says: "Nor this." },
        ] },
      ] },
    },
    {
      name: "a run begun where each fired was a decision of its own goes on so",
      view: {
        about: { project: "shop", at_once: 2 },
        heard: { topic: "board.item.moved", data: { id: "shop-1", to: "review" } },
        done: [
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "fired", do: "triggers.fired", status: "ended", output: {
            fires: [
              { row: "r1", pipeline: "pipelines/a", key: "a", environment: "", with: {}, asks: false },
              { row: "r2", pipeline: "pipelines/b", key: "b", environment: "", with: {}, asks: false },
            ],
            refused: [],
          } },
          { key: "fire-1", do: "emit", status: "ended", output: {} },
        ],
      },
      answer: { do: [
        { key: "rows", do: "rows.read", with: { project: "shop", collection: "triggers" } },
        { key: "fired", do: "triggers.fired", with: { rows: [], on: "column", column: "review", item: "shop-1" } },
        { key: "fire-1", do: "emit", with: {
          topic: "pipeline.fired", project: "shop", row: "r1", pipeline: "pipelines/a", key: "a", environment: "",
          with: {}, asks: false,
        } },
        { key: "fire-2", do: "emit", with: {
          topic: "pipeline.fired", project: "shop", row: "r2", pipeline: "pipelines/b", key: "b", environment: "",
          with: {}, asks: false,
        } },
      ] },
    },
    {
      name: "rows of the clock are begun sixteen at a time",
      view: {
        about: { project: "shop", at_once: 2 },
        heard: { topic: "system.started", data: {} },
        done: [
          { key: "t-rows", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "t-timed", do: "triggers.timed", status: "ended", output: {
            follows: false, every: EVERY, at: [], wrong: [{ id: "r99", says: "No." }],
          } },
        ],
      },
      answer: { do: [
        { key: "t-rows", do: "rows.read", with: { project: "shop", collection: "triggers" } },
        { key: "t-timed", do: "triggers.timed", with: { rows: [], row: "" } },
      ].concat(EVERY.slice(0, 16).map(later)) },
    },
    {
      name: "and the next once one of those has begun",
      view: {
        about: { project: "shop", at_once: 2 },
        heard: { topic: "system.started", data: {} },
        done: [
          { key: "t-rows", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "t-timed", do: "triggers.timed", status: "ended", output: {
            follows: false, every: EVERY, at: [], wrong: [{ id: "r99", says: "No." }],
          } },
          { key: "t-every-1", do: "start", status: "ended", output: {} },
        ].concat(EVERY.slice(1, 16).map(function (one, n) {
          return { key: "t-every-" + (n + 2), do: "start", status: "in hand" };
        })),
      },
      answer: { do: [
        { key: "t-rows", do: "rows.read", with: { project: "shop", collection: "triggers" } },
        { key: "t-timed", do: "triggers.timed", with: { rows: [], row: "" } },
      ].concat(EVERY.slice(0, 17).map(later)) },
    },
    {
      name: "a row of the clock that comes due and cannot run is told whoever applied this, about its row",
      view: {
        about: { project: "shop", at_once: 2 },
        heard: { topic: "pipeline.due", data: { project: "shop", row: "r1" } },
        done: [
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "fired", do: "triggers.fired", status: "ended", output: {
            fires: [], refused: [{ row: "r1", says: "there is no pipeline called `pipelines/gone` that may be run here" }],
          } },
        ],
      },
      answer: { do: [
        { key: "rows", do: "rows.read", with: { project: "shop", collection: "triggers" } },
        { key: "fired", do: "triggers.fired", with: { rows: [], on: "due", row: "r1" } },
        { key: "refused", do: "emit", with: { topic: "pipeline.refused", project: "shop" }, each: [
          { row: "r1", says: "there is no pipeline called `pipelines/gone` that may be run here" },
        ] },
        { key: "missed", do: "inbox.tell", with: { to: "applier", why: "missed" }, each: [{
          about: "r1",
          says: "A row of shop's triggers came due and ran nothing: there is no pipeline called `pipelines/gone` " +
            "that may be run here.",
        }] },
      ] },
    },
    {
      name: "what says a time of day came failing is told whoever applied this",
      view: {
        about: { project: "shop", at_once: 2 },
        heard: {
          topic: "run.failed", source: { instance: "in_9" },
          data: { blueprint: "std/pipeline-at@4", flow: "on.came", error: "step due: No.", reason: "No" },
        },
      },
      answer: { do: [{ key: "told", do: "inbox.tell", with: {
        to: "applier", why: "missed", about: "in_9",
        says: "A row of shop's triggers that goes by the clock ran nothing: saying that its time of day came failed: No.",
      } }] },
    },
    {
      name: "a pipeline that failed as it ran is passed by, since it says its own",
      view: {
        about: { project: "shop", at_once: 2 },
        heard: {
          topic: "run.failed", source: { instance: "in_7" },
          data: { blueprint: "pipelines/gates@abc", flow: "main", error: "No." },
        },
      },
      answer: { end: "done", said: {} },
    },
    {
      name: "a run asks its place first",
      view: {
        about: { project: "shop", at_once: 2 },
        instance: { id: "in_1" },
        heard: {
          topic: "pipeline.fired", source: { instance: "in_1" }, data: { key: "gates", pipeline: "pipelines/gates", with: {} },
        },
      },
      answer: { do: [{ key: "place", do: "wait", with: {
        event: "pool.granted",
        scope: "tree",
        where: "event.data.pool == 'shop/pipelines' && event.data.as == 'gates'",
        say: { topic: "pool.asked", pool: "shop/pipelines", as: "gates", about: "pipelines/gates" },
      } }] },
    },
    {
      name: "a run a pipeline it runs says is due is passed by",
      view: {
        about: { project: "shop", at_once: 2 },
        instance: { id: "in_1" },
        heard: {
          topic: "pipeline.fired", source: { instance: "in_7" }, data: { key: "gates", pipeline: "pipelines/gates", with: {} },
        },
      },
      answer: { end: "done", said: {} },
    },
    {
      name: "what somebody hands a pipeline by hand is looked at with who asked and where that came from",
      view: {
        about: { project: "shop", at_once: 2 },
        heard: {
          topic: "pipeline.asked", source: { actor: "user:ada", instance: "in_7", run: "run_7" },
          data: { project: "shop", pipeline: "pipelines/gates", with: { note: "now" } },
        },
        done: [{ key: "rows", do: "rows.read", status: "ended", output: { rows: [] } }],
      },
      answer: { do: [
        { key: "rows", do: "rows.read", with: { project: "shop", collection: "triggers" } },
        { key: "fired", do: "triggers.fired", with: {
          rows: [], on: "hand", pipeline: "pipelines/gates", with: { note: "now" }, by: "user:ada",
          source: { actor: "user:ada", instance: "in_7", run: "run_7" },
        } },
      ] },
    },
  ],
};

// Each said in words, with what it is for as its tip, and what only one way of running needs shown only where `on`
// says that way (card 1092; the owner, of a row: "im not sure i understand the on / with options here"). The row
// keeps the words it always kept.
var FIELDS = {
  title: { type: "text", label: "Name", description: "What the row is called where its runs are listed." },
  pipeline: {
    type: "text", required: true, takes: "blueprints:run", label: "Pipeline", offers: "blueprints",
    description: "The blueprint of the project's this row runs.",
  },
  on: {
    type: "choice", of: ["hand", "branch", "column", "every", "at"], required: true, takes: "blueprints:run",
    label: "Runs", description: "What sets the pipeline off.",
    labels: {
      hand: "By hand", branch: "As a branch moves", column: "As a card comes to a column", every: "Every…",
      at: "At a time of day",
    },
    descriptions: {
      hand: "When somebody asks for it: from its page, the command line or the API.",
      branch: "Each time the branch named under Branch moves to another commit.",
      column: "Each time a card comes to the column named under Column.",
      every: "So long after it last ran, as Every says: 30m, 1h, 1d.",
      at: "Each day at the time of day At says, in the project's zone.",
    },
  },
  branch: {
    type: "text", takes: "blueprints:run", label: "Branch", shown_if: { on: ["branch"] },
    description: "The branch of the project's repository whose moving runs it.",
  },
  column: {
    type: "text", takes: "blueprints:run", label: "Column", shown_if: { on: ["column"] },
    description: "The board's column a card comes to that runs it.",
  },
  every: {
    type: "text", takes: "blueprints:run", label: "Every", shown_if: { on: ["every"] },
    description: "How long after it last ran it runs again: 30m, 1h, 1d.",
  },
  at: {
    type: "text", zoned: true, takes: "blueprints:run", label: "At", shown_if: { on: ["at"] },
    description: "A time of day, in the project's zone, as 02:00.",
  },
  key: {
    type: "text", takes: "blueprints:run", label: "Key",
    description: "Runs under the same key go one at a time; empty, the pipeline's name is its key.",
  },
  // The environment its runs are under. They are started as whoever
  // applied this, whom the environment's rule of who approves may name,
  // so saying it takes what saying that rule takes.
  environment: {
    type: "text", takes: ["blueprints:run", "environments:secrets"], label: "Environment",
    description: "The environment its runs are under, with its variables and secrets.",
  },
  // Who last wrote it, which the factory writes: a run under an
  // environment whose rule says who approves waits for one of them
  // unless whoever wrote it is one of them (`triggers.fired`).
  environment_by: { type: "text", quiet: true, hidden: true, writer_of: "environment" },
  // What more the pipeline is handed, each `name=value`: a value may reach
  // a command or name a secret, so saying it takes what those take.
  with: {
    type: "list", takes: ["blueprints:run", "shell", "secrets:use"], label: "Handed to it",
    description: "What more the pipeline is handed, each name=value, as in version=1.2.",
  },
  paused: { type: "flag", takes: "blueprints:run", label: "Paused", description: "Nothing runs it while it is paused." },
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
      // The table declared again as it ships now, so one a version before declared reads as this one says (card 1092).
      if (!steps.need("declared", "collection.ensure", triggers(about))) return steps.answer();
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
      // Heard as its own are those of the pipelines it runs, which it started: a run is due only where it said so
      // itself, once what fires was asked, or a pipeline could name what nobody was asked of (card 1917).
      if ((heard.source || {}).instance !== (view.instance || {}).id) return ended();
      return go(steps, project, data);
    case "run.failed":
      return slipped(steps, project, heard);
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
function triggers(about) {
  return {
    name: "triggers", project: about.project, fields: FIELDS, views: { triggers: { kind: "table" } },
    history: HISTORY,
    // A row read in the order it is set up: what runs it, and then what it runs (card 1092).
    groups: [
      { "How it runs": ["on", "branch", "column", "every", "at", "paused"] },
      { "What it runs": ["pipeline", "with", "environment", "key"] },
    ],
  };
}

function set_up(steps, about) {
  if (!steps.need("table", "collection.ensure", triggers(about))) return steps.answer();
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
  var wrong = (timed.wrong || []).map(function (one) { return { row: one.id, says: one.says }; });
  if (said(steps, at + "-wrong", { topic: "pipeline.refused", project: project }, wrong)) waiting = true;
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
  var refused = (fired.refused || []).map(function (one) { return { row: one.row, says: one.says }; });
  if (said(steps, "refused", { topic: "pipeline.refused", project: project }, refused)) waiting = true;
  // A row of the clock whose time came and that cannot run is told whoever applied this, each about its row.
  if (asked.on === "due" && refused.length > 0) {
    var told = refused.map(function (one) {
      return { about: one.row, says: "A row of " + project + "'s triggers came due and ran nothing: " + one.says + "." };
    });
    if (!steps.decide("missed", "inbox.tell", { to: "applier", why: "missed" }, told)) waiting = true;
  }
  steps.fired = fired;
  return waiting ? steps.answer() : null;
}

// Each run that is due, said for the run to ask its place; whether any is
// still being said.
function fire(steps, project, fires, asked) {
  var each = (fires || []).map(function (one) {
    var item = {
      row: one.row, pipeline: one.pipeline, key: one.key, environment: one.environment, with: one.with, asks: one.asks,
    };
    if (asked !== null) item.asked = asked;
    return item;
  });
  return said(steps, "fire", { topic: "pipeline.fired", project: project }, each);
}

// `given` said for each of `items`, one after another, as one decision
// `key`; whether it is still being said. A run begun where each was a
// decision of its own (`key-1`, `key-2`, …, as the version before decided
// them) goes on so, so that taken up across the upgrade it says none twice.
function said(steps, key, given, items) {
  if (items.length === 0) return false;
  if (!steps.done[key + "-1"]) return !steps.decide(key, "emit", given, items);
  var waiting = false;
  items.forEach(function (item, n) {
    var one = {};
    for (var name in given) one[name] = given[name];
    for (var named in item) one[named] = item[named];
    if (!steps.decide(key + "-" + (n + 1), "emit", one)) waiting = true;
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
    source: heard.source || {},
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

// Which runs that failed are of what goes by the clock, by the blueprint and the handler: what says a time of day came
// and what waits for a row of `every`, and its own runs that fire them or set them going.
var CLOCKWISE = {
  "std/pipeline-at": "saying that its time of day came",
  "std/later": "waiting for its time to come round",
  "on.due": "running it as its time came",
  "on.waited": "running it as its time came round",
  "on.first": "setting going what runs it by the clock",
  "on.started": "setting going what runs it by the clock",
  "on.changed": "setting going what runs it by the clock",
};

// A run of its own or of what it started failed: where it was of what goes by the clock, whoever applied this is told,
// about the process that failed; any other is passed by (the pipelines it runs say their own, as by hand).
function slipped(steps, project, heard) {
  var data = heard.data || {};
  var blueprint = String(data.blueprint || "").split("@")[0];
  var doing = blueprint === "std/pipeline" ? CLOCKWISE[data.flow] : CLOCKWISE[blueprint];
  if (!doing) return ended();
  var says = "A row of " + project + "'s triggers that goes by the clock ran nothing: " + doing + " failed: " +
    (data.reason || data.error || "it said nothing of why") + ".";
  var told = { to: "applier", why: "missed", says: says, about: (heard.source || {}).instance || project };
  if (!steps.need("told", "inbox.tell", told)) return steps.answer();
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
  // The place is its own pool's to give, which it started under itself: said from outside, or by a step of
  // something applied apart, that one was given is not taken, whoever may say the topic (card 1645).
  var place = steps.need("place", "wait", {
    event: "pool.granted",
    scope: "tree",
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

// How many of a run's decisions may be in hand at once (the runner's
// `MOST_IN_HAND`).
var IN_HAND = 16;

// What has been decided so far, a step at a time: each decided only once
// the one before it has settled, as a text's steps go one after another.
function Steps(view) {
  this.done = {};
  var done = this.done;
  var held = 0;
  (view.done || []).forEach(function (one) {
    done[one.key] = one;
    if (one.status === "in hand") held++;
  });
  this.held = held;
  this.decided = [];
  this.failing = null;
}
// Decides `key`, and gives what it came to once it has settled (ended or
// failed); with `each`, done for each of a list (what each says said over
// `given`) as one decision. One that is new waits its turn, undecided,
// while as many as a run may have are in hand: it is decided once one of
// those has settled.
Steps.prototype.decide = function (key, does, given, each) {
  var done = this.done[key];
  if (!done) {
    if (this.held >= IN_HAND) return null;
    this.held++;
  }
  var decision = { key: key, do: does, with: given || {} };
  if (each) decision.each = each;
  this.decided.push(decision);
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
