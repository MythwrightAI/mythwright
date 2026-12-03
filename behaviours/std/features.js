// std/features: a project's features, pieces of work bigger than a card.
//
// A feature is something wanted that takes several cards to do: a record
// of a table of its own, `features`, which is a board of its own, a column
// for each thing that becomes of one. Each feature has an instance of its
// own (`std/feature`), which is its pipeline: planned by an agent of a role
// where it begins, waiting with a plan for somebody to accept it, its cards
// added to the project's board once it is, and done when they are. A
// feature may also gather cards that are on the board already (`gathers`,
// or a label), which its plan puts in order.
//
// What the blueprint of the same name did (`blueprints/std/features.bp`,
// version 4), as a blueprint: the table declared as a plain value, each
// feature that is not done given its own as it is applied, and each asked
// for since as it is.

var meta = {
  name: "std/features",
  version: 5,
  description: "A project's features, pieces of work bigger than a card, each planned by an agent and turned into cards once its plan is accepted.",
  takes: [
    { name: "project", kind: "text", sentence: "The project it works in." },
    {
      name: "columns", kind: "list", default: ["backlog", "planned", "building", "done"],
      sentence: "What becomes of a feature, in order: where it begins and is planned, where it waits with a plan, where it is once that is accepted, and where it is when its cards are done.",
    },
    { name: "role", kind: "text", default: "architect", sentence: "The role whose agents plan a feature." },
    { name: "picks", kind: "text", default: "first", sentence: "Which of the role's agents plans one, of those with as little in hand as each other: `first`, `turn`, `least` or `rank`." },
    { name: "channel", kind: "text", default: "", sentence: "Where what becomes of a feature is said; nowhere if empty." },
    {
      name: "ready", kind: "flag", default: true,
      sentence: "Whether a feature's cards are made ready when it is accepted, to be worked as soon as what each waits on is done. Otherwise they stay in the board's first column.",
    },
    { name: "rounds", kind: "number", default: 8, sentence: "How many times a feature is put to its agent before it is left for a person." },
    {
      name: "accepts", kind: "text", default: "person",
      sentence: "Who accepts a plan by moving its feature on: a `person` who holds what changing a card takes, or `anyone` who does, an agent included, for a fleet that is to plan and accept by itself.",
    },
  ],
  hears: [{ name: "added", on: "record.created", where: { project: "${params.project}", collection: "features" } }],
  does: ["collection.ensure", "rows.read"],
  holds: ["projects", "records", "board", "channels", "agents", "blueprints"],
  ends: ["on"],
  cases: [
    {
      name: "a feature asked for is given its own",
      view: {
        about: { project: "shop", columns: ["a", "b", "c", "d"], role: "architect", picks: "first", channel: "", ready: true, rounds: 8, accepts: "person" },
        by: "added", heard: { topic: "record.created", data: { id: "shop-features-1" } }, done: [],
      },
      answer: { do: [{ key: "feature", do: "start", with: { blueprint: "std/feature", as: "feature-shop-features-1", with: {
        project: "shop", id: "shop-features-1", role: "architect", picks: "first", channel: "", ready: true, rounds: 8,
        accepts: "person", at: "a", planned: "b", building: "c", done: "d",
      } }, must: true }] },
    },
  ],
};

var WAIT = {};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has ended. Where
// one fails, so does the run, as the text's did.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given, must: true });
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};

// The table, as a plain value: a board of its own.
function table(about) {
  return {
    name: "features",
    project: about.project,
    fields: {
      title: { type: "text", required: true },
      // What is wanted, as whoever asks for it says.
      body: { type: "text" },
      status: { type: "choice", of: about.columns, required: true },
      // How it would be built, as whoever planned it said; and what that
      // one asked and is not yet answered. `quiet`: each is said by an
      // event of its own.
      plan: { type: "text", quiet: true },
      question: { type: "text", quiet: true },
      // The cards it came to, once it was accepted.
      cards: { type: "list", quiet: true },
      // The cards on the board already that it is to put in order.
      gathers: { type: "records", of: "board" },
      // A label: every card that carries it and is not done is gathered
      // when the feature is first planned.
      labelled: { type: "text" },
    },
    views: { features: { kind: "board", by: "status" }, list: { kind: "table" } },
    history: {
      "record.created": "{actor} asked for it",
      "record.updated": "{actor} changed its {changed}",
      "record.commented": "{actor} said: {body}",
      "record.removed": "{actor} took it away",
      "feature.asked": "{agent} asked: {question}",
      "feature.planned": "{agent} said how it would be built",
      "feature.gathered": "it gathers {count} card(s): {cards}",
      "feature.accepted": "it was accepted, and came to {count} card(s): {cards}",
      "feature.unaccepted": "it was moved on, and its plan was not accepted: {why}",
      "feature.done": "every card of it is done",
    },
  };
}

// What a feature's own is started with.
function given(about, id) {
  var columns = about.columns || [];
  return {
    blueprint: "std/feature",
    as: "feature-" + id,
    with: {
      project: about.project, id: id, role: about.role, picks: about.picks, channel: about.channel, ready: about.ready,
      rounds: about.rounds, accepts: about.accepts, at: or(columns[0], null), planned: or(columns[1], null),
      building: or(columns[2], null), done: or(columns[3], null),
    },
  };
}

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  try {
    if (view.by === "added") {
      s.need("feature", "start", given(about, (view.heard.data || {}).id));
      return { end: "on" };
    }
    s.need("table", "collection.ensure", table(about));
    var there = s.need("there", "rows.read", {
      project: about.project, collection: "features", saying: { status: { not: or((about.columns || [])[3], null) } },
    });
    // Its own for each feature that is not done.
    (there.those || []).forEach(function (id, at) { s.need("each-" + (at + 1), "start", given(about, id)); });
    return { end: "on", said: { columns: about.columns, features: or(there.count, null) } };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
