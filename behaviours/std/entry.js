// std/entry: one contender of a card's A/B test, at work: its place made,
// cut from what the card had so far; the card worked there by the
// contender's agent, the work started under the contender's way of the
// test's comparison (which says which agent or role does it, or which
// text); what it changed kept as a commit on its place's branch; and what
// it did written on its row of `entries`, with whether it could see the
// other contenders' work, which is never left out. Where any of that
// fails, its row says so: its id is kept as it is found, and what is done
// as a run of it fails (`on_fail`) marks the row it names.
//
// It keeps nothing as it goes: begun again, it finds its place there, its
// agent's turn by its asking, and what was committed committed.
//
// What `blueprints/std/entry.bp` did, as a blueprint.

var meta = {
  name: "std/entry",
  version: "5",
  description: "One contender of a card's A/B test at work: the card worked in a place of its own, and what it did written on its row.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project it works in." },
    { name: "item", label: "Card", kind: "text", sentence: "The card." },
    { name: "way", label: "Comparison variant", kind: "text", sentence: "The contender's way of the test's comparison." },
    { name: "key", label: "Key", kind: "text", sentence: "What its place is called: `.lanes/<key>`, on `lane/<key>`." },
    { name: "name", label: "Name", kind: "text", sentence: "What its row of `entries` is called." },
    // Not `compared`: a start that says `compared` and `way` is one the
    // comparison chooses for, and this one is the contender's own; the
    // work it calls is what the comparison counts.
    { name: "counted", label: "Comparison", kind: "text", sentence: "The comparison the test is counted under." },
    { name: "hidden", label: "Hidden", kind: "list", default: [], sentence: "The other contenders' places, which it is not shown." },
    { name: "patch", label: "Patch", kind: "number", default: 4096, sentence: "How many bytes of what it changed a judge is shown." },
    {
      name: "asking", label: "Card round", kind: "text", default: "",
      sentence: "Which asking of its agent this is: asked again after a restart, its agent is given the turn it had.",
    },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where it reports; nowhere if empty." },
    {
      name: "finishing", label: "Finishing", kind: "table", default: {},
      sentence: "What its work is handed of how it is finished (`finish`, `later`, `lasts`), only what is said.",
    },
  ],
  does: ["rows.read", "place.make", "place.keep", "place.changed", "record.update"],
  holds: ["board", "records", "agents", "shell", "projects", "blueprints", "channels"],
  ends: ["done"],
  // However a run of it fails, its row says so, as its text's `on_fail` said it.
  on_fail: [{ do: "record.update", with: { id: "${state.row}", fields: { state: "failed" } } }],
  // It keeps nothing as it goes, as its text did (`durable: false`): begun
  // again, every decision of it is the same done twice.
  keeps_nothing: true,
  cases: [
    {
      name: "its row's id is kept as it is found, for what is done as a run of it fails",
      view: {
        about: { project: "shop", item: "shop-1", way: "otter", key: "shop-1--a", name: "n", counted: "ab-t1" },
        done: [{ key: "row", do: "rows.read", status: "ended", output: { those: ["shop-entries-1"] } }],
      },
      answer: { do: [
        { key: "row", do: "rows.read", with: { project: "shop", collection: "entries", saying: { title: "n" } } },
        { key: "kept-row", do: "set", with: { row: "shop-entries-1" } },
      ] },
    },
    {
      name: "a project that is no repository has no place for it, and it fails, which its row is marked for",
      view: {
        about: { project: "shop", item: "shop-1", way: "otter", key: "shop-1--a", name: "n", counted: "ab-t1" },
        done: [
          { key: "row", do: "rows.read", status: "ended", output: { those: ["shop-entries-1"] } },
          { key: "kept-row", do: "set", status: "ended", output: { row: "shop-entries-1" } },
          { key: "made", do: "place.make", status: "ended", output: { came: "none" } },
        ],
      },
      answer: { do: [
        { key: "row", do: "rows.read", with: { project: "shop", collection: "entries", saying: { title: "n" } } },
        { key: "kept-row", do: "set", with: { row: "shop-entries-1" } },
        { key: "made", do: "place.make", with: { item: "shop-1--a", from: "shop-1" } },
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
  if (!row) return failed(steps);
  var id = (row.those || [])[0];
  // Kept, so that what is done as a run of it fails finds the row.
  if (id && !steps.need("kept-row", "set", { row: id })) return failed(steps);
  var made = steps.need("made", "place.make", { item: about.key, from: about.item });
  if (!made) return failed(steps);
  // A project that is no repository has no place for each contender to
  // work in apart, and its test is not done there, rather than have them
  // work over one another in its folder.
  if (made.came === "none") {
    steps.failing = { key: "apart", why: APART, own: true };
    return failed(steps);
  }
  var given = {
    project: about.project, item: about.item, channel: about.channel, dir: made.dir, thread: "contend",
    way: about.way, compared: about.counted, entry: id, hidden: about.hidden, asking: about.asking,
  };
  var finishing = about.finishing || {};
  for (var name in finishing) given[name] = finishing[name];
  var work = steps.need("work", "call", { blueprint: "std/work", as: "work-" + about.way, with: given });
  if (!work) return failed(steps);
  var kept = steps.need("kept", "place.keep", {
    item: about.key, dir: made.dir, by: or(work.by, ""), message: about.item + ": " + about.way, unkept_ok: true,
  });
  if (!kept) return failed(steps);
  var changed = steps.need("changed", "place.changed", { item: about.key, against: about.item, patch: about.patch });
  if (!changed) return failed(steps);
  var said = steps.need("said", "record.update", { id: id, fields: {
    agent: or(work.by, ""), said: or(work.reply, ""), changed: or(changed.changed, ""), patch: or(changed.patch, ""),
    not_held_apart: or(work.unhidden, false), branch: "lane/" + about.key, state: "kept",
  } });
  if (!said) return failed(steps);
  // Or that its work could not be kept, or its agent did not do it.
  if (work.came !== "on" || or(kept.unkept, "") !== "") {
    if (!steps.need("unkept", "record.update", { id: id, fields: { state: "unkept" } })) return failed(steps);
  }
  return { end: "done", said: { came: or(work.came, "nothing"), agent: or(work.by, ""), unhidden: or(work.unhidden, false) } };
}

// What it answers once something it cannot go on without failed, or is
// still in hand: the run failed with why, and its row is marked as it
// fails (`on_fail`).
function failed(steps) {
  if (!steps.failing) return { do: steps.decided };
  var why = steps.failing;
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
