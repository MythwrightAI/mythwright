// std/contest: a card's A/B test, done where the card is worked: one of
// the things done with a card there (a segment), laid into its list in the
// place of the work by `std/ab` while the card has a test to be done.
//
// It finds which of the card's tests is to be done now (the oldest that
// has not come to something) and has it done (`std/contended`): each
// contender works the card in a place of its own, the judges look, and the
// winner's work becomes the card's, so that what comes after it in the
// list (keeping, sending) and the review take it as they take any card's.
// It ends in the word the test came to: `on`, `asks` (a person is asked
// which entry is taken) or `left`. A card that comes again once its test
// came to a winner (sent back from its review) is worked by the winner's
// agent, whether or not the card's list says so yet.
//
// What `blueprints/std/contest.bp` did, as a blueprint.

var meta = {
  name: "std/contest",
  version: "5",
  description: "Has a card's next A/B test done where the card is worked, as one of the things done with it there.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project it works in." },
    { name: "item", label: "Card", kind: "text", sentence: "The card." },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where what comes of it is reported; nowhere if empty." },
    { name: "asking", label: "Card round", kind: "text", default: "", sentence: "Which round of the card this is, for asking each agent once." },
    {
      name: "answer", label: "Answer", kind: "flag", default: false,
      sentence: "What was said as the card came is the answer to which entry is taken.",
    },
    { name: "note", label: "Note", kind: "text", default: "", sentence: "What was said as the card came." },
    {
      name: "back", label: "Returned from review", kind: "flag", default: false,
      sentence: "The card was worked before and comes again: sent back from its review.",
    },
    {
      name: "finish", label: "Finishing steps", kind: "list", default: [],
      sentence: "How the card is finished where it is worked, as its stage's row says (`std/turn`): each " +
        "contender is told it.",
    },
    { name: "later", label: "Follow-up checks", kind: "list", default: [], sentence: "With `finish`: what somebody else checks after a contender." },
    { name: "lasts", label: "Time limit", kind: "text", default: "", sentence: "How long a contender's turn may take, as `45m`." },
  ],
  does: ["rows.read", "contest.pending"],
  holds: ["board", "records", "agents", "shell", "projects", "blueprints", "channels"],
  ends: ["done"],
  // It keeps nothing as it goes, as its text did (`durable: false`): begun
  // again, every decision of it is the same done twice.
  keeps_nothing: true,
  cases: [
    {
      name: "the test to be done now is done",
      view: {
        about: { project: "shop", item: "shop-1", asking: "r1", note: "", answer: false, back: false,
          channel: "shop", finish: [], later: [], lasts: "" },
        done: [
          { key: "tests", do: "rows.read", status: "ended", output: { chosen: [{ id: "t1", card: "shop-1" }] } },
          { key: "next", do: "contest.pending", status: "ended", output: {
            came: "next", contest: { id: "t1", card: "shop-1" }, id: "t1",
          } },
        ],
      },
      answer: { do: [
        { key: "tests", must: true, do: "rows.read", with: {
          project: "shop", collection: "contests", saying: { card: "shop-1" }, fill: {
            judging: "std/judge", judges: "reviewer", seats: 1, needed: 0, council: "votes", stretches: 3,
            then: "person", scale: 10, known_by: "letters", losers: "branch", alone: "person",
            undecided: "person", challengers: "judged", state: "waiting",
          },
        } },
        { key: "next", must: true, do: "contest.pending", with: { item: "shop-1", contests: [{ id: "t1", card: "shop-1" }] } },
        { key: "done", must: true, do: "call", with: { blueprint: "std/contended", as: "contended-shop-1", with: {
          project: "shop", item: "shop-1", test: { id: "t1", card: "shop-1" }, asking: "r1", answer: false,
          note: "", channel: "shop", finish: [], later: [], lasts: "",
        } } },
      ] },
    },
    {
      name: "nothing left to do ends saying the test is no longer there",
      view: {
        about: { project: "shop", item: "shop-1" },
        done: [
          { key: "tests", do: "rows.read", status: "ended", output: { chosen: [] } },
          { key: "next", do: "contest.pending", status: "ended", output: { came: "none", contest: null, id: "" } },
        ],
      },
      answer: { end: "done", said: {
        came: "left",
        says: "its A/B test is no longer there to be done; move it to ready again and it is worked as any card is",
        why: "its A/B test is no longer there to be done", asker: "", question: "", by: "", dir: "",
      } },
    },
  ],
};

// What a test that says nothing is taken to say.
var FILL = {
  judging: "std/judge", judges: "reviewer", seats: 1, needed: 0, council: "votes", stretches: 3, then: "person",
  scale: 10, known_by: "letters", losers: "branch", alone: "person", undecided: "person", challengers: "judged",
  state: "waiting",
};

function next(view) {
  var about = view.about || {};
  var steps = new Steps(view);
  var tests = steps.need("tests", "rows.read", {
    project: about.project, collection: "contests", saying: { card: about.item }, fill: FILL,
  });
  if (!tests) return steps.answer();
  var pending = steps.need("next", "contest.pending", { item: about.item, contests: tests.chosen });
  if (!pending) return steps.answer();
  var done = null;
  var again = null;
  if (pending.came === "next") {
    done = steps.need("done", "call", { blueprint: "std/contended", as: "contended-" + about.item, with: {
      project: about.project, item: about.item, test: pending.contest, asking: about.asking,
      answer: about.answer, note: about.note, channel: about.channel, finish: about.finish,
      later: about.later, lasts: about.lasts,
    } });
    if (!done) return steps.answer();
  }
  if (pending.came === "done") {
    // A test that came to a winner already asks again for the card's work
    // to be handed to the winner's agent, which the test asks for once it
    // comes to its winner, and where it was stopped before it did.
    var handed = { topic: "contest.handed", test: pending.id, project: about.project };
    if (!steps.need("handed", "emit", handed)) return steps.answer();
    if (about.back) {
      again = steps.need("again", "call", { blueprint: "std/work", as: "again-" + about.item, with: {
        project: about.project, item: about.item, channel: about.channel, agent: pending.agent, back: true,
        note: about.note, answer: about.answer, asking: about.asking, finish: about.finish,
        later: about.later, lasts: about.lasts,
      } });
      if (!again) return steps.answer();
    }
  }
  var d = done || {};
  var a = again || {};
  // A test that came to a winner already (a round begun again after a
  // stop) goes on with the winner's work, which is the card's.
  return { end: "done", said: {
    came: or(d.came, a.came, pending.ends, "left"),
    says: or(d.says, a.says, pending.says,
      "its A/B test is no longer there to be done; move it to ready again and it is worked as any card is"),
    why: or(d.why, a.why, "its A/B test is no longer there to be done"),
    asker: or(d.asker, a.asker, ""),
    question: or(d.question, a.question, ""),
    // Handed on to what is done next: who worked the card, and where.
    by: or(d.by, a.by, pending.agent, ""),
    dir: or(d.dir, a.dir, ""),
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
