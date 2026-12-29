// std/contended: one A/B test of a card, done: what `std/contest` has done
// where the card is worked, and what anything else that has a card tried
// several ways at once calls.
//
// Each contender is a way of the comparison the test is counted under, and
// works the card in a place of its own, cut from what the card had so far,
// all of them at once (`std/entry`, each started, and waited for
// together). The judging the test names is then called with what each did
// (`std/judge`, `std/judge-scores`, or one of the project's own); what it
// comes to is written on each entry's row, which is what the comparison
// counts; the winner's place becomes the card's (in a shadow test its
// incumbent's, whatever is judged), the rest are kept as branches or thrown
// away as the test says, and the card is given to that one's agent. What
// is decided is the blocks' (`contest.*`).
//
// It keeps nothing as it goes: begun again where the daemon stopped, it
// finds what was done done (the comparison, the rows, the places, each
// agent's turn by its asking) and goes on.
//
// What `blueprints/std/contended.bp` did, as a blueprint.

var meta = {
  name: "std/contended",
  version: "7",
  description: "One A/B test of a card, done: each contender works the card in a place of its own, the judges look, and the winner's work becomes the card's.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project it works in." },
    { name: "item", label: "Card", kind: "text", sentence: "The card." },
    {
      name: "test", label: "Test", kind: "table", offers_in: ["judging"],
      sentence: "The test's row, as `rows.read` gives it with what it leaves unsaid filled in.",
    },
    { name: "asking", label: "Card round", kind: "text", default: "", sentence: "Which round of the card this is, for asking each agent once." },
    {
      name: "answer", label: "Answer", kind: "flag", default: false,
      sentence: "What was said as the card came is a person's answer to which entry is taken.",
    },
    { name: "note", label: "Note", kind: "text", default: "", sentence: "What was said as the card came." },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where the contenders report; nowhere if empty." },
    {
      name: "finish", label: "Finishing steps", kind: "list", default: [],
      sentence: "How the card is finished where it is worked, as its stage's row says (`std/turn`): each " +
        "contender is told it.",
    },
    { name: "later", label: "Follow-up checks", kind: "list", default: [], sentence: "With `finish`: what somebody else checks after a contender." },
    { name: "lasts", label: "Time limit", kind: "text", default: "", sentence: "How long a contender's turn may take, as `45m`." },
  ],
  does: [
    "compare.start", "rows.read", "contest.ways", "record.update", "board.list", "rows.start", "contest.outcome",
    "place.take", "compare.went", "place.clear", "board.update", "compare.end",
  ],
  holds: ["board", "records", "agents", "shell", "projects", "blueprints", "channels"],
  ends: ["done"],
  // It keeps nothing as it goes, as its text did (`durable: false`): begun
  // again, every decision of it is the same done twice.
  keeps_nothing: true,
  cases: [
    {
      name: "every contender works the card at once, and is waited for together",
      view: {
        about: { project: "shop", item: "shop-1", test: { id: "t1", contenders: ["otter", "slate"],
          known_by: "letters", state: "waiting" }, asking: "r1", channel: "shop", finish: [], later: [], lasts: "" },
        done: [
          { key: "begun", do: "rows.read", status: "ended", output: { chosen: [] } },
          { key: "ways", do: "contest.ways", status: "ended", output: {
            came: "ready", comparison: "ab-t1", ways: [], rows: [], finishing: {}, children: ["entry-otter"],
            starts: [{ way: "otter", key: "shop-1--a", name: "n", as: "entry-otter", hidden: [], patch: 9 }],
          } },
          { key: "board", do: "board.list", status: "ended", output: { last: "done" } },
          { key: "compared", do: "compare.start", status: "ended", output: {} },
          { key: "rows", do: "rows.start", status: "ended", output: {} },
          { key: "working", do: "record.update", status: "ended", output: {} },
        ],
      },
      answer: { do: [
        { key: "begun", must: true, do: "rows.read", with: { project: "shop", collection: "entries", saying: { contest: "t1" } } },
        { key: "ways", must: true, do: "contest.ways", with: {
          known: [], rows: [], item: "shop-1", contest: "t1", contenders: ["otter", "slate"], compared: "",
          judges: "", blind: true, shadow: "", finish: [], later: [], lasts: "",
        } },
        { key: "board", must: true, do: "board.list", with: { project: "shop", ids: [] } },
        { key: "compared", must: true, do: "compare.start", with: {
          name: "ab-t1", of: "std/work", per: "entry", also: ["std/work"], also_per: "item", ways: [], counts: [
            { name: "judged", topic: "record.updated", thing: "id", by: ["chose.verdict"] },
            { name: "reviewed", topic: "card.approved", thing: "card", accepts: ["approved"] },
            { name: "moved", topic: "board.item.moved", thing: "id", by: ["to"], accepts: ["done"] },
            { name: "after", topic: "card.reverted", thing: "card", once: ["by"] },
            { name: "after", topic: "card.changed_again", thing: "cards", once: ["by"] },
            { name: "after", topic: "card.fixed", thing: "card", once: ["by"] },
          ],
        } },
        { key: "rows", must: true, do: "rows.start", with: { project: "shop", collection: "entries", rows: [] } },
        { key: "working", must: true, do: "record.update", with: { id: "t1", fields: { state: "working" } } },
        { key: "each-1", must: true, do: "start", with: { blueprint: "std/entry", as: "entry-otter", with: {
          project: "shop", item: "shop-1", way: "otter", key: "shop-1--a", name: "n", counted: "ab-t1",
          hidden: [], patch: 9, asking: "otter-r1", channel: "shop", finishing: {},
        } } },
      ] },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var test = about.test || {};
  var steps = new Steps(view);
  var named = or(test.compared, "") !== "";
  var had = null;
  if (named) {
    // The ways the comparison it is counted under has already, where it
    // names a shared one; nothing where it has none yet.
    had = steps.decide("had", "compare.start", { name: test.compared, of: "std/work", per: "entry", ways: [] });
    if (!had) return steps.answer();
  }
  var begun = steps.need("begun", "rows.read", {
    project: about.project, collection: "entries", saying: { contest: test.id },
  });
  if (!begun) return steps.answer();
  var blind = test.known_by !== "ways";
  var ways = steps.need("ways", "contest.ways", {
    known: or(ended(had).ways, []), rows: or(begun.chosen, []), item: about.item, contest: test.id,
    contenders: or(test.contenders, []), compared: or(test.compared, ""), judges: or(test.judges, ""),
    blind: blind, shadow: or(test.shadow, ""), finish: about.finish, later: about.later, lasts: about.lasts,
  });
  if (!ways) return steps.answer();
  if (ways.came === "wrong") {
    // A test set up wrongly says so on its row, and the card is left for a person.
    var wrong = { id: test.id, fields: { state: "left", why: ways.why } };
    if (!steps.need("wrong", "record.update", wrong)) return steps.answer();
    return { end: "done", said: {
      came: "left", says: or(ways.why, ""), why: or(ways.why, ""), asker: test.id, question: "", by: "", dir: "",
    } };
  }
  var board = steps.need("board", "board.list", { project: about.project, ids: [] });
  if (!board) return steps.answer();
  if (test.state !== "asking") {
    var counted = counts(steps, about, ways, board);
    if (counted !== true) return counted;
  }
  var entries = steps.need("entries", "rows.read", {
    project: about.project, collection: "entries", saying: { contest: test.id },
  });
  if (!entries) return steps.answer();
  var asked = {
    entries: entries.chosen, answer: about.note, answered: about.answer, losers: test.losers,
    undecided: test.undecided, alone: test.alone, incumbent: ways.incumbent, challengers: test.challengers,
  };
  var first = steps.need("first", "contest.outcome", asked);
  if (!first) return steps.answer();
  var judged = {};
  if (first.came === "judge") {
    judged = steps.need("judged", "call", { blueprint: test.judging, as: "judged-" + about.item, with: {
      project: about.project, item: about.item, entries: first.judge, judge_slot: ways.judge_slot,
      judge_role: ways.judge_role, seats: test.seats, needed: test.needed, council: test.council,
      stretches: test.stretches, told: or(test.told, ""), then: test.then, scale: test.scale, blind: blind,
      not: first.worked, asking: about.asking,
    } });
    if (!judged) return steps.answer();
  }
  var outcome = copy(asked, {
    judged: or(judged.judged, ""), winner: or(judged.winner, ""), said: or(judged.said, []),
    why: or(judged.why, ""), question: or(judged.question, ""), by: or(judged.by, ""),
  });
  var came = steps.need("came", "contest.outcome", outcome);
  if (!came) return steps.answer();
  return judgedSo(steps, about, test, ways, came);
}

// What a decision that may fail gave, once it ended; nothing otherwise.
function ended(done) {
  return done && done.status === "ended" ? done.output || {} : {};
}

// The comparison it is counted under, each contender a way of it, its
// things the entries' rows; a row for each contender, unless it has one;
// the test said to be under way; and every contender at work at once, but
// one whose work is over already, waited for together. True once all of
// it is done; else the answer to give meanwhile.
function counts(steps, about, ways, board) {
  var test = about.test || {};
  var compared = steps.need("compared", "compare.start", {
    name: ways.comparison, of: "std/work", per: "entry",
    // Work on the card after it is written down as the winner's (`went`) is the winner's way's.
    also: ["std/work"], also_per: "item", ways: ways.ways,
    counts: [
      { name: "judged", topic: "record.updated", thing: "id", by: ["chose.verdict"] },
      // Of the card, once it is written down as the winner's: its review
      // passing, or its coming to the board's last column, is its being accepted.
      { name: "reviewed", topic: "card.approved", thing: "card", accepts: ["approved"] },
      { name: "moved", topic: "board.item.moved", thing: "id", by: ["to"], accepts: [board.last] },
      // What came after the card's work was merged: reverted, its files
      // changed again soon, or a later card that says it fixes it; each
      // once for the card that did it.
      { name: "after", topic: "card.reverted", thing: "card", once: ["by"] },
      { name: "after", topic: "card.changed_again", thing: "cards", once: ["by"] },
      { name: "after", topic: "card.fixed", thing: "card", once: ["by"] },
    ],
  });
  if (!compared) return steps.answer();
  var rows = { project: about.project, collection: "entries", rows: ways.rows };
  if (!steps.need("rows", "rows.start", rows)) return steps.answer();
  var working = { id: test.id, fields: { state: "working" } };
  if (!steps.need("working", "record.update", working)) return steps.answer();
  var start = function (one) {
    return { blueprint: "std/entry", as: one.as, with: {
      project: about.project, item: about.item, way: one.way, key: one.key, name: one.name,
      counted: ways.comparison, hidden: one.hidden, patch: one.patch, asking: one.way + "-" + about.asking,
      channel: about.channel, finishing: ways.finishing,
    } };
  };
  if (!steps.each("each", ways.starts || [], "start", start, true)) return steps.answer();
  if (!steps.need("all", "wait", { ended: ways.children })) return steps.answer();
  return true;
}

// What the judges came to, done: what they said of each entry kept on its
// row, the winner's place made the card's, the others' kept as branches or
// thrown away, the card given to the winner's agent, its history told, the
// test's row saying what it came to, and the card's rounds handed to the
// winner's agent.
function judgedSo(steps, about, test, ways, came) {
  var verdict = function (one) { return { id: one.id, fields: { verdict: one.verdict, scores: one.scores } }; };
  if (!steps.each("verdicts", came.entries || [], "record.update", verdict, true)) return steps.answer();
  var take = null;
  if (came.take !== "") {
    take = steps.need("take", "place.take", { item: about.item, from: came.take });
    if (!take) return steps.answer();
  }
  // Each of these once the place is taken, side by side.
  var waiting = false;
  if (came.take !== "") {
    var went = { name: ways.comparison, thing: about.item, way: came.winner };
    if (!steps.decide("went", "compare.went", went)) waiting = true;
  }
  var kept = function (one) { return { item: one }; };
  if (!steps.each("kept", came.keep || [], "place.clear", kept)) waiting = true;
  var thrown = function (one) { return { item: one, discard: true }; };
  if (!steps.each("thrown", came.discard || [], "place.clear", thrown)) waiting = true;
  if (came.agent !== "") {
    var given = { id: about.item, assignee: "agent:" + came.agent };
    if (!steps.need("given", "board.update", given)) waiting = true;
  }
  if (waiting) return steps.answer();
  var changes = test.state !== came.state;
  // A line of the card's history, said by the run that changes what the
  // test says, before it does, and so once: begun again after a stop
  // between the two, it finds what it said.
  if (came.said !== "" && changes) {
    var said = { topic: "card.contested", card: about.item, project: about.project, said: came.said };
    if (!steps.need("said", "emit", said)) return steps.answer();
  }
  var row = { id: test.id, fields: { state: came.state, winner: came.winner, agent: came.agent, why: came.why } };
  if (!steps.need("row", "record.update", row)) return steps.answer();
  if (came.agent !== "" && changes) {
    // The card's rounds go to the winner's agent from now, the test's row
    // of the card's list saying so (`std/ab`, asked); the fleet has taken
    // that before the test is over.
    var handed = {
      event: "fleet.arranged", timeout: "2m",
      say: { topic: "contest.handed", test: test.id, project: about.project },
    };
    if (!steps.need("handed", "wait", handed)) return steps.answer();
  }
  if (or(test.compared, "") === "" && came.state === "left") {
    // A comparison of the test's own that came to nothing is ended once
    // what the judges said is written; one that came to a winner goes on
    // counting what comes of the card until its review passes (`std/ab`).
    if (!steps.need("ended", "compare.end", { name: ways.comparison })) return steps.answer();
  }
  return { end: "done", said: {
    came: or(came.ends, "left"), says: or(came.said, ways.why, ""), why: or(came.why, ways.why, ""),
    asker: test.id, question: or(came.question, ""), by: or(came.agent, ""), dir: or((take || {}).dir, ""),
  } };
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
