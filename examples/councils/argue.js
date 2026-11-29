// A council that argues a card out (C1 of the council test). Three
// reviewers, each a different agent of the role, are asked side by side a
// round at a time and shown every one's words of the rounds before. Two
// ending with the same word settle it: `approve` passes the card,
// `send_back` sends it back to whoever worked it with what they said.
// After four rounds with no two agreeing, it is left for a person.
//
// It stands in for the usual review, as a row of `segments` at 10 where
// cards are reviewed (`does=argue`), once loaded (`mw blueprint load
// argue.js`). It keeps nothing: everything it knows is what it decided
// and what each decision came to, so a daemon stopped anywhere asks it
// again and it asks nobody twice. Each seat's turn says a word of its own
// (`asking`), so a turn in hand at a stop is found again.

var meta = {
  name: "argue",
  takes: [
    { name: "project", kind: "text", sentence: "The project it works in." },
    { name: "item", kind: "text", sentence: "The card." },
    { name: "role", kind: "text", default: "reviewer", sentence: "The role the three are of." },
    { name: "asking", kind: "text", default: "", sentence: "The word of this asking, for each seat's own." },
  ],
  does: ["board.get", "place.changed", "agent.task"],
  ends: ["on", "back", "left"],
  cases: [
    {
      name: "the card is looked at first",
      view: { about: { item: "shop-1" } },
      answer: { do: [
        { key: "card", do: "board.get", with: { id: "shop-1" } },
        { key: "shown", do: "place.changed", with: { item: "shop-1" } },
      ] },
    },
  ],
};

var SEATS = 3, AGREE = 2, MOST = 4, WORDS = ["approve", "send_back", "undecided"];

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function settled(one) {
  return one && one.status !== "in hand";
}

// What a seat said in a round: who, the word it ended with (none where its
// program failed: it agrees with nobody), and its words.
function said(one) {
  if (one.status === "failed") return { by: "", pick: "", words: "could not answer: " + (one.why || "") };
  var out = one.output || {};
  return { by: out.slot || "", pick: out.decision || "", words: out.reply || "" };
}

// Asked in words that the card and the rounds before make, and nothing
// that changes once the card is merged (what its place has changed): the
// review stage goes through its list again after a stop, and a seat asked
// again in the same words, by the same word, is given the turn it had.
function prompt(about, card, round, before) {
  return "Card " + about.item + ": " + (card.title || "") + "\n\n" + (card.body || "") +
    "\n\nYou are one of three reviewers arguing this card out. This is round " + round + " of at most " + MOST +
    ". Its work is where you are. When two of you end with the same word it is " +
    "settled: approve to pass it, send_back to send it back to whoever worked it with what is wrong. End with " +
    "undecided while you are not sure. After round " + MOST + " with no two agreeing, it goes to a person." +
    "\n\nWhat the council has said so far:\n" + (before || "Nothing yet: this is the first round.");
}

function next(view) {
  var about = view.about || {}, item = about.item;
  var decided = [
    { key: "card", do: "board.get", with: { id: item } },
    { key: "shown", do: "place.changed", with: { item: item } },
  ];
  var card = found(view, "card"), shown = found(view, "shown");
  if (!settled(card) || !settled(shown)) return { do: decided };
  if (card.status === "failed") {
    return { end: "left", said: { came: "left", says: item + ": the council could not read the card: " + card.why } };
  }
  var place = shown.status === "ended" ? shown.output || {} : {};
  var before = [];
  for (var round = 1; round <= MOST; round++) {
    var seats = [];
    for (var seat = 1; seat <= SEATS; seat++) {
      var key = "r" + round + "-seat-" + seat;
      decided.push({ key: key, do: "agent.task", with: {
        role: about.role || "reviewer",
        thread: "argue:" + item + ":seat-" + seat,
        apart: "argue:" + item + ":",
        cwd: place.dir || "",
        options: WORDS,
        asking: "seat-" + seat + "-" + (about.asking || "") + "-r" + round,
        prompt: prompt(about, card.output || {}, round, before.join("\n")),
      } });
      seats.push(found(view, key));
    }
    if (!seats.every(settled)) return { do: decided };
    var all = seats.map(said);
    var by = function (word) { return all.filter(function (one) { return one.pick === word; }); };
    var words = function (some) { return some.map(function (one) { return one.by + ": " + one.words; }).join("\n\n"); };
    if (by("approve").length >= AGREE) return { end: "on", said: { came: "on", says: words(by("approve")) } };
    if (by("send_back").length >= AGREE) {
      return { end: "back", said: { came: "back", says: words(by("send_back")), why: "two of the council sent it back" } };
    }
    all.forEach(function (one, at) {
      before.push("Round " + round + ", " + (one.by || "seat " + (at + 1)) + " (" + (one.pick || "no word") + "): " + one.words);
    });
  }
  var last = all.map(function (one) { return (one.by || "a seat") + " " + (one.pick || "no word"); }).join(", ");
  var says = item + ": no two of the council agreed in " + MOST + " rounds (" + last + "), and it is left for a person";
  return { end: "left", said: { came: "left", says: says, why: "no two of the council agreed" } };
}
