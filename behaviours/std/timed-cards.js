// std/timed-cards: how long each of some cards took, kept as its row of
// the project's table of that (`std/timed`), where it is in the board's
// last column: read from its history, and kept under the card's own
// number, so that its row is found by its id alone however many cards are
// done. What `std/timed-card` (version 2) did for one card, for a hundred
// at a time, one card after another. Each is the same done twice, so a
// stop anywhere comes to the same.

var meta = {
  name: "std/timed-cards",
  version: 1,
  description: "Keeps how long each of some finished cards took, read from its history, as its row of the project's table of that.",
  takes: [
    { name: "project", kind: "text", says: "The project it works in." },
    { name: "ids", kind: "list", says: "The cards, by id." },
    { name: "columns", kind: "list", says: "The board's columns, left to right, as its table keeps a time for them." },
    { name: "working", kind: "text", default: "doing", says: "The column cards are worked in." },
  ],
  does: ["timed.read", "record.keep"],
  ends: ["on"],
  cases: [
    {
      name: "one card after another",
      view: {
        about: { project: "shop", ids: ["shop-1", "shop-2"], columns: ["draft", "done"], working: "doing" },
        done: [{ key: "timed-shop-1", do: "timed.read", status: "ended", output: { came: "on" } }],
      },
      answer: {
        do: [
          { key: "timed-shop-1", do: "timed.read", with: { id: "shop-1", columns: ["draft", "done"], working: "doing" } },
          { key: "timed-shop-2", do: "timed.read", with: { id: "shop-2", columns: ["draft", "done"], working: "doing" } },
        ],
      },
    },
  ],
};

var WAIT = {};

function next(view) {
  var about = view.about || {};
  var done = view.done || [];
  var decided = [];
  function need(key, does, given) {
    decided.push({ key: key, do: does, with: given });
    for (var i = 0; i < done.length; i++) {
      if (done[i].key !== key || done[i].status === "in hand") continue;
      if (done[i].status === "failed") {
        decided.push({ key: "failed-for", do: "fail", with: { message: "step `" + key + "` failed: " + (done[i].why || "") } });
        throw WAIT;
      }
      return done[i].output || {};
    }
    throw WAIT;
  }
  try {
    var ids = about.ids || [];
    for (var i = 0; i < ids.length; i++) {
      var timed = need("timed-" + ids[i], "timed.read", { id: ids[i], columns: about.columns, working: about.working });
      if (timed.came === "done") {
        need("kept-" + ids[i], "record.keep", { project: about.project, collection: "timed", number: timed.number, fields: timed.row });
      }
    }
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: decided };
    throw e;
  }
}
