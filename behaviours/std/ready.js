// std/ready: the conductor's word on a card that went past a column a gate
// guards. Each project's conductor applies it, as itself (`ready.keep`), and
// it hears every move of a card on the project's board.
//
// A gate is a row of the project's `segments` that says what column it
// `guards`. The board lets a card past it only by the step that went
// through the gate's stage's list, by whoever the row's `who` names, or
// closed for a reason its `closes` names. This is the fallback after the
// move: a card is ready for a guarded column only where the gate's newest
// run for it passed on the commit the card went on with (said with the move
// by the step that went through the stage's list), as the table the row
// keeps its runs in (`record_to`) says. So what passed is what went on: a
// step after the gate that changed the work sends the card back.
//
// - Ready, or closed for a reason the row names: nothing is done.
// - Let by a row's `who` and not ready: the card is left where it is, and
//   a comment says who let it by and why. Nothing loops with an allowed
//   move.
// - Otherwise: the card goes back to the row's `back_to` (where it came
//   from, where that says nothing), with a comment saying why and what to
//   do. After the row's `rounds` of those (this blueprint's own `rounds`
//   where the row says none) it is left for a person, said once.
//
// A row that only says what a card must have written to come there
// (`requires`, with no stage and nobody in `who`) is no gate: the board
// asks it at the move itself, and nothing is checked after it.
//
// Its putting back is a move to before the gate, which crosses no guard,
// so it never hears itself. What it says is its words
// (`std/prompts/ready/`); what it checks and does is this file, which a
// person may copy and change. Nothing here names a column: each is a cell
// of a row, read in the board's order of columns.

// What the cases are played on: a board's columns and the row of its gate.
var COLUMNS = ["draft", "ready", "doing", "review", "done"];
var GATE = {
  id: "shop-segments-1", title: "Tests", stage: "work", guards: "review", record_to: "gate-runs",
  closes: ["not-planned", "duplicate"],
};

var meta = {
  name: "std/ready",
  version: "2",
  process_name: "Checks the gates of ${params.project}",
  description: "Puts back a card that went past a column a gate guards with no passing run of the gate on what it keeps now, saying why; a move the gate's row allows is left where it is and said.",
  labels: ["checker"],
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project whose board it looks after." },
    { name: "rounds", label: "Rounds", kind: "number", default: 2, sentence: "How often a card is put back past one gate before it is left for a person, where the gate's row says no `rounds`." },
  ],
  hears: [{ name: "moved", on: "board.item.moved", where: { project: "${params.project}" }, turn: "${event.data.id}" }],
  does: ["rows.read", "board.list", "record.list", "text.put", "board.move", "record.comment"],
  holds: ["board", "records", "projects"],
  ends: ["on"],
  cases: [
    {
      name: "a move on a board none of whose rows guards a column is passed by",
      view: { about: { project: "shop", rounds: 2 }, by: "moved", heard: { topic: "board.item.moved", data: { id: "shop-1", from: "doing", to: "review" } },
        done: [{ key: "rows", do: "rows.read", status: "ended", output: { rows: [{ id: "shop-segments-1", title: "Lint", stage: "work" }] } }] },
      answer: { end: "on", said: {} },
    },
    {
      name: "a row that only says what a card must have written is no gate, and nothing is checked after it",
      view: { about: { project: "shop", rounds: 2 }, by: "moved", heard: { topic: "board.item.moved", data: { id: "shop-1", from: "draft", to: "ready" } },
        done: [{ key: "rows", do: "rows.read", status: "ended", output: { rows: [{ id: "shop-segments-1", title: "Details", guards: "ready", requires: ["body"] }] } }] },
      answer: { end: "on", said: {} },
    },
    {
      name: "a card handed on with its gate's newest run passed on the commit it went on with is ready, and left as it is",
      view: { about: { project: "shop", rounds: 2 }, by: "moved",
        heard: { topic: "board.item.moved", data: { id: "shop-1", from: "doing", to: "review", commit: "abc", moves: 3 } },
        done: [
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [GATE] } },
          { key: "board", do: "board.list", status: "ended", output: { columns: COLUMNS } },
          { key: "runs", do: "record.list", status: "ended", output: { items: [{ data: { card: "shop-1", result: "passed", commit: "abc" } }] } },
        ] },
      answer: { end: "on", said: { card: "shop-1", gate: "shop-segments-1", came: "ready" } },
    },
    {
      name: "a card that went on with a commit other than the one its gate passed on goes back where it came from, said why",
      view: { about: { project: "shop", rounds: 2 }, by: "moved",
        heard: { topic: "board.item.moved", data: { id: "shop-1", from: "doing", to: "review", commit: "def", moves: 3 } },
        done: [
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [GATE] } },
          { key: "board", do: "board.list", status: "ended", output: { columns: COLUMNS } },
          { key: "runs", do: "record.list", status: "ended", output: { items: [{ data: { card: "shop-1", result: "passed", commit: "abc" } }] } },
          { key: "back-words", do: "text.put", status: "ended", output: { text: "Back." } },
          { key: "back", do: "board.move", status: "ended", output: {} },
          { key: "back-said", do: "record.comment", status: "ended", output: {} },
        ] },
      answer: { do: [
        { key: "rows", do: "rows.read", with: { project: "shop", collection: "segments" } },
        { key: "board", do: "board.list", with: { project: "shop", ids: ["shop-1"] }, must: true },
        { key: "runs", do: "record.list", with: { project: "shop", collection: "gate-runs" } },
        { key: "back-words", do: "text.put", with: { parts: [{ from: "ready/back.md", with: {
          card: "shop-1", column: "review", title: "Tests", row: "shop-segments-1", stage: "work",
          why: "it passed on abc, and the card went on with def", to: "doing",
        } }] }, must: true },
        { key: "back", do: "board.move", with: { id: "shop-1", to: "doing", note: "Back.", had: 3 }, must: true },
        { key: "back-said", do: "record.comment", with: { id: "shop-1", body: "Back." }, must: true },
        { key: "counted", do: "set", with: { "shop-1 shop-segments-1": 1 }, must: true },
      ] },
    },
    {
      name: "a card a person let by is left where it is, and said who let it by",
      view: { about: { project: "shop", rounds: 2 }, by: "moved",
        heard: { topic: "board.item.moved", data: { id: "shop-1", from: "doing", to: "done", moves: 3,
          let_past: [{ row: "shop-segments-1", title: "Tests", by: "person", because: "tested by hand" }] } },
        done: [
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [GATE] } },
          { key: "board", do: "board.list", status: "ended", output: { columns: COLUMNS } },
          { key: "runs", do: "record.list", status: "ended", output: { items: [] } },
          { key: "let-words", do: "text.put", status: "ended", output: { text: "Let by." } },
          { key: "let", do: "record.comment", status: "ended", output: {} },
        ] },
      answer: { end: "on", said: { card: "shop-1", gate: "shop-segments-1", came: "let", by: "person" } },
    },
    {
      name: "a card put back as often as its gate's row says is left for a person, said once",
      view: { about: { project: "shop", rounds: 2 }, by: "moved", kept: { "shop-1 shop-segments-1": 2 },
        heard: { topic: "board.item.moved", data: { id: "shop-1", from: "doing", to: "review", commit: "def", moves: 7 } },
        done: [
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [GATE] } },
          { key: "board", do: "board.list", status: "ended", output: { columns: COLUMNS } },
          { key: "runs", do: "record.list", status: "ended", output: { items: [{ data: { card: "shop-1", result: "failed", commit: "def" } }] } },
          { key: "left-words", do: "text.put", status: "ended", output: { text: "Left." } },
          { key: "left", do: "record.comment", status: "ended", output: {} },
          { key: "said", do: "emit", status: "ended", output: {} },
        ] },
      answer: { end: "on", said: { card: "shop-1", gate: "shop-segments-1", came: "left" } },
    },
    {
      name: "a card closed for a reason its gate's row names is passed by, and a move back is not looked at",
      view: { about: { project: "shop", rounds: 2 }, by: "moved",
        heard: { topic: "board.item.moved", data: { id: "shop-1", from: "doing", to: "done", closed_as: "duplicate" } },
        done: [
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [GATE] } },
          { key: "board", do: "board.list", status: "ended", output: { columns: COLUMNS } },
        ] },
      answer: { end: "on", said: { card: "shop-1", gate: "shop-segments-1", came: "closed" } },
    },
  ],
};

var WAIT = {};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has ended.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
// A step the run cannot go on without: one that fails fails the run.
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given, must: true });
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};
// A step that may fail: what it gave, or `null` where it failed.
Steps.prototype.may = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given });
  var one = this.done[key];
  if (!one || one.status === "in hand" || !one.status) throw WAIT;
  return one.status === "ended" ? one.output || {} : null;
};

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

function list(value) {
  if (Array.isArray(value)) return value.map(String).map(function (one) { return one.trim(); }).filter(Boolean);
  if (typeof value === "string") return value.split(",").map(function (one) { return one.trim(); }).filter(Boolean);
  return [];
}

// Whether a move from `from` to `to` crosses into `column` or past it, in the board's order of columns.
function crosses(columns, from, to, column) {
  var guarded = columns.indexOf(column), at = columns.indexOf(to), was = columns.indexOf(from);
  return guarded >= 0 && at >= guarded && was < guarded;
}

// Whether a row is a gate: it guards a column, and says more than what a card must have written to come there.
function gates(row) {
  var cells = row.data || row;
  if (or(cells.guards, "") === "") return false;
  return !list(cells.requires).length || or(cells.stage, "") !== "" || list(cells.who).length > 0;
}

// The gates the move crossed, in the order of the rows.
function crossed(rows, columns, data) {
  return rows.filter(function (row) {
    var cells = row.data || row;
    return gates(row) && crosses(columns, data.from, data.to, cells.guards);
  });
}

// The gate's newest run for the card, as the table its row keeps its runs in says.
function newest(items, card) {
  var found = null;
  (items || []).forEach(function (item) {
    var data = item.data || {};
    if (String(or(data.card, "")) === card) found = data;
  });
  return found;
}

// What the run comes to for one move: the steps decided, or what it said as it ended.
function moved(s, about, data, kept) {
  var card = data.id;
  if (!card || data.from === data.to) return {};
  var segments = s.may("rows", "rows.read", { project: about.project, collection: "segments" });
  var rows = segments ? segments.rows || [] : [];
  if (!rows.some(gates)) return {};
  var board = s.need("board", "board.list", { project: about.project, ids: [card] });
  var past = crossed(rows, board.columns || [], data);
  if (!past.length) return {};
  var row = past[0], cells = row.data || row, title = or(cells.title, row.id);
  var holes = { card: card, column: cells.guards, title: title, row: row.id, stage: or(cells.stage, "") };
  // Closed for a reason its row lets past: nothing to check.
  if (data.closed_as && list(cells.closes).indexOf(data.closed_as) >= 0) return { card: card, gate: row.id, came: "closed" };
  var allowed = (data.let_past || []).filter(function (one) { return one.row === row.id; })[0];
  // What the gate keeps of its runs is where its word is: a row that keeps none cannot be asked.
  if (!cells.record_to) return { card: card, gate: row.id, came: "unkept" };
  var runs = s.may("runs", "record.list", { project: about.project, collection: cells.record_to });
  var last = newest(runs ? runs.items : [], card);
  // What the card keeps now, as the step that went through its stage's list said it as it handed it on.
  var commit = or(data.commit, "");
  if (last && last.result === "passed" && last.commit && last.commit === commit) {
    return { card: card, gate: row.id, came: "ready" };
  }
  holes.why = !last ? "no run of it was kept for the card"
    : last.result !== "passed" ? "its last run did not pass"
    : !commit ? "nothing said which commit the card keeps as it went on"
    : "it passed on " + String(last.commit).slice(0, 9) + ", and the card went on with " + commit.slice(0, 9);
  if (allowed) {
    holes.by = allowed.by;
    holes.because = allowed.because ? ": " + allowed.because : "";
    var let_by = s.need("let-words", "text.put", { parts: [{ from: "ready/let.md", with: holes }] });
    s.need("let", "record.comment", { id: card, body: let_by.text });
    return { card: card, gate: row.id, came: "let", by: allowed.by };
  }
  var times = Number(or(kept[card + " " + row.id], 0));
  var most = Number(or(cells.rounds, 0)) || Number(or(about.rounds, 2));
  if (times >= most) {
    holes.times = String(times);
    var left = s.need("left-words", "text.put", { parts: [{ from: "ready/left.md", with: holes }] });
    s.need("left", "record.comment", { id: card, body: left.text });
    s.need("said", "emit", { topic: "card.left", card: card, project: about.project, why: left.text });
    return { card: card, gate: row.id, came: "left" };
  }
  var to = or(cells.back_to, "") || data.from;
  holes.to = to;
  var back = s.need("back-words", "text.put", { parts: [{ from: "ready/back.md", with: holes }] });
  s.need("back", "board.move", { id: card, to: to, note: back.text, had: data.moves });
  s.need("back-said", "record.comment", { id: card, body: back.text });
  var counted = {};
  counted[card + " " + row.id] = times + 1;
  s.need("counted", "set", counted);
  return { card: card, gate: row.id, came: "back", to: to };
}

function next(view) {
  var s = new Steps(view);
  if (view.by !== "moved") return { end: "on", said: {} };
  try {
    var said = moved(s, view.about || {}, (view.heard || {}).data || {}, view.kept || {});
    return { end: "on", said: said };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
