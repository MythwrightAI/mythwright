// std/entry: one contender of a card's A/B test, at work: its place made,
// cut from what the card had so far; the card worked there by the
// contender's agent, the work started under the contender's way of the
// test's comparison (which says which agent or role does it, or which
// text); what it changed kept as a commit on its place's branch; and what
// it did written on its row of `entries`, with whether it could see the
// other contenders' work, which is never left out. Where any of that
// fails, its row says so.
//
// It keeps nothing as it goes: begun again, it finds its place there, its
// agent's turn by its asking, and what was committed committed.
//
// What `blueprints/std/entry.bp` did, as a behaviour.

var meta = {
  name: "std/entry",
  version: "4",
  takes: [
    { name: "project", kind: "text", sentence: "The project it works in." },
    { name: "item", kind: "text", sentence: "The card." },
    { name: "way", kind: "text", sentence: "The contender's way of the test's comparison." },
    { name: "key", kind: "text", sentence: "What its place is called: `.lanes/<key>`, on `lane/<key>`." },
    { name: "name", kind: "text", sentence: "What its row of `entries` is called." },
    // Not `compared`: a start that says `compared` and `way` is one the
    // comparison chooses for, and this one is the contender's own; the
    // work it calls is what the comparison counts.
    { name: "counted", kind: "text", sentence: "The comparison the test is counted under." },
    { name: "hidden", kind: "list", default: [], sentence: "The other contenders' places, which it is not shown." },
    { name: "patch", kind: "number", default: 4096, sentence: "How many bytes of what it changed a judge is shown." },
    {
      name: "asking", kind: "text", default: "",
      sentence: "Which asking of its agent this is: asked again after a restart, its agent is given the turn it had.",
    },
    { name: "channel", kind: "text", default: "", sentence: "Where it reports; nowhere if empty." },
    {
      name: "finishing", kind: "table", default: {},
      sentence: "What its work is handed of how it is finished (`finish`, `later`, `lasts`), only what is said.",
    },
  ],
  does: ["rows.read", "place.make", "place.keep", "place.changed", "record.update"],
  holds: ["board", "records", "agents", "shell", "projects", "blueprints", "channels"],
  ends: ["done"],
  // It keeps nothing as it goes, as its text did (`durable: false`): begun
  // again, every decision of it is the same done twice.
  keeps_nothing: true,
  cases: [
    {
      name: "a project that is no repository has no place for it, and its row says it failed",
      view: {
        about: { project: "shop", item: "shop-1", way: "otter", key: "shop-1--a", name: "n", counted: "ab-t1" },
        done: [
          { key: "row", do: "rows.read", status: "ended", output: { those: ["shop-entries-1"] } },
          { key: "made", do: "place.make", status: "ended", output: { came: "none" } },
          { key: "failed", do: "record.update", status: "ended", output: {} },
        ],
      },
      answer: { do: [
        { key: "row", do: "rows.read", with: { project: "shop", collection: "entries", saying: { title: "n" } } },
        { key: "made", do: "place.make", with: { item: "shop-1--a", from: "shop-1" } },
        { key: "failed", do: "record.update", with: { id: "shop-entries-1", fields: { state: "failed" } } },
        { key: "apart", do: "fail", with: { message: "a card's A/B test is done in a project that is a repository, " +
          "each contender on a branch of its own; this project is none, so none of its contenders worked the card" } },
      ] },
    },
  ],
};

var APART = "a card's A/B test is done in a project that is a repository, each contender on a branch of its own; " +
  "this project is none, so none of its contenders worked the card";

function next(view) {
  var about = view.about || {};
  var steps = new Steps(view);
  var row = steps.need("row", "rows.read", {
    project: about.project, collection: "entries", saying: { title: about.name },
  });
  if (!row) return failed(steps, null);
  var id = (row.those || [])[0];
  var made = steps.need("made", "place.make", { item: about.key, from: about.item });
  if (!made) return failed(steps, id);
  // A project that is no repository has no place for each contender to
  // work in apart, and its test is not done there, rather than have them
  // work over one another in its folder.
  if (made.came === "none") {
    steps.failing = { key: "apart", why: APART, own: true };
    return failed(steps, id);
  }
  var given = {
    project: about.project, item: about.item, channel: about.channel, dir: made.dir, thread: "contend",
    way: about.way, compared: about.counted, entry: id, hidden: about.hidden, asking: about.asking,
  };
  var finishing = about.finishing || {};
  for (var name in finishing) given[name] = finishing[name];
  var work = steps.need("work", "call", { blueprint: "std/work", as: "work-" + about.way, with: given });
  if (!work) return failed(steps, id);
  var kept = steps.need("kept", "place.keep", {
    item: about.key, dir: made.dir, by: or(work.by, ""), message: about.item + ": " + about.way, unkept_ok: true,
  });
  if (!kept) return failed(steps, id);
  var changed = steps.need("changed", "place.changed", { item: about.key, against: about.item, patch: about.patch });
  if (!changed) return failed(steps, id);
  var said = steps.need("said", "record.update", { id: id, fields: {
    agent: or(work.by, ""), said: or(work.reply, ""), changed: or(changed.changed, ""), patch: or(changed.patch, ""),
    not_held_apart: or(work.unhidden, false), branch: "lane/" + about.key, state: "kept",
  } });
  if (!said) return failed(steps, id);
  // Or that its work could not be kept, or its agent did not do it.
  if (work.came !== "on" || or(kept.unkept, "") !== "") {
    if (!steps.need("unkept", "record.update", { id: id, fields: { state: "unkept" } })) return failed(steps, id);
  }
  return { end: "done", said: { came: or(work.came, "nothing"), agent: or(work.by, ""), unhidden: or(work.unhidden, false) } };
}

// What it answers once something it cannot go on without failed, or is
// still in hand: its row saying it failed, then the run failed with why.
function failed(steps, id) {
  if (!steps.failing) return { do: steps.decided };
  var why = steps.failing;
  var marked = { id: id, fields: { state: "failed" } };
  if (id && !steps.decide("failed", "record.update", marked)) return { do: steps.decided };
  var key = why.own ? why.key : why.key + "-failed";
  steps.decided.push({ key: key, do: "fail", with: { message: why.why } });
  return { do: steps.decided };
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
// The same, for what it cannot go on without: what it gave, once it has
// ended; where it failed, the run fails with what it said.
Steps.prototype.need = function (key, does, given) {
  var done = this.decide(key, does, given);
  if (!done) return null;
  if (done.status === "ended") return done.output || {};
  this.failing = { key: key, why: done.why || "" };
  return null;
};
