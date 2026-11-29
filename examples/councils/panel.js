// A moderated panel (C4 of the council test). A moderator agent, told in
// plain words how to run it (the row's own `with=told=...`), names which
// of three panelists speaks next, or ends it. This holds the caps: only
// those three may be named, six speaking turns, eight moderator turns;
// once the speaking turns are used only endings are offered; a word it may
// not say is told back to it and counts as one of its turns.
//
// A row of `segments` at 10 where cards are reviewed (`does=panel`),
// standing in for the usual review. `approve` passes the card,
// `send_back` sends it back with the moderator's words, and `person`, or
// eight turns with no ending, leaves it for a person.

var meta = {
  name: "panel",
  takes: [
    { name: "project", kind: "text", sentence: "The project it works in." },
    { name: "item", kind: "text", sentence: "The card." },
    { name: "asking", kind: "text", default: "", sentence: "The word of this asking." },
    {
      name: "told", kind: "text",
      default: "You moderate a panel of three reviewers on this card. Have each speak at least once, let the one who disagrees answer, and end the panel as soon as two of them agree.",
      sentence: "What the moderator is told, in plain words.",
    },
    { name: "members", kind: "list", default: ["seat-1", "seat-2", "seat-3"], sentence: "The seats it may name." },
    { name: "endings", kind: "list", default: ["approve", "send_back", "person"], sentence: "The words that end it." },
    { name: "speakers", kind: "number", default: 6, sentence: "How many speaking turns at most." },
    { name: "turns", kind: "number", default: 8, sentence: "How many turns the moderator has at most." },
  ],
  does: ["board.get", "place.changed", "agent.task"],
  ends: ["on", "back", "left"],
};

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function settled(one) {
  return one && one.status !== "in hand";
}

function has(list, word) {
  return list.indexOf(word) >= 0;
}

function ended(came, says, why) {
  return { end: came, said: { came: came, says: says, why: why } };
}

function next(view) {
  var about = view.about || {}, item = about.item;
  var members = about.members || [], endings = about.endings || [];
  var decided = [
    { key: "card", do: "board.get", with: { id: item } },
    { key: "shown", do: "place.changed", with: { item: item } },
  ];
  var card = found(view, "card"), shown = found(view, "shown");
  if (!settled(card) || !settled(shown)) return { do: decided };
  if (card.status === "failed") return ended("left", item + ": the panel could not read the card: " + card.why, "no card");
  card = card.output || {};
  var dir = shown.status === "ended" ? (shown.output || {}).dir || "" : "";
  var head = "Card " + item + ": " + (card.title || "") + "\n\n" + (card.body || "");
  var soFar = "", note = "", spoken = 0;
  for (var turn = 1; turn <= about.turns; turn++) {
    var speaking = spoken < about.speakers;
    var offered = speaking ? members.concat(endings) : endings;
    var asks = speaking
      ? "Name who speaks next, or end the panel with one of " + endings.join(", ") + ". Speaking turns left: " +
        (about.speakers - spoken) + "."
      : "No speaking turns are left: end the panel with one of " + endings.join(", ") + ".";
    decided.push({ key: "m" + turn, do: "agent.task", with: {
      role: "moderator",
      thread: "panel:" + item + ":moderator",
      cwd: dir,
      options: offered,
      asking: (about.asking || "") + "-m" + turn,
      prompt: about.told + "\n\n" + head + "\n\nThe panel is " + members.join(", ") + ". " + asks +
        " This is your turn " + turn + " of at most " + about.turns + ". " + note + "\n\nWhat has been said:\n" +
        (soFar || "Nothing yet."),
    } });
    var chose = found(view, "m" + turn);
    if (!settled(chose)) return { do: decided };
    if (chose.status === "failed") {
      return ended("left", item + ": the moderator could not go on, and it is left for a person: " + chose.why, "the moderator failed");
    }
    var word = (chose.output || {}).decision || "", reply = (chose.output || {}).reply || "";
    if (word === "approve" && has(endings, word)) return ended("on", reply, "the moderator ended it: approve");
    if (word === "send_back" && has(endings, word)) return ended("back", reply, "the moderator ended it: send_back");
    if (has(endings, word)) return ended("left", item + ": the moderator left it for a person: " + reply, "the moderator ended it: " + word);
    if (!(has(members, word) && speaking)) {
      note = "Your last turn ended with none of the words you may say there; say one of those offered.";
      continue;
    }
    decided.push({ key: "s" + turn, do: "agent.task", with: {
      role: "panelist",
      thread: "panel:" + item + ":" + word,
      apart: "panel:" + item + ":seat",
      cwd: dir,
      asking: (about.asking || "") + "-s" + turn,
      prompt: head + "\n\nYou speak as " + word + " on a panel about this card, which a moderator runs. Its work " +
        "is where you are. The moderator said: " + reply + "\n\nWhat has been said:\n" + (soFar || "Nothing yet."),
    } });
    var spoke = found(view, "s" + turn);
    if (!settled(spoke)) return { do: decided };
    spoken += 1;
    note = "";
    soFar += "\n- " + word + (spoke.status === "failed"
      ? " could not speak."
      : " (" + ((spoke.output || {}).slot || "") + "): " + ((spoke.output || {}).reply || ""));
  }
  var says = item + ": the moderator used its " + about.turns + " turns without ending the panel, and it is left for a person";
  return ended("left", says, "the moderator used all its turns");
}
