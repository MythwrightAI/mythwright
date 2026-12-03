// std/timed: how long each card took, a table of the project's with a row
// for each card that reaches the board's last column, read from the
// card's own history (its moves and when each was), never kept as it goes.
//
// What the blueprints `std/timed`, `std/timed-table` and `std/timed-card`
// (each at version 2) did between them, as one blueprint that stands. A
// row says when the card was added and when it came to the last column,
// the time between, how long it was in each column on the way, how many
// times it was sent back and who worked it. What a history comes to is a
// block's (`timed.read`), and what the table is made of another's
// (`timed.fields`): nothing is worked out here.
//
// The cards that were done before it was there are filled in once, as it
// is applied, a hundred at a time (`std/timed-cards`); a card done after is
// written as its history says it came to the last column (moved there, or
// added there), and again each time it comes there. A card's row is kept
// under the card's own number (`record.keep`), so it is found by its id
// alone. The table is declared again whenever the board's columns change,
// so a column added has its time kept from then on; its rows are written
// by this and nobody else (`by_hand: false`). It counts and never scores.

var meta = {
  name: "std/timed",
  version: 3,
  description: "Keeps how long each card took to reach the board's last column, a row a card, read from its history.",
  takes: [
    { name: "project", kind: "text", says: "The project it works in." },
    { name: "working", kind: "text", default: "doing", says: "The column cards are worked in: whoever moves a card there by hand is said to have worked it, beside the agents that say they did." },
  ],
  // A line written in a card's history that it was moved or added, each
  // in the card's own turn: read once the line is there, so that what its
  // history comes to has it. The board's columns set from its page, or its
  // table declared again with others: the table is declared again on them.
  hears: [
    { name: "came", on: "collection.history", where: { project: "${params.project}", name: "board", topic: "board.item.moved" }, turn: "${event.data.record}" },
    { name: "created", on: "collection.history", where: { project: "${params.project}", name: "board", topic: "board.item.created" }, turn: "${event.data.record}" },
    { name: "columns", on: "board.columns", where: { project: "${params.project}" } },
    { name: "declared", on: "collection.ensured", where: { project: "${params.project}", name: "board" } },
  ],
  does: ["board.list", "timed.fields", "timed.read", "collection.ensure", "record.keep"],
  ends: ["on"],
  cases: [
    {
      name: "reads the board's columns first, with no card read",
      view: { about: { project: "shop", working: "doing" }, done: [] },
      answer: { do: [{ key: "board", do: "board.list", with: { project: "shop", ids: [] } }] },
    },
    {
      name: "keeps the row of a card its history says is done",
      view: {
        about: { project: "shop", working: "doing" },
        kept: { columns: ["draft", "done"], last: "done" },
        by: "came",
        heard: { data: { record: "shop-3" } },
        done: [{ key: "timed", do: "timed.read", status: "ended", output: { came: "done", number: 3, row: { total: 5 } } }],
      },
      answer: {
        do: [
          { key: "timed", do: "timed.read", with: { id: "shop-3", columns: ["draft", "done"], working: "doing" } },
          { key: "kept", do: "record.keep", with: { project: "shop", collection: "timed", number: 3, fields: { total: 5 } } },
        ],
      },
    },
    {
      name: "passes by a card that came anywhere but the last column",
      view: {
        about: { project: "shop", working: "doing" },
        kept: { columns: ["draft", "done"], last: "done" },
        by: "came",
        heard: { data: { record: "shop-3" } },
        done: [{ key: "timed", do: "timed.read", status: "ended", output: { came: "on" } }],
      },
      answer: { end: "on" },
    },
  ],
};

var WAIT = {};

// How many cards already done one filling-in reads.
var AT_ONCE = 100;

function steps(view) {
  var decided = [];
  var done = view.done || [];
  function find(key) {
    for (var i = 0; i < done.length; i++) if (done[i].key === key) return done[i];
    return null;
  }
  return {
    decided: decided,
    need: function (key, does, given) {
      decided.push({ key: key, do: does, with: given });
      var one = find(key);
      if (!one || one.status === "in hand") throw WAIT;
      if (one.status === "failed") {
        decided.push({ key: "failed-for", do: "fail", with: { message: "step `" + key + "` failed: " + (one.why || "") } });
        throw WAIT;
      }
      return one.output || {};
    },
  };
}

// The table, declared from the board's columns as they are: a time for
// each column but the last. Declaring it again over the rows there are
// keeps what they hold. Kept: the board's columns, for what is heard to go by.
function declared(s, about) {
  var board = s.need("board", "board.list", { project: about.project, ids: [] });
  var shape = s.need("shape", "timed.fields", { columns: board.columns });
  s.need("table", "collection.ensure", {
    name: "timed",
    project: about.project,
    fields: shape.fields,
    // Its rows are written by what keeps it, and nobody else.
    by_hand: false,
    views: { timed: { kind: "table" } },
  });
  s.need("kept", "set", { columns: board.columns, last: shape.last });
  return { columns: board.columns, last: shape.last };
}

function next(view) {
  var s = steps(view);
  var about = view.about || {};
  var kept = view.kept || {};
  try {
    if (!view.heard) {
      var table = declared(s, about);
      // The cards in the last column already, filled in once.
      var done = s.need("done", "board.list", { project: about.project, status: table.last });
      var ids = done.ids || [];
      for (var at = 0; at < ids.length; at += AT_ONCE) {
        s.need("each-" + (at / AT_ONCE + 1), "call", {
          blueprint: "std/timed-cards",
          as: "timed-" + ids[at],
          with: { project: about.project, ids: ids.slice(at, at + AT_ONCE), columns: table.columns, working: about.working },
        });
      }
      return { end: "on" };
    }
    if (view.by === "columns" || view.by === "declared") {
      declared(s, about);
      return { end: "on" };
    }
    // A card that came to the last column has its row kept, each time it
    // comes there; one that came anywhere else is passed by.
    var id = view.heard.data.record;
    var timed = s.need("timed", "timed.read", { id: id, columns: kept.columns, working: about.working });
    if (timed.came === "done") {
      s.need("kept", "record.keep", { project: about.project, collection: "timed", number: timed.number, fields: timed.row });
    }
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
