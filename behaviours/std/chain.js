// std/chain: who is next for a card that waits on somebody, as the rows of
// the project's `chain` say. A fleet attaches it (`uses`), as it does
// `std/told`.
//
// A row is one rung: which kinds of wait it is for (`waits`: `review`,
// `left`, `blocked`, `asked`, `held`, `plan`, `idle`; every kind but `idle`
// where it says none), held to a column (`column`) or to cards with a label
// (`labelled`) where it says so, where it stands among the rest (`step`,
// the lowest first), who is told (`who`), what it does (`does`: `tell`,
// `look`, `review`) and how long the card may wait there before the next
// rung is tried too (`after`, as `4h`; never, where it says none):
//
//   mw record add shop chain title=lead waits=review who=@grace after=4h step=1
//
// With no row nothing is done here, and nothing is run for a card. What is
// done for a card that waits is `std/chain-wait`, called for each kind of
// wait; a rung's time is waited out by `std/later`, begun only for a rung
// that says one, which says `later.over` when it is.
//
// What the blueprint of the same name did (`blueprints/std/chain.bp`,
// version 2), as a blueprint: each of the text's handlers is one of what it
// hears, under the same name, and its steps are decided one after another
// under the steps' names. Whether it has a rung, and which columns a rung
// names for a card nobody works, is kept, and read again as its rows change.

var meta = {
  name: "std/chain",
  version: 5,
  description: "Says who is next for a card that waits on somebody, as the rows of the project's chain say.",
  takes: [{ name: "project", label: "Project", kind: "text", sentence: "The project whose fleet this is attached to." }],
  hears: [
    { name: "changed", on: "record.*", where: { project: "${params.project}", collection: "chain" } },
    { name: "left", on: "card.left", where: { project: "${params.project}" }, turn: "${event.data.card}" },
    { name: "asked", on: "card.asked", where: { project: "${params.project}" }, turn: "${event.data.card}" },
    { name: "waited", on: "card.waits", where: { project: "${params.project}" }, turn: "${event.data.card}" },
    { name: "planned", on: "card.planned", where: { project: "${params.project}" }, turn: "${event.data.card}" },
    { name: "held", on: "board.item.held", where: { project: "${params.project}" }, turn: "${event.data.card}" },
    { name: "moved", on: "board.item.moved", where: { project: "${params.project}" }, turn: "${event.data.id}" },
    { name: "due", on: "later.over", scope: "own", turn: "${event.data.about}" },
  ],
  does: ["collection.ensure", "rows.read", "chain.read", "chain.visit"],
  holds: ["inbox", "records", "projects", "board", "blueprints"],
  ends: ["on"],
  cases: [
    {
      name: "a version 3 timer passes its recovered visit to the same rung",
      view: {
        about: { project: "shop" }, by: "due",
        heard: { topic: "later.over", seq: 23, source: { instance: "timer" }, data: { about: "shop-1", says: {
          due: 1, heard: "card.waits", said: { card: "shop-1", kind: "review" },
        } } },
        done: [{ key: "visit", do: "chain.visit", status: "ended", output: { visit: 4 } }],
      },
      answer: { do: [
        { key: "visit", do: "chain.visit", with: { id: "shop-1", later: "timer" }, must: true },
        { key: "wait", do: "call", with: { blueprint: "std/chain-wait", as: "wait-shop-1-23", with: {
          project: "shop", asking: "chain-23", item: "shop-1", topic: "card.waits",
          said: { card: "shop-1", kind: "review" }, due: 1, visit: 4,
        } }, must: true },
      ] },
    },
    {
      name: "a timer returns the first visit even if the card has come back to review",
      view: {
        about: { project: "shop" }, by: "due",
        heard: { topic: "later.over", seq: 23, data: { about: "shop-1", says: {
          visit: 4, due: 1, heard: "card.waits", said: { card: "shop-1", kind: "review" },
        } } },
      },
      answer: { do: [
        { key: "wait", do: "call", with: { blueprint: "std/chain-wait", as: "wait-shop-1-23", with: {
          project: "shop", asking: "chain-23", item: "shop-1", topic: "card.waits",
          said: { card: "shop-1", kind: "review" }, due: 1, visit: 4,
        } }, must: true },
      ] },
    },
    {
      name: "a card that waits while the chain has no rung is passed by",
      view: { about: { project: "shop" }, kept: { rungs: false, idle: [] }, by: "waited", heard: { topic: "card.waits", seq: 9, data: { card: "shop-1" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "a card that waits is called for, and its next rung waited for",
      view: {
        about: { project: "shop" }, kept: { rungs: true, idle: [] }, by: "waited",
        heard: { topic: "card.waits", seq: 9, data: { card: "shop-1", kind: "review" } },
        done: [{ key: "wait", do: "call", status: "ended", output: { visit: 4, later: true, up: false, after: "4h", next: 2 } }],
      },
      answer: { do: [
        { key: "wait", do: "call", with: { blueprint: "std/chain-wait", as: "wait-shop-1-9", with: {
          project: "shop", asking: "chain-9", item: "shop-1", topic: "card.waits", said: { card: "shop-1", kind: "review" },
        } }, must: true },
        { key: "later", do: "start", with: { blueprint: "std/later", as: "later-shop-1-9", with: {
          after: "4h", about: "shop-1", says: { visit: 4, due: 2, heard: "card.waits", said: { card: "shop-1", kind: "review" } },
        } }, must: true },
      ] },
    },
  ],
};

var WAIT = {};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has ended. Every
// step here is one the text does not let fail: where one fails, so does
// the run, as the text's did.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.list = view.done || [];
  this.decided = [];
}
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given, must: true });
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

var FIELDS = {
  title: { type: "text", required: true },
  // Which kinds of wait: `review`, `left`, `blocked`, `asked`, `held`,
  // `plan`, `idle`. Every one but `idle`, where it says none.
  waits: { type: "list" },
  column: { type: "text" },
  labelled: { type: "list" },
  step: { type: "number" },
  // Somebody: `applier`, a handle after `@`, or an actor, told as whoever
  // applied the fleet; for a rung that looks or reviews, an agent
  // (`agent:<name>`), or one of a role (`role:<role>`).
  who: { type: "text", takes: "inbox:write" },
  // `tell` whoever it names; `look`, the agent looks at the card and
  // decides; `review`, the agent reviews it as one of its stage's role would.
  does: { type: "choice", of: ["tell", "look", "review"] },
  // What an agent that looks or reviews is told, in the row's words.
  told: { type: "text" },
  before: { type: "text" },
  after: { type: "text" },
};

var HISTORY = {
  "record.created": "{actor} added it",
  "record.updated": "{actor} changed its {changed}",
  "record.removed": "{actor} took it away",
};

// What the rows say, kept: whether there is a rung, and which columns a
// rung names for a card nobody works.
function read(s, about) {
  var rows = s.need("rows", "rows.read", { project: about.project, collection: "chain" });
  var read = s.need("read", "chain.read", { rows: rows.rows });
  s.need("kept", "set", { rungs: read.rungs, idle: read.idle });
}

// `null`, `false`, `0`, `""`, `[]` and `{}` are false, as a text's `when` has them.
function truthy(value) {
  if (Array.isArray(value)) return value.length > 0;
  if (value !== null && typeof value === "object") return Object.keys(value).length > 0;
  return !!value;
}

// What a handler's `when` said: whether what was heard is for it.
function heeds(view, data) {
  var kept = view.kept || {};
  switch (view.by) {
    case "changed": return true;
    case "planned": return truthy(kept.rungs) && truthy(or(data.waits, false));
    case "moved": return truthy(kept.rungs) && (kept.idle || []).indexOf(data.to) >= 0;
    case "due": return or(data.about, "") !== "";
    default: return truthy(kept.rungs);
  }
}

// The card a wait is for, and what said there is one: as it was heard, or,
// for a rung's time that is over, as the wait it came of was heard.
function waiting(view, heard) {
  var data = heard.data || {};
  switch (view.by) {
    case "moved": return { card: data.id, topic: heard.topic, said: data };
    case "due": return { card: data.about, topic: data.says.heard, said: data.says.said, due: data.says.due, visit: data.says.visit };
    default: return { card: data.card, topic: heard.topic, said: data };
  }
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var heard = view.heard || {};
  try {
    if (!heard.topic) {
      s.need("chain", "collection.ensure", {
        name: "chain", project: about.project, beside: "board",
        // A rung gives an agent work as whoever applied the fleet: a row is
        // written only by whoever could write each row of its agents.
        steers: "agents", fields: FIELDS, views: { chain: { kind: "table" } }, history: HISTORY,
      });
      read(s, about);
      return { end: "on" };
    }
    // What its `when` said, as the run began.
    if (s.list.length === 0 && !heeds(view, heard.data || {})) return { end: "on" };
    if (view.by === "changed") {
      read(s, about);
      return { end: "on" };
    }
    var w = waiting(view, heard);
    var given = { project: about.project, asking: "chain-" + heard.seq, item: w.card, topic: w.topic, said: w.said };
    if (view.by === "due") {
      // A version 3 timer still has its original deadline and event key.
      // Recover its visit once, then use the same checks as a new timer.
      if (w.visit == null) {
        var timer = (heard.source || {}).instance;
        if (!timer) return { end: "on" };
        w.visit = s.need("visit", "chain.visit", { id: w.card, later: timer }).visit;
        if (w.visit == null) return { end: "on" };
      }
      given.due = w.due;
      given.visit = w.visit;
    }
    var wait = s.need("wait", "call", { blueprint: "std/chain-wait", as: "wait-" + w.card + "-" + heard.seq, with: given });
    // Wait before this rung acts, or after it acts until the next rung.
    if (truthy(wait.later) || truthy(wait.up)) {
      s.need("later", "start", {
        blueprint: "std/later", as: "later-" + w.card + "-" + heard.seq,
        with: { after: wait.after, about: w.card, says: { visit: wait.visit, due: wait.next, heard: w.topic, said: w.said } },
      });
    }
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
