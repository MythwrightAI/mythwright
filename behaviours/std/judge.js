// std/judge: how the entries of a card's A/B test are judged where judges
// pick: one judge (`seats: 1`), or a council of several who each pick for
// themselves, side by side, and what their picks come to with `needed` of
// them agreeing (`contest.tally`). A test names the judging it is judged
// by, so one of a project's own takes this one's place as a segment does:
// copy this, change it, and load it under a name of the project's.
//
// Or a council that talks it over and concludes (`council: talks`): its
// seats talk a stretch at a time, each shown what the others said so far,
// and end with the letter of the entry they would take, or nothing while
// they are not settled, until enough of them would take one entry or it may
// talk no more (`contest.talked` for what each stretch comes to).
//
// Each judge is an agent's turn in a conversation of its own
// (`judge:<card>:<seat>`), never one of the agents that worked an entry
// (`not`), and a council's judges are each another agent where there are
// enough. Asked again after a restart, each is given the turn it had.
//
// What `blueprints/std/judge.bp`, `std/judge-seat` and `std/judge-talk`
// did, as one blueprint.

var meta = {
  name: "std/judge",
  version: "3",
  description: "Judges a card's A/B test by picks: one judge, or a council whose picks are counted.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project it works in." },
    { name: "item", label: "Card", kind: "text", sentence: "The card." },
    { name: "entries", label: "Entries", kind: "list", sentence: "The entries to judge, as their rows say them." },
    { name: "judge_slot", label: "Judge", kind: "text", default: "", sentence: "The agent who judges, where one is named." },
    { name: "judge_role", label: "Judge role", kind: "text", default: "reviewer", sentence: "Else the role whose agents judge." },
    { name: "seats", label: "Seats", kind: "number", default: 1, sentence: "How many judge, each for itself." },
    {
      name: "stretches", label: "Stretches", kind: "number", default: 3,
      sentence: "How many stretches a council that talks may take before nothing is decided.",
    },
    {
      name: "needed", label: "Votes needed", kind: "number", default: 0,
      sentence: "How many have to agree on one entry; the one picked most, alone, if 0 (every seat, where they talk).",
    },
    {
      name: "council", label: "Council", kind: "text", default: "votes",
      sentence: "How several come to one answer: `votes`, each for itself; or `talks`, talking it over a stretch at a time.",
    },
    { name: "told", label: "Instructions", kind: "text", default: "", sentence: "What the test says to its judges, in its own words." },
    { name: "then", label: "How to decide the result", choices: ["person", "highest", "most"], kind: "text", default: "person", sentence: "Taken by a judging that scores; not this one's." },
    { name: "scale", label: "Scale", kind: "number", default: 10, sentence: "Taken by a judging that scores; not this one's." },
    { name: "blind", label: "Hide names", kind: "flag", default: true, sentence: "Whether the judges know the entries by letters alone." },
    { name: "not", label: "Excluded agents", kind: "list", default: [], sentence: "Agents that may not judge: those that worked an entry." },
    { name: "asking", label: "Card round", kind: "text", default: "", sentence: "Which round of the card this is, for asking each judge once." },
  ],
  does: ["contest.shown", "board.get", "text.put", "agent.task", "contest.tally", "contest.talked"],
  holds: ["board", "agents", "blueprints"],
  ends: ["done"],
  // It keeps nothing as it goes, as its text did (`durable: false`): begun
  // again, every decision of it is the same done twice.
  keeps_nothing: true,
  cases: [
    {
      name: "one judge picks, and what it picked is tallied",
      view: {
        about: { project: "shop", item: "shop-1", entries: [{ way: "otter", letter: "A" }], judge_slot: "",
          judge_role: "judge", seats: 1, needed: 0, council: "votes", told: "", blind: true, not: ["w1"],
          asking: "r1" },
        done: [
          { key: "shown", do: "contest.shown", status: "ended", output: {
            seated: ["seat-1"], letters: ["A"], text: "A: …",
          } },
          { key: "card", do: "board.get", status: "ended", output: { title: "Add a cart", body: "" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Judge it." } },
          { key: "seat-1", do: "agent.task", status: "ended", output: {
            slot: "shop-judge-1", decision: "A", reply: "A does it.",
          } },
        ],
      },
      answer: { do: [
        { key: "shown", must: true, do: "contest.shown", with: { entries: [{ way: "otter", letter: "A" }], blind: true, seats: 1 } },
        { key: "card", must: true, do: "board.get", with: { id: "shop-1" } },
        { key: "asks", must: true, do: "text.put", with: { parts: [{ from: "judge.md", with: {
          item: "shop-1", title: "Add a cart", body: "", told: "", how: [{ from: "judge/pick.md" }], shown: "A: …",
        } }] } },
        { key: "seat-1", do: "agent.task", with: {
          slot: "", role: "judge", thread: "judge:shop-1:seat-1", apart: "judge:shop-1:", not: ["w1"],
          options: ["A"], prompt: "Judge it.", asking: "seat-1-r1",
        } },
        { key: "tally", must: true, do: "contest.tally", with: {
          entries: [{ way: "otter", letter: "A" }], needed: 0,
          picks: [{ by: "shop-judge-1", pick: "A", words: "A does it.", text: "A does it." }],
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
  if (about.council === "talks") return talked(steps, about, shown, card);
  var asks = steps.need("asks", "text.put", { parts: [{ from: "judge.md", with: {
    item: about.item, title: card.title, body: card.body, told: about.told, how: [{ from: "judge/pick.md" }],
    shown: shown.text,
  } }] });
  if (!asks) return steps.answer();
  var picks = seated(steps, about, shown.seated, shown.letters, asks.text, about.asking, "");
  if (!picks) return steps.answer();
  var tally = steps.need("tally", "contest.tally", { entries: about.entries, picks: picks, needed: about.needed });
  if (!tally) return steps.answer();
  return { end: "done", said: {
    judged: or(tally.came, ""), winner: or(tally.winner, ""), why: or(tally.why, ""), said: or(tally.verdicts, []),
    by: or(about.judge_slot, ""),
  } };
}

// A council that talks it over, a stretch at a time, until enough of it
// agree or it may talk no more.
function talked(steps, about, shown, card) {
  var title = or(card.title, "");
  var body = or(card.body, "");
  var stretch = 1;
  var soFar = "";
  var came = [];
  for (;;) {
    var how = [{ from: "judge/talk.md", with: { stretch: stretch } }];
    how.push({ if: soFar !== "", from: "judge/talked.md", with: { so_far: soFar } });
    var asks = steps.need("asks-" + stretch, "text.put", { parts: [{ from: "judge.md", with: {
      item: about.item, title: title, body: body, told: about.told, how: how, shown: shown.text,
    } }] });
    if (!asks) return steps.answer();
    var asking = about.asking + "-" + stretch;
    var last = seated(steps, about, shown.seated, shown.letters, asks.text, asking, "-" + stretch);
    if (!last) return steps.answer();
    var said = steps.need("talked-" + stretch, "contest.talked", {
      entries: about.entries, last: last, needed: about.needed, turns: stretch, most: about.stretches,
      so_far: soFar,
    });
    if (!said) return steps.answer();
    came.push(said);
    if (said.came !== "again") break;
    stretch = said.next;
    soFar = said.transcript;
  }
  // What the council came to, after however many stretches it took: each
  // stretch's word where the one after it said none.
  var judged = null, winner = null, why = null, verdicts = null;
  for (var at = came.length - 1; at >= 0; at--) {
    judged = or(judged, came[at].came);
    winner = or(winner, came[at].winner);
    why = or(why, came[at].why);
    verdicts = or(verdicts, came[at].verdicts);
  }
  return { end: "done", said: {
    judged: or(judged, ""), winner: or(winner, ""), why: or(why, ""), said: or(verdicts, []),
    by: or(about.judge_slot, ""),
  } };
}

// Every seat at once, each an agent's turn of its own asked `prompt`, and
// what each said, in the order of the seats, once all have; nothing while
// any is still in hand. A seat whose turn failed said nothing.
function seated(steps, about, seats, letters, prompt, asking, stretch) {
  var gave = [];
  var all = true;
  (seats || []).forEach(function (seat) {
    var turn = steps.decide(seat + stretch, "agent.task", {
      slot: about.judge_slot, role: about.judge_role, thread: "judge:" + about.item + ":" + seat,
      apart: "judge:" + about.item + ":", not: about.not, options: letters, prompt: prompt,
      asking: seat + "-" + asking,
    });
    if (!turn) {
      all = false;
    } else if (turn.status === "ended") {
      var out = turn.output || {};
      gave.push({ by: out.slot, pick: or(out.decision, ""), words: out.reply, text: out.reply });
    } else {
      gave.push(null);
    }
  });
  return all ? gave : null;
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
