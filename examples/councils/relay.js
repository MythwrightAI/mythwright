// A relay (C3 of the council test). Whoever worked a card hands it to an
// editor, who hands it to a finisher, each building on the last's work
// where the card is worked and shown what the one before said. An editor
// whose program fails is replaced by another editor, never the one that
// failed, shown the same. A second editor or the finisher failing fails
// the round, which leaves the card in doing saying why.
//
// A row of `segments` at 15 where cards are worked (`does=relay`), after
// the usual work (which hands it `by`, `dir` and `reply`) and before the
// usual keeping, so what the three leave is kept on the card's branch.

var meta = {
  name: "relay",
  takes: [
    { name: "project", kind: "text", sentence: "The project it works in." },
    { name: "item", kind: "text", sentence: "The card." },
    { name: "by", kind: "text", default: "", sentence: "Who worked the card." },
    { name: "dir", kind: "text", default: "", sentence: "Where it was worked." },
    { name: "reply", kind: "text", default: "", sentence: "What whoever worked it said." },
    { name: "asking", kind: "text", default: "", sentence: "The word of this asking." },
  ],
  does: ["board.get", "agent.task"],
  ends: ["on"],
};

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function settled(one) {
  return one && one.status !== "in hand";
}

function turn(about, card, role, word, thread, says, not) {
  return { key: word, do: "agent.task", with: {
    role: role,
    not: not,
    thread: "relay:" + about.item + ":" + thread,
    cwd: about.dir || "",
    options: ["done"],
    asking: (about.asking || "") + "-" + thread,
    prompt: "Card " + about.item + ": " + (card.title || "") + "\n\n" + (card.body || "") + "\n\n" + says,
  } };
}

function next(view) {
  var about = view.about || {}, by = about.by || "its worker";
  var decided = [{ key: "card", do: "board.get", with: { id: about.item } }];
  var card = found(view, "card");
  if (!settled(card)) return { do: decided };
  if (card.status === "failed") return { do: decided.concat([fail("the card could not be read: " + card.why)]) };
  card = card.output || {};
  var editing = "You are the second of three in a relay on this card. " + by + " worked it first, and its work " +
    "is where you are. Build on it, and end with done. " + by + " said:\n\n" + (about.reply || "");
  decided.push(turn(about, card, "editor", "edited", "editor", editing, []));
  var edited = found(view, "edited");
  if (!settled(edited)) return { do: decided };
  var editor = edited;
  if (edited.status === "failed") {
    var failed = (edited.output || {}).slot;
    var instead = "You are the second of three in a relay on this card, in place of an editor who could not " +
      "finish. " + by + " worked it first, and its work is where you are. Build on it, and end with done. " + by +
      " said:\n\n" + (about.reply || "");
    decided.push(turn(about, card, "editor", "taken_over", "editor-again", instead, failed ? [failed] : []));
    editor = found(view, "taken_over");
    if (!settled(editor)) return { do: decided };
    if (editor.status === "failed") return { do: decided.concat([fail("a second editor could not do it: " + editor.why)]) };
  }
  var who = (editor.output || {}).slot || "the editor";
  var finishing = "You are the last of three in a relay on this card. " + by + " worked it first and " + who +
    " built on that; the work is where you are. Finish it, and end with done. " + who + " said:\n\n" +
    ((editor.output || {}).reply || "");
  decided.push(turn(about, card, "finisher", "finished", "finisher", finishing, []));
  var finished = found(view, "finished");
  if (!settled(finished)) return { do: decided };
  if (finished.status === "failed") return { do: decided.concat([fail("its finisher could not do it: " + finished.why)]) };
  return { end: "on", said: { came: "on", says: (finished.output || {}).reply || "" } };
}

// The round fails with why, which leaves the card in doing saying so.
function fail(why) {
  return { key: "failed", do: "fail", with: { message: why } };
}
