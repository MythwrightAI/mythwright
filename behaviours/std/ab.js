// std/ab: a project's cards worked several ways at once and judged, its
// A/B tests. A test is a row of `contests` (A/B tests), about a card, whose
// A/B Testing tab is that row's form: which contenders work it, each a role
// of the fleet, an agent as `@` its name or a way of a comparison; who
// judges them and how; what becomes of the work that did not win. What each
// contender did is a row of `entries` (A/B attempts), which the test writes
// and nobody by hand.
//
// What this does is lay a test into its card's list where it is worked: a
// row of `segments`, held to the card, at order 10, naming `std/contest`,
// while the test is to be done, and lifted once it is not. A comparison of
// a test's own ends once its card is accepted or the test is taken away; a
// test that came to a winner has its row of the list do the card's work by
// the winner's agent.
//
// What `blueprints/std/ab.bp` did, as a blueprint.

var meta = {
  name: "std/ab",
  version: "6",
  description: "A project's A/B tests: a card worked several ways at once, the contenders judged, and the winner's work kept.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project it works in." },
    {
      name: "stage", label: "Stage", kind: "text", default: "work",
      sentence: "The stage whose list a test is laid into: the one that works the cards, by what its row of " +
        "`stages` is called.",
    },
  ],
  one_at_a_time: true,
  hears: [
    // A test set up, changed or taken away.
    { name: "changed", on: "record.*", where: { project: "${params.project}", collection: "contests" } },
    // A card whose review passed was accepted.
    { name: "accepted", on: "card.approved", where: { project: "${params.project}" } },
    // A test that came to a winner asks for its card's rounds to go to the winner's agent.
    { name: "handed", on: "contest.handed", where: { project: "${params.project}" } },
  ],
  does: ["collection.ensure", "record.get", "rows.read", "rows.start", "record.remove", "record.update", "contest.own", "compare.end"],
  holds: ["board", "records", "agents", "projects", "blueprints"],
  ends: ["done"],
  cases: [
    {
      name: "a test set up is laid into its card's list",
      view: {
        about: { project: "shop", stage: "work" },
        heard: { topic: "record.created", data: { id: "shop-contests-1", collection: "contests" } },
        done: [
          { key: "test", do: "record.get", status: "ended", output: { data: { card: "shop-1", state: "" } } },
          { key: "laid", do: "rows.read", status: "ended", output: { those: [] } },
        ],
      },
      answer: { do: [
        { key: "test", must: true, do: "record.get", with: { id: "shop-contests-1" } },
        { key: "laid", must: true, do: "rows.read", with: {
          project: "shop", collection: "segments", saying: { title: "ab-shop-contests-1" },
        } },
        { key: "lay", must: true, do: "rows.start", with: { project: "shop", collection: "segments", rows: [
          { title: "ab-shop-contests-1", stage: "work", order: 10, does: "std/contest", item: "shop-1" },
        ] } },
      ] },
    },
    {
      name: "a test taken away is lifted and its own comparison ended",
      view: {
        about: { project: "shop", stage: "work" },
        heard: { topic: "record.removed", data: { id: "shop-contests-1", collection: "contests" } },
        done: [
          { key: "laid", do: "rows.read", status: "ended", output: { those: ["shop-segments-4"] } },
          { key: "lift-1", do: "record.remove", status: "ended", output: {} },
          { key: "own", do: "contest.own", status: "ended", output: { own: ["ab-shop-contests-1"] } },
        ],
      },
      answer: { do: [
        { key: "laid", must: true, do: "rows.read", with: {
          project: "shop", collection: "segments", saying: { title: "ab-shop-contests-1" },
        } },
        { key: "lift-1", do: "record.remove", with: { id: "shop-segments-4" } },
        { key: "own", must: true, do: "contest.own", with: { tests: ["shop-contests-1"] } },
        { key: "ended-1", do: "compare.end", with: { name: "ab-shop-contests-1" } },
      ] },
    },
  ],
};

var CONTESTS = {
  name: "contests",
  title: "A/B tests",
  description: "Each A/B test of a card, a row each, set up by whoever tries the card several ways.",
  // Whoever sets a test up chooses what the fleet's agents are given, run
  // as whoever applied the fleet: as a row of `segments` does.
  takes: "agents:write",
  steers: "agents",
  beside: "board",
  about: "card",
  fields: {
    card: { type: "record", of: "board", required: true, calls: 1 },
    // Each a role of the fleet, an agent as `@` its name, or a way of the
    // comparison it is counted under. Two or more.
    contenders: { type: "list" },
    // The comparison it is counted under; one of its own if empty.
    compared: { type: "text" },
    judging: { type: "text", suggests: ["std/judge", "std/judge-scores"] },
    judges: { type: "text" },
    seats: { type: "number" },
    needed: { type: "number" },
    council: { type: "choice", of: ["votes", "talks"] },
    // How many stretches a council that talks may take before nothing is decided.
    stretches: { type: "number" },
    told: { type: "text" },
    then: { type: "choice", of: ["person", "highest", "most"] },
    scale: { type: "number" },
    // How a judge knows the entries: by letters (the usual) or by their ways.
    known_by: { type: "choice", of: ["letters", "ways"] },
    losers: { type: "choice", of: ["branch", "discard"] },
    alone: { type: "choice", of: ["person", "take"] },
    undecided: { type: "choice", of: ["person", "left"] },
    // A shadow test's incumbent, as a contender is written: its work is the card's whatever is judged.
    shadow: { type: "text" },
    // A shadow test's other contenders: judged beside the incumbent (the usual), or only counted.
    challengers: { type: "choice", of: ["judged", "counted"] },
    // What the test is doing and came to, which it writes itself.
    state: { type: "choice", of: ["waiting", "working", "judging", "asking", "came", "left"], quiet: true },
    winner: { type: "text", quiet: true },
    // The winner's agent, whom the card's rounds go to from then on.
    agent: { type: "text", quiet: true },
    why: { type: "text", quiet: true },
  },
  // Called what a card's tab of its tests is called.
  views: { "A/B testing": { kind: "table" } },
  history: {
    "record.created": "{actor} set it up",
    "record.updated": "{actor} changed its {changed}",
    "record.removed": "{actor} took it away",
  },
};

var ENTRIES = {
  name: "entries",
  title: "A/B attempts",
  description: "What each contender of an A/B test did with its card, a row each, which the test writes.",
  // Not beside the board: a table that sits beside another is one whose
  // rows set what something does, and these only say what each contender
  // did, which the test writes and nobody by hand.
  takes: "agents:write",
  by_hand: false,
  fields: {
    title: { type: "text", required: true },
    contest: { type: "record", of: "contests" },
    // Called by its card and its contender; its title is what the test finds it by.
    card: { type: "text", quiet: true, calls: 1 },
    way: { type: "text", quiet: true, calls: 2 },
    letter: { type: "text", quiet: true },
    key: { type: "text", quiet: true },
    agent: { type: "text", quiet: true },
    state: { type: "choice", of: ["working", "kept", "unkept", "failed", "judged"], quiet: true },
    said: { type: "text", quiet: true },
    changed: { type: "text", quiet: true },
    patch: { type: "text", quiet: true, hidden: true },
    verdict: { type: "choice", of: ["won", "lost", "undecided"], quiet: true },
    scores: { type: "list", quiet: true },
    // Its program could see the other contenders' work: it had no wall.
    not_held_apart: { type: "flag", quiet: true },
    // The incumbent of a shadow test, whose work is the card's.
    incumbent: { type: "flag", quiet: true },
    // Its branch, which is kept where its work did not win and the test says so.
    branch: { type: "text", quiet: true },
  },
  views: { entries: { kind: "table" } },
};

function next(view) {
  var about = view.about || {};
  var heard = view.heard || {};
  var steps = new Steps(view);
  if (!heard.topic) return tables(steps, about);
  if (heard.topic === "card.approved") return accepted(steps, about, heard.data || {});
  if (heard.topic === "contest.handed") return handed(steps, about, heard.data || {});
  return changed(steps, about, heard);
}

function done() {
  return { end: "done", said: {} };
}

// The table a test is set up in, and the one each contender's attempt is kept in.
function tables(steps, about) {
  var contests = copy(CONTESTS, { project: about.project });
  var made = steps.need("contests", "collection.ensure", contests);
  if (!made) return steps.answer();
  var entries = steps.need("entries", "collection.ensure", copy(ENTRIES, { project: about.project }));
  if (!entries) return steps.answer();
  return { end: "done", said: { contests: made.name, entries: entries.name } };
}

// A test set up, changed or taken away: laid into its card's list while it
// is to be done, and taken out of it once it is not.
function changed(steps, about, heard) {
  var id = (heard.data || {}).id;
  var test = null;
  if (heard.topic !== "record.removed") {
    test = steps.need("test", "record.get", { id: id });
    if (!test) return steps.answer();
  }
  var laid = steps.need("laid", "rows.read", {
    project: about.project, collection: "segments", saying: { title: "ab-" + id },
  });
  if (!laid) return steps.answer();
  var state = test ? (test.data || {}).state : null;
  if (test && state !== "came" && state !== "left") {
    var row = { title: "ab-" + id, stage: about.stage, order: 10, does: "std/contest", item: (test.data || {}).card };
    var lay = { project: about.project, collection: "segments", rows: [row] };
    if (!steps.need("lay", "rows.start", lay)) return steps.answer();
  }
  if (!test || state === "left") {
    var lifted = steps.each("lift", laid.those || [], "record.remove", function (one) { return { id: one }; });
    if (!lifted) return steps.answer();
  }
  if (!test) return ended(steps, [id]);
  return done();
}

// A card whose review passed was accepted: what was counted of it under a
// comparison of a test's own is all there is to count, and it ends.
function accepted(steps, about, data) {
  var tests = steps.need("tests", "rows.read", {
    project: about.project, collection: "contests", saying: { card: data.card, state: "came" },
  });
  if (!tests) return steps.answer();
  return ended(steps, tests.those);
}

// The comparisons of their own `tests` are counted under, each ended; one
// counted under a shared comparison has none.
function ended(steps, tests) {
  var own = steps.need("own", "contest.own", { tests: tests });
  if (!own) return steps.answer();
  var all = steps.each("ended", own.own || [], "compare.end", function (one) { return { name: one }; });
  return all ? done() : steps.answer();
}

// A test that came to a winner has its row of the card's list do the
// card's work, by the winner's agent, in the same place. What is handed is
// what the test's row says, whoever said the event.
function handed(steps, about, data) {
  var test = steps.need("test", "record.get", { id: data.test });
  if (!test) return steps.answer();
  var laid = steps.need("laid", "rows.read", {
    project: about.project, collection: "segments", saying: { title: "ab-" + data.test },
  });
  if (!laid) return steps.answer();
  var said = test.data || {};
  if (said.state === "came" && or(said.agent, "") !== "") {
    var hand = function (one) {
      return { id: one, fields: { does: "std/work", with: ["agent=" + said.agent] } };
    };
    if (!steps.each("hand", laid.those || [], "record.update", hand, true)) return steps.answer();
  }
  return done();
}

function copy(of, more) {
  var made = {};
  for (var name in of) made[name] = of[name];
  for (var added in more) made[added] = more[added];
  return made;
}

// What a text's `??` gives: the first that is something.
function or() {
  for (var n = 0; n < arguments.length; n++) {
    if (arguments[n] !== undefined && arguments[n] !== null) return arguments[n];
  }
  return null;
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
// The same, for what it cannot go on without, as a text's step that does
// not let it fail: what it gave, once it has ended; where it fails, the
// run fails with it (`must`).
Steps.prototype.need = function (key, does, given) {
  var done = this.decide(key, does, given);
  this.decided[this.decided.length - 1].must = true;
  if (!done) return null;
  if (done.status === "ended") return done.output || {};
  this.failing = { key: key, why: done.why || "" };
  return null;
};
// One for each of `list`, in order, as a text's `for_each` goes: the next
// decided once the one before has settled. Whether all have; where they
// are `needed`, one that failed fails the run.
Steps.prototype.each = function (key, list, does, given, needed) {
  for (var n = 0; n < list.length; n++) {
    var named = key + "-" + (n + 1);
    var one = needed ? this.need(named, does, given(list[n], n)) : this.decide(named, does, given(list[n], n));
    if (!one) return false;
  }
  return true;
};
Steps.prototype.answer = function () {
  if (this.failing) {
    this.decided.push({ key: this.failing.key + "-failed", do: "fail", with: { message: this.failing.why } });
  }
  return { do: this.decided };
};
