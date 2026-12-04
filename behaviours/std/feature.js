// std/feature: one feature, from being asked for to its last card being
// done. One stands for each feature (`std/features` starts it), and is the
// feature's pipeline:
//
// - **planned.** Where the feature begins, it is put to an agent of a role
//   (`std/feature-round`), which asks what it needs to know or says how
//   the feature would be built. The same agent has it throughout, and is
//   told when what the feature asks is changed, when something is said on
//   it, and when it is sent back to be planned again;
// - **accepted.** Moved to where a feature is built by somebody who holds
//   what changing a card takes (a person, unless `accepts` says anyone),
//   its plan becomes cards: one for each ticket the plan ends with, each
//   waiting on the cards its ticket says and saying it is a piece of this
//   feature; a ticket may be a card on the board already that the feature
//   gathers. The plan is held against the board before anything is
//   written (`tickets.fit`): one that does not fit, or that was moved on by
//   somebody who may not accept it, is said on the feature with why, and
//   the feature goes back to where it waits. A plan that lists no tickets,
//   of a feature that gathers nothing, comes to one card, which is the
//   feature;
// - **built.** When every one of its cards is done, the feature is;
// - **taken away,** it ends.
//
// The tickets of a plan are a block at its end, as a plan that is a
// document has them (`std/plan`).
//
// What the blueprint of the same name did (`blueprints/std/feature.bp`,
// version 5), as a blueprint: each of the text's handlers is one of what it
// hears, under the same name, and its steps are decided one after another
// under the steps' names. What it keeps is what the text kept. Beside the
// text, each round is handed the word of the event that brought the
// feature to its agent (`asking`), so that stopped as it asks its agent
// it finds the turn it asked for.

var meta = {
  name: "std/feature",
  version: 7,
  description: "Carries one feature from being asked for, through its plan and its cards, to its last card done.",
  takes: [
    { name: "project", kind: "text", sentence: "The project it works in." },
    { name: "id", kind: "text", sentence: "The feature's id." },
    { name: "role", kind: "text", default: "architect", sentence: "Whose agent plans it." },
    { name: "picks", kind: "text", default: "first", sentence: "How it is picked: `first`, `turn`, `least` or `rank`." },
    { name: "channel", kind: "text", default: "", sentence: "Where it reports; nowhere if empty." },
    { name: "ready", kind: "flag", default: true, sentence: "Whether its cards are made ready." },
    { name: "rounds", kind: "number", default: 8, sentence: "Rounds of planning, at most." },
    { name: "at", kind: "text", default: "backlog", sentence: "Where a feature begins, and is planned." },
    { name: "planned", kind: "text", default: "planned", sentence: "Where it waits with a plan." },
    { name: "building", kind: "text", default: "building", sentence: "Where it is once its plan is accepted." },
    { name: "done", kind: "text", default: "done", sentence: "Where it is when its cards are done." },
    {
      name: "accepts", kind: "text", default: "person",
      sentence: "Who accepts its plan by moving it on: a `person` who holds what changing a card takes, or `anyone` who does, an agent included.",
    },
    {
      name: "told", kind: "text",
      default: "Read the feature. If something you need in order to say how it would be built is missing, ask for it: one question, in a sentence or two, and nothing else. Otherwise say how it would be built: what there is to do and why in that order, and what could go wrong. End with its tickets, the pieces of work it comes to, each small enough for one agent to do and one to look over, as a block of exactly this form:\n\n```tickets\n[\n  { \"title\": \"Lay the floor\", \"body\": \"What is wanted, and how one would know it is done.\" },\n  { \"title\": \"Put the shelves up\", \"body\": \"...\", \"after\": [1] }\n]\n```\n\n`after` lists the tickets a ticket waits on, by their place in the block, counted from 1. Tickets that wait on nothing of each other are worked side by side.\n\nWhere the feature gathers cards that are on the board already, they are shown to you with it, and a ticket may be one of them: `{ \"card\": \"shop-3\", \"after\": [1] }` is the card shop-3, which then waits on the first ticket, where `{ \"title\": ... }` is a new card. `after` may also name a card on the board by its id (`\"after\": [1, \"shop-9\"]`). A ticket that is a card and says no `after` leaves what that card waits on as it is. You may be given only the cards the feature gathers.\n",
      sentence: "What its agent is told of how a feature is planned, beside what its row of the fleet's agents says.",
    },
  ],
  // One thing at a time: a round asks an agent, and what is said on the
  // feature while it does is for the round after.
  one_at_a_time: true,
  hears: [
    { name: "first", on: "instance.active", scope: "own" },
    { name: "carried", on: "instance.active", scope: "own" },
    { name: "said", on: "record.commented", where: { id: "${params.id}" } },
    { name: "changed", on: "record.updated", where: { id: "${params.id}" } },
    // The daemon was away: a plan that was being taken up is asked for again.
    { name: "started", on: "system.started" },
    { name: "taken", on: "feature.moved_on", scope: "own", where: { record: "${params.id}" } },
    { name: "built", on: "board.item.moved", where: { project: "${params.project}", to: "done" } },
    { name: "removed", on: "record.removed", where: { id: "${params.id}" } },
  ],
  does: [
    "agent.round", "agent.news", "record.get", "actor.holds", "tickets.read", "rows.read", "board.list", "tickets.fit",
    "record.update", "channel.post", "board.add", "tickets.placed", "board.update", "board.move",
  ],
  holds: ["records", "board", "channels", "agents", "blueprints"],
  ends: ["on"],
  cases: [
    {
      name: "a plan that fits is a card for each of its tickets, added as one decision",
      view: {
        about: { project: "shop", id: "shop-features-1", channel: "", ready: true, accepts: "person", at: "backlog", planned: "planned", building: "building", done: "done" },
        kept: { begun: true, mover: "user:ada", wrote: "agent:planner" }, by: "taken",
        heard: { topic: "feature.moved_on", seq: 9, data: {} },
        done: [
          { key: "now", do: "record.get", status: "ended", output: { data: { title: "A cart", plan: "…", gathers: [] } } },
          { key: "may", do: "actor.holds", status: "ended", output: { holds: true } },
          { key: "tickets", do: "tickets.read", status: "ended", output: { came: "read", tickets: [{ title: "A" }, { title: "B", after: [1] }] } },
          { key: "board", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "where", do: "board.list", status: "ended", output: { first: "draft", last: "done" } },
          { key: "fits", do: "tickets.fit", status: "ended", output: { came: "fits", new: [{ title: "A" }, { title: "B" }] } },
          { key: "accepting", do: "set", status: "ended", output: {} },
        ],
      },
      answer: { do: [
        { key: "now", do: "record.get", with: { id: "shop-features-1" }, must: true },
        { key: "may", do: "actor.holds", with: { actor: "user:ada", scope: "board:write", who: "person" } },
        { key: "tickets", do: "tickets.read", with: { content: "…" }, must: true },
        { key: "board", do: "rows.read", with: { project: "shop", collection: "board" }, must: true },
        { key: "where", do: "board.list", with: { project: "shop", ids: [] }, must: true },
        { key: "fits", do: "tickets.fit", with: {
          read: "read", unread: "", tickets: [{ title: "A" }, { title: "B", after: [1] }], may: [], rows: [],
          of: "shop-features-1", over: "done",
        }, must: true },
        { key: "accepting", do: "set", with: { why: "" }, must: true },
        { key: "added", do: "board.add", with: {}, must: true, each: [
          { project: "shop", title: "A", body: "\n\nA piece of shop-features-1: A cart.", fields: { after: [], part_of: "shop-features-1" }, wrote: "agent:planner" },
          { project: "shop", title: "B", body: "\n\nA piece of shop-features-1: A cart.", fields: { after: [], part_of: "shop-features-1" }, wrote: "agent:planner" },
        ] },
      ] },
    },
    {
      name: "a feature is put to its agent once it listens",
      view: {
        about: { project: "shop", id: "shop-features-1", role: "architect", picks: "first", channel: "", rounds: 8, at: "backlog", planned: "planned", told: "Plan." },
        instance: { id: "in_1" }, by: "first",
        heard: { topic: "instance.active", seq: 7, source: { instance: "in_1" } },
        done: [{ key: "begun", do: "set", status: "ended", output: {} }],
      },
      answer: { do: [
        { key: "begun", do: "set", with: { begun: true, open: true }, must: true },
        { key: "round", do: "call", with: { blueprint: "std/feature-round", with: {
          project: "shop", id: "shop-features-1", role: "architect", picks: "first", channel: "", at: "backlog",
          planned: "planned", told: "Plan.", asking: "round-7",
        } } },
      ] },
    },
    {
      name: "a word of its own agent's on the feature is no answer",
      view: {
        about: { id: "shop-features-1" }, kept: { open: true, its: "agent:planner" }, by: "said",
        heard: { topic: "record.commented", data: { by: "agent:planner" } }, done: [],
      },
      answer: { end: "on" },
    },
  ],
};

var WAIT = {};

// What it keeps, where it has kept nothing yet: as the text began.
var KEPT = {
  begun: false, rounds: 0, agent: "", its: "agent:", open: false, accepted: false, cards: [], count: 0,
  listed: "", ready: [], changes: "", why: "", mover: "", wrote: "",
};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has settled.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.list = view.done || [];
  this.decided = [];
}
// Whether the step `key` is decided where a text's `when` asked whether it
// was to be done, as what is kept stood then: as it was, where the run has
// gone past it, and as `holds` says where this is as far as it has come.
// What is kept is as it is now, and a step before may have changed it.
Steps.prototype.when = function (key, holds) {
  var at = this.decided.length;
  return at < this.list.length ? this.list[at].key === key : !!holds;
};
// A step the text does not let fail: what it gave, once it has ended. Where
// it fails, so does the run, as the text's did.
Steps.prototype.need = function (key, does, given, each) {
  var decision = { key: key, do: does, with: given, must: true };
  if (each) decision.each = each;
  this.decided.push(decision);
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};
// A step the text lets fail: what became of it, once it has settled.
Steps.prototype.may = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given });
  var one = this.done[key];
  if (!one || one.status === "in hand") throw WAIT;
  return one;
};
// The same step for each of `items`, one after another, as one decision
// however many there are, as the text's step over them was: what each
// gave, in order. A run begun where each was a decision of its own, under
// the step's name and its place (`linked-2`, as the version before decided
// them), goes on so.
Steps.prototype.each = function (key, items, does, given) {
  var self = this;
  if (items.length === 0) return [];
  if (!this.done[key + "-1"]) return this.need(key, does, {}, items.map(given));
  return items.map(function (item, at) { return self.need(key + "-" + (at + 1), does, given(item)); });
};

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

function kept(view) {
  var now = {};
  var held = view.kept || {};
  for (var name in KEPT) now[name] = or(held[name], KEPT[name]);
  return now;
}

// One round of planning, and what it came to counted: who has the feature,
// and whether it may be put to its agent again.
function round(s, about, state, heard, given) {
  var asked = {
    project: about.project, id: about.id, role: about.role, picks: about.picks, channel: about.channel, at: about.at,
    planned: about.planned, told: about.told, asking: "round-" + heard.seq,
  };
  for (var name in given) asked[name] = given[name];
  var round = s.may("round", "call", { blueprint: "std/feature-round", with: asked });
  return { came: round, counted: count(s, about, state, (round.output || {}).agent) };
}

function count(s, about, state, took) {
  var counted = s.need("counted", "agent.round", { had: state.rounds, most: about.rounds, took: or(took, null), has: state.agent });
  s.need("kept", "set", { rounds: counted.rounds, agent: counted.agent, its: counted.its, open: counted.open });
  return counted;
}

// Whether what was heard is for the handler it was heard by, as the text's
// `when` said.
function heeds(view, about, state) {
  var heard = view.heard || {};
  var data = heard.data || {};
  var own = (heard.source || {}).instance === (view.instance || {}).id;
  switch (view.by) {
    case "first": return own && !state.begun;
    case "carried": return own && state.begun;
    case "said": return state.open && !state.accepted && or(data.by, "") != state.its;
    case "changed": return state.begun;
    case "started":
    case "taken": return state.mover != "" && !state.accepted;
    case "built": return state.accepted && state.cards.indexOf(data.id) >= 0;
    default: return true;
  }
}

// The feature was changed: what it asks, or where it is. Its agent is told
// where what it asks was changed by somebody else, or it was sent back to
// be planned again; its plan is said to be whoever wrote it; and moved to
// where a feature is built, its plan is taken up, by a handler of its own.
function changed(s, about, state, heard) {
  var data = heard.data || {};
  var actor = (heard.source || {}).actor;
  var fields = or(data.changed, []);
  var now = s.need("now", "record.get", { id: about.id });
  var news = s.need("news", "agent.news", {
    open: state.open, settled: state.accepted, by: or(actor, null), its: state.its, rounds: state.rounds,
    reworded: fields.indexOf("title") >= 0 || fields.indexOf("body") >= 0, moved: fields.indexOf("status") >= 0,
    here: (now.data || {}).status == about.at,
  });
  if (news.came != "none") {
    var round = s.may("round", "call", { blueprint: "std/feature-round", with: {
      project: about.project, id: about.id, agent: state.agent, role: about.role, picks: about.picks,
      channel: about.channel, at: about.at, planned: about.planned, told: about.told, why: or(news.came, null),
      asking: "round-" + heard.seq,
    } });
    if (round.status === "ended") {
      var counted = s.need("counted", "agent.round", {
        had: state.rounds, most: about.rounds, took: or((round.output || {}).agent, null), has: state.agent,
      });
      s.need("counts", "set", { rounds: counted.rounds, agent: counted.agent, its: counted.its, open: counted.open });
    }
  }
  if (fields.indexOf("plan") >= 0) {
    // Its plan, where its round wrote it, is its agent's work; where
    // anybody else changed it, it is theirs.
    if (or(data.through, "") == "std/feature-round") s.need("proposed", "set", { wrote: state.its });
    else s.need("rewritten", "set", { wrote: or(actor, "") });
  }
  // Whether it was moved there is what the event says of its own change
  // (`chose`), never where the feature is by the time this hears of it.
  if ((data.chose || {}).status == about.building && !state.accepted) {
    s.need("moved_on", "set", { mover: or(actor, "") });
    s.need("take", "emit", { topic: "feature.moved_on", record: about.id, project: about.project });
  }
}

// Moved on: whether that accepts its plan is asked before anything is
// written, so that a plan is taken whole or not at all.
function taken(s, about, state) {
  var now = s.need("now", "record.get", { id: about.id });
  var data = now.data || {};
  var may = s.may("may", "actor.holds", { actor: state.mover, scope: "board:write", who: about.accepts });
  var holds = may.output || {};
  var tickets = null, board = null, where = null, fits = {};
  if (truthy(or(holds.holds, false))) {
    tickets = s.need("tickets", "tickets.read", { content: or(data.plan, "") });
    board = s.need("board", "rows.read", { project: about.project, collection: "board" });
    where = s.need("where", "board.list", { project: about.project, ids: [] });
    fits = s.need("fits", "tickets.fit", {
      read: or(tickets.came, null), unread: or(tickets.why, ""), tickets: or(tickets.tickets, null),
      may: or(data.gathers, []), rows: or(board.rows, null), of: about.id, over: or(where.last, null),
    });
  }
  // Not accepted: by whom it may not be, or a plan that does not fit. Why
  // is said, the feature goes back to where it waits with a plan, and
  // nothing else is changed.
  var why = null;
  if (holds.refused == "agent") {
    why = "an agent moved it on, and its plan is a person's to accept.";
    s.need("agents", "set", { why: why, mover: "" });
  }
  if (holds.refused == "scope") {
    why = "whoever moved it on does not hold `board:write`, which adding and changing the cards it comes to takes.";
    s.need("unheld", "set", { why: why, mover: "" });
  }
  if (fits.came == "unfit") {
    why = or(fits.why, null);
    s.need("unfit", "set", { why: why, mover: "" });
  }
  if (why !== null || fits.came == "unfit") {
    s.need("unaccepted", "emit", { topic: "feature.unaccepted", record: about.id, project: about.project, why: why });
    s.need("back", "record.update", { id: about.id, fields: { status: about.planned } });
    if (about.channel != "") {
      s.may("untold", "channel.post", {
        channel: about.channel,
        body: about.id + " was moved on, and its plan was not accepted: " + or(why, "") + " It is back in " +
          about.planned + ": say on it what should be otherwise, or put it right and move it on again.",
      });
    }
  }
  if (fits.came != "fits" && fits.came != "whole") return;
  accepted(s, about, state, data, tickets, board, where, fits);
}

// Its plan fits, and is taken. That it was accepted is kept only when its
// cards are as the plan says: cut short before that, it is taken up again,
// and makes nothing twice.
function accepted(s, about, state, data, tickets, board, where, fits) {
  s.need("accepting", "set", { why: "" });
  if (tickets.came == "unread" && about.channel != "") {
    s.need("unread", "channel.post", {
      channel: about.channel,
      body: about.id + ": the tickets its plan ends with could not be read (" + or(tickets.why, "") +
        "), so it came to one card. They are a list written as JSON between a line that says ```tickets and a line that says ```.",
    });
  }
  var cards = state.cards, count = state.count, listed = state.listed, ready = state.ready, changes = state.changes;
  if (fits.came == "fits") {
    // A card for each ticket that is new, where cards begin, each saying
    // which feature it is a piece of; none made ready yet.
    var added = s.each("added", or(fits.new, []), "board.add", function (item) {
      return {
        project: about.project, title: or(item.title, null),
        body: or(item.body, "") + "\n\nA piece of " + about.id + ": " + display(data.title) + ".",
        fields: { after: [], part_of: about.id }, wrote: state.wrote,
      };
    });
    var placed = s.need("placed", "tickets.placed", {
      tickets: or(tickets.tickets, null), made: added, may: or(data.gathers, []), rows: or(board.rows, null), of: about.id,
      over: or(where.last, null), begins: or(where.first, null),
    });
    s.each("linked", or(placed.links, []), "board.update", function (link) {
      return { id: link.id, fields: { after: link.after, part_of: link.part_of } };
    });
    cards = or(placed.ids, null), count = or(placed.count, null), listed = or(placed.listed, null);
    ready = or(placed.ready, null), changes = or(placed.told, null);
    s.need("several", "set", { cards: cards, count: count, listed: listed, ready: ready, changes: changes });
  }
  if (fits.came == "whole") {
    // A plan that lists no tickets, of a feature that gathers nothing, is
    // one piece of work: a card that is the feature, with its plan.
    var whole = s.need("whole", "board.add", {
      project: about.project, title: or(data.title, null),
      body: or(data.body, "") + "\n\nThe whole of " + about.id + ".",
      fields: { after: [], part_of: about.id, plan: or(data.plan, "") }, wrote: state.wrote,
    });
    cards = [whole.id], count = 1, listed = whole.id, ready = [whole.id], changes = "";
    s.need("one", "set", { cards: cards, count: count, listed: listed, ready: ready, changes: changes });
  }
  // Made ready where they are to be worked without anyone saying so; a
  // card already in hand is left where it is.
  if (truthy(about.ready)) s.each("readied", or(ready, []), "board.move", function (id) { return { id: id, to: "ready" } });
  s.need("kept", "record.update", { id: about.id, fields: { cards: cards } });
  s.need("settled", "set", { accepted: true, mover: "" });
  s.need("accepted", "emit", { topic: "feature.accepted", record: about.id, project: about.project, count: count, cards: listed });
  var came = about.id + " was accepted, and came to " + display(count) + " card(s): " + display(listed) + ". ";
  if (about.channel != "" && truthy(about.ready)) {
    s.need("told", "channel.post", {
      channel: about.channel,
      body: came + "They are ready: each is begun when the cards it waits on are done. " + display(changes),
    });
  }
  if (about.channel != "" && !truthy(about.ready)) {
    s.need("told_waiting", "channel.post", {
      channel: about.channel,
      body: came + "They are in the board’s first column until someone makes them ready. " + display(changes),
    });
  }
  // A feature whose cards were all done before it was accepted has none
  // left to hear of: it is done now.
  var left = s.need("left", "board.list", { project: about.project, ids: cards, except: "done" });
  if (left.count == 0) done(s, about, "ended", "ended_told", "every card of it was done already.");
}

// Done: said, and over.
function done(s, about, said, told, words) {
  s.need("finished", "record.update", { id: about.id, fields: { status: about.done } });
  s.need(said, "emit", { topic: "feature.done", record: about.id, project: about.project });
  if (about.channel != "") s.need(told, "channel.post", { channel: about.channel, body: about.id + " is done: " + words });
  s.need("over", "stop", {});
}

// A value as a text's sentence says it: nothing for nothing.
function display(value) {
  if (value === undefined || value === null) return "";
  return typeof value === "string" ? value : JSON.stringify(value);
}

// `null`, `false`, `0`, `""`, `[]` and `{}` are false, as a text's `when` has them.
function truthy(value) {
  if (Array.isArray(value)) return value.length > 0;
  if (value !== null && typeof value === "object") return Object.keys(value).length > 0;
  return !!value;
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var heard = view.heard || {};
  var state = kept(view);
  try {
    // Applied again where it stands, it goes on where it is; one carried
    // from a text that kept less has what follows from its rounds said
    // again (`carried`).
    if (!heard.topic) {
      if (state.begun) s.need("carry", "set", { begun: true, open: true });
      return { end: "on" };
    }
    // What its `when` said, as the run began.
    if (s.list.length === 0 && !heeds(view, about, state)) return { end: "on" };
    var data = heard.data || {};
    switch (view.by) {
      case "first":
        s.need("begun", "set", { begun: true, open: true });
        round(s, about, state, heard, {});
        break;
      case "carried":
        var counted = s.need("counted", "agent.round", { had: state.rounds, most: about.rounds, counts: false, has: state.agent });
        s.need("kept", "set", { its: counted.its, open: counted.open });
        break;
      case "said":
        round(s, about, state, heard, { agent: state.agent, why: "said", note: or(data.body, "") });
        break;
      case "changed":
        changed(s, about, state, heard);
        break;
      case "started":
        s.need("take", "emit", { topic: "feature.moved_on", record: about.id, project: about.project });
        break;
      case "taken":
        taken(s, about, state);
        break;
      case "built":
        var theirs = s.need("theirs", "board.list", { project: about.project, ids: state.cards, except: "done" });
        if (theirs.count == 0) done(s, about, "said", "told", "every card of it is.");
        break;
      case "removed":
        s.need("gone", "stop", {});
        break;
    }
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
