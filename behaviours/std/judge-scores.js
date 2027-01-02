// std/judge-scores: how the entries of a card's A/B test are judged where
// judges score: each judge scores every entry, side by side, ending with a
// line an entry (`A: 7`); the scores are kept as they were said, and what
// they come to is the test's rule (`then`: a person picks, the usual; the
// highest; the one most judges scored over the others), a tie always being
// left for a person (`contest.scores`).
//
// Each judge is an agent's turn in a conversation of its own
// (`judge:<card>:<seat>`), never one of the agents that worked an entry
// (`not`). Asked again after a restart, each is given the turn it had.
//
// What `blueprints/std/judge-scores.bp` and `std/judge-seat` did, as one
// blueprint.

var meta = {
  name: "std/judge-scores",
  version: "3",
  description: "Judges a card's A/B test by scores: each judge scores every entry, and the test's rule says what the scores come to.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project it works in." },
    { name: "item", label: "Card", kind: "text", sentence: "The card." },
    { name: "entries", label: "Entries", kind: "list", sentence: "The entries to judge, as their rows say them." },
    { name: "judge_slot", label: "Judge", kind: "text", default: "", sentence: "The agent who judges, where one is named." },
    { name: "judge_role", label: "Judge role", kind: "text", default: "reviewer", sentence: "Else the role whose agents judge." },
    { name: "seats", label: "Seats", kind: "number", default: 1, sentence: "How many judge, each for itself." },
    { name: "needed", label: "Votes needed", kind: "number", default: 0, sentence: "Taken by a judging that picks; not this one's." },
    { name: "council", label: "Council", kind: "text", default: "votes", sentence: "Taken by a judging that picks; not this one's." },
    { name: "stretches", label: "Stretches", kind: "number", default: 3, sentence: "Taken by a judging that talks; not this one's." },
    { name: "told", label: "Instructions", kind: "text", default: "", sentence: "What the test says to its judges, in its own words." },
    {
      name: "then", label: "How to decide the result", choices: ["person", "highest", "most"], kind: "text", default: "person",
      sentence: "What the scores come to: `person`, `highest` or `most`.",
    },
    { name: "scale", label: "Scale", kind: "number", default: 10, sentence: "The highest score there is." },
    { name: "blind", label: "Hide names", kind: "flag", default: true, sentence: "Whether the judges know the entries by letters alone." },
    { name: "not", label: "Excluded agents", kind: "list", default: [], sentence: "Agents that may not judge: those that worked an entry." },
    { name: "asking", label: "Card round", kind: "text", default: "", sentence: "Which round of the card this is, for asking each judge once." },
  ],
  does: ["contest.shown", "board.get", "text.put", "agent.task", "contest.scores"],
  holds: ["board", "agents", "blueprints"],
  ends: ["done"],
  // It keeps nothing as it goes, as its text did (`durable: false`): begun
  // again, every decision of it is the same done twice.
  keeps_nothing: true,
  cases: [
    {
      name: "each judge scores, and the scores come to what the test's rule says",
      view: {
        about: { project: "shop", item: "shop-1", entries: [{ way: "otter", letter: "A" }], judge_slot: "",
          judge_role: "judge", seats: 1, told: "", then: "highest", scale: 10, blind: true, not: [], asking: "r1" },
        done: [
          { key: "shown", do: "contest.shown", status: "ended", output: { seated: ["seat-1"], text: "A: …" } },
          { key: "card", do: "board.get", status: "ended", output: { title: "Add a cart", body: "" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Score them." } },
          { key: "seat-1", do: "agent.task", status: "failed", why: "it could not be started" },
        ],
      },
      answer: { do: [
        { key: "shown", must: true, do: "contest.shown", with: { entries: [{ way: "otter", letter: "A" }], blind: true, seats: 1 } },
        { key: "card", must: true, do: "board.get", with: { id: "shop-1" } },
        { key: "asks", must: true, do: "text.put", with: { parts: [{ from: "judge.md", with: {
          item: "shop-1", title: "Add a cart", body: "", told: "",
          how: [{ from: "judge/scores.md", with: { scale: 10 } }], shown: "A: …",
        } }] } },
        { key: "seat-1", do: "agent.task", with: {
          slot: "", role: "judge", thread: "judge:shop-1:seat-1", apart: "judge:shop-1:", not: [], options: [],
          prompt: "Score them.", asking: "seat-1-r1",
        } },
        { key: "scores", must: true, do: "contest.scores", with: {
          entries: [{ way: "otter", letter: "A" }], replies: [null], scale: 10, then: "highest",
        } },
      ] },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var steps = new Steps(view);
  var shown = steps.need("shown", "contest.shown", { entries: about.entries, blind: about.blind, seats: about.seats });
  if (!shown) return steps.answer();
  var card = steps.need("card", "board.get", { id: about.item });
  if (!card) return steps.answer();
  var asks = steps.need("asks", "text.put", { parts: [{ from: "judge.md", with: {
    item: about.item, title: card.title, body: card.body, told: about.told,
    how: [{ from: "judge/scores.md", with: { scale: about.scale } }], shown: shown.text,
  } }] });
  if (!asks) return steps.answer();
  // Every judge scores at once, each for itself; a seat whose turn failed said nothing.
  var replies = [];
  var all = true;
  (shown.seated || []).forEach(function (seat) {
    var turn = steps.decide(seat, "agent.task", {
      slot: about.judge_slot, role: about.judge_role, thread: "judge:" + about.item + ":" + seat,
      apart: "judge:" + about.item + ":", not: about.not, options: [], prompt: asks.text,
      asking: seat + "-" + about.asking,
    });
    if (!turn) {
      all = false;
    } else if (turn.status === "ended") {
      var out = turn.output || {};
      replies.push({ by: out.slot, pick: or(out.decision, ""), words: out.reply, text: out.reply });
    } else {
      replies.push(null);
    }
  });
  if (!all) return steps.answer();
  var scores = steps.need("scores", "contest.scores", {
    entries: about.entries, replies: replies, scale: about.scale, then: about.then,
  });
  if (!scores) return steps.answer();
  return { end: "done", said: {
    judged: scores.came, winner: or(scores.winner, ""), why: or(scores.why, ""), question: or(scores.question, ""),
    said: scores.scores, by: or(about.judge_slot, ""),
  } };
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
Steps.prototype.answer = function () {
  if (this.failing) {
    this.decided.push({ key: this.failing.key + "-failed", do: "fail", with: { message: this.failing.why } });
  }
  return { do: this.decided };
};
