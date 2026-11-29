// Writer and critic (C2 of the council test). Whoever works the card
// writes; a critic, an agent of the role `critic`, reads the work where it
// is and ends `good` or `again`. `good`: the work goes on to be kept.
// `again`: the card goes back to whoever worked it with the critic's
// words, in another round, as often as its stage gives a card again
// (`rounds`); then it is left for a person.
//
// A row of `segments` at 15 where cards are worked (`does=critic`), after
// the usual work, which hands it who worked the card, where and what was
// said (`by`, `dir`, `reply`), and before the usual keeping. The critic is
// told what it is for in the row's own words (`with=told=...`), a setting
// a person changes.

var meta = {
  name: "critic",
  takes: [
    { name: "project", kind: "text", sentence: "The project it works in." },
    { name: "item", kind: "text", sentence: "The card." },
    { name: "title", kind: "text", default: "", sentence: "What the card is called." },
    { name: "by", kind: "text", default: "", sentence: "Who worked the card." },
    { name: "dir", kind: "text", default: "", sentence: "Where it was worked." },
    { name: "reply", kind: "text", default: "", sentence: "What whoever worked it said." },
    { name: "asking", kind: "text", default: "", sentence: "The word of this asking." },
    {
      name: "told", kind: "text",
      default: "Read what was written for this card where you are, and end with good or again.",
      sentence: "What the critic is told it is for.",
    },
  ],
  does: ["agent.task"],
  ends: ["on", "back", "left"],
};

function next(view) {
  var about = view.about || {};
  var asked = { key: "critique", do: "agent.task", with: {
    role: "critic",
    thread: "critic:" + about.item,
    cwd: about.dir || "",
    options: ["good", "again"],
    asking: (about.asking || "") + "-critic",
    prompt: about.told + "\n\nCard " + about.item + ": " + (about.title || "") + "\n\nIt is written by " +
      (about.by || "its worker") + ", who said:\n\n" + (about.reply || ""),
  } };
  var critique = (view.done || []).filter(function (one) { return one.key === "critique"; })[0];
  if (!critique || critique.status === "in hand") return { do: [asked] };
  if (critique.status === "failed") {
    var why = "its critic could not answer: " + (critique.why || "");
    return { end: "left", said: { came: "left", says: about.item + ": " + why, why: why } };
  }
  var out = critique.output || {};
  if (out.decision === "good") return { end: "on", said: { came: "on", says: out.reply || "" } };
  // Anything but `good` is `again`.
  return { end: "back", said: { came: "back", says: out.reply || "", why: "its critic said again" } };
}
