// std/chain-wait: what `std/chain` does for a card that waits on somebody,
// once for each time it is said to wait and each time a rung's time is
// over. The rung that is next for it, if any, acts, and where on the chain
// the card is, is kept on its own row (`rung`). Which rung that is, and the
// sentence, are `chain.next`'s to say. A rung tells whoever it names
// (`tell`); has the agent it names review the card as its stage would
// (`review`); or has the agent look and decide (`look`): back to be
// worked, a person asked, the next rung told now, the question on it
// answered, or it waits as it is, what that comes to being
// `chain.decided`'s. What an agent decides is said to be its own, and a
// move is made only where it may move a card itself.
//
// An agent that looks is given the turn it had (`asking`) where this is
// asked again after a stop; asked again for the same rung, it finds the
// rung begun already and does nothing.
//
// What the blueprint of the same name did (`blueprints/std/chain-wait.bp`,
// version 5), as a blueprint: its steps decided one after another under
// their names, and its outputs what it ends with.

var meta = {
  name: "std/chain-wait",
  version: 7,
  description: "Acts on the next rung of the chain for a card that waits on somebody, each time it is said to wait and each time a rung's time is over.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project it works in." },
    { name: "item", label: "Card", kind: "text", sentence: "The card." },
    { name: "topic", label: "Topic", kind: "text", sentence: "What said there is a wait." },
    { name: "said", label: "Event data", kind: "table", default: {}, sentence: "What that carried." },
    { name: "visit", label: "Visit", kind: "number", default: -1, sentence: "The move count when the timer began." },
    { name: "due", label: "Due", kind: "number", default: -1, sentence: "For a time that came: which rung it came for; -1 for a wait that is begun." },
    {
      name: "asking", label: "Card round", kind: "text", default: "",
      sentence: "Which asking this is, in a word of whatever calls this: an agent that looks is given the turn it had, where this is called again after a restart.",
    },
  ],
  does: [
    "board.get", "rows.read", "record.said", "chain.next", "inbox.tell", "text.put", "actor.holds", "chain.decided",
    "board.move", "board.update",
  ],
  holds: ["inbox", "records", "board", "agents", "blueprints"],
  ends: ["on"],
  cases: [
    {
      name: "back in review at the same rung, the timer for move four is spent",
      view: {
        about: { project: "shop", item: "shop-1", topic: "card.waits", said: { kind: "review" }, due: 1, visit: 4 },
        done: [{ key: "card", do: "board.get", status: "ended", output: {
          status: "review", moves: 7, more: { rung: ["review", "7", "1"] },
        } }],
      },
      answer: { end: "on", said: { later: false, up: false, after: "", next: 0 } },
    },
    {
      name: "a move between reading and claiming the rung prevents the tell and the timer",
      view: {
        about: { project: "shop", item: "shop-1", topic: "card.waits", said: { kind: "review" }, due: 1, visit: 4 },
        done: [
          { key: "card", do: "board.get", status: "ended", output: { status: "review", moves: 4, more: { rung: ["review", "4", "1"] } } },
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "said_on", do: "record.said", status: "ended", output: { worked: [] } },
          { key: "next", do: "chain.next", status: "ended", output: { came: "acts", does: "tell", keep: ["review", 4, 2], later: true, after: "4h", next: 2 } },
          { key: "kept", do: "board.update", status: "ended", output: { unchanged: true } },
        ],
      },
      answer: { end: "on", said: { later: false, up: false, after: "", next: 0 } },
    },
    {
      name: "a card not found has no rung act, and nothing after",
      view: {
        about: { project: "shop", item: "shop-1", topic: "card.waits", said: {}, due: -1, asking: "chain-9" },
        done: [{ key: "card", do: "board.get", status: "failed", why: "no card shop-1" }],
      },
      answer: { end: "on", said: { later: false, up: false, after: "", next: 0 } },
    },
    {
      name: "the rung next tells whoever it names, and where it is is kept",
      view: {
        about: { project: "shop", item: "shop-1", topic: "card.waits", said: {}, due: -1, asking: "" },
        done: [
          { key: "card", do: "board.get", status: "ended", output: { status: "review", labels: [], moves: 4, moved: ["doing", "agent", "", "4"], more: {} } },
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "said_on", do: "record.said", status: "ended", output: { worked: [] } },
          { key: "next", do: "chain.next", status: "ended", output: { came: "acts", does: "tell", who: ["@grace"], says: "It waits.", kind: "review", keep: ["review", 4, 2], later: true, after: "4h", next: 2 } },
          { key: "kept", do: "board.update", status: "ended", output: {} },
          { key: "tell", do: "inbox.tell", status: "ended", output: {} },
        ],
      },
      answer: { end: "on", said: { visit: 4, later: true, up: false, after: "4h", next: 2 } },
    },
  ],
};

var WAIT = {};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has settled.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
// A step the text does not let fail: what it gave, once it has ended. Where
// it fails, so does the run, as the text's did.
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given, must: true });
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};
// A step the text lets fail: what became of it, once it has settled.
Steps.prototype.may = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given });
  var one = this.done[key];
  if (!one || one.status === "in hand") throw WAIT;
  return one;
};

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

// What a step that may fail gave, as a text reads `steps.<it>.out`.
function out(done) {
  return (done && done.output) || {};
}

function ok(done) {
  return !!done && done.status === "ended";
}

// What an agent that looks decided comes to: the card back to be worked, a
// person asked, the question answered; and what is said of it.
function looked(s, about, card, said, next) {
  var parts = [
    {
      from: "chain.md",
      with: {
        says: or(next.says, null), told: or(next.told, null), item: about.item, title: or(card.title, null),
        body: or(card.body, null), column: or(card.status, null), said: or(out(said).text, ""),
      },
    },
    { if: next.kind == "asked", from: "chain/answer.md" },
  ];
  var asks = s.need("asks", "text.put", { parts: parts });
  var look = s.need("look", "call", {
    blueprint: "std/turn", as: "look-" + about.item,
    with: {
      project: about.project, item: about.item, agent: or(next.agent, null), role: or(next.role, null), thread: "chain",
      // Of the role, not one that worked it while there is anyone else.
      apart: "lane:" + about.item, asking: about.asking, ends: or(next.words, null), prompt: or(asks.text, null),
    },
  });
  var holds = null;
  if (or(look.slot, "") !== "") {
    holds = s.need("holds", "actor.holds", { actor: "agent:" + look.slot, scope: "board:write" });
  }
  var now = s.may("now", "board.get", { id: about.item });
  var nowOut = out(now);
  var decided = s.need("decided", "chain.decided", {
    item: about.item, kind: or(next.kind, null), came: or(look.came, null), says: or(look.says, ""), why: or(look.why, ""),
    question: or(look.question, ""), agent: or(look.slot, ""), may_move: or(holds && holds.holds, false), found: ok(now),
    status: or(nowOut.status, ""), taken: or((nowOut.more || {}).taken, ""), asker: or((nowOut.more || {}).asker, ""),
    moved: or(nowOut.moved, []), moves: or(next.moves, null), after: or(next.after, null), further: or(next.further, null),
    worked: or(out(said).worked, []),
  });
  var by = "agent:" + or(look.slot, "");
  switch (or(decided.decided, "")) {
    case "back":
      // Done again after a stop, a card moved since is left where it is.
      s.need("back", "board.move", { id: about.item, to: or(decided.to, null), note: or(decided.note, null), decided: by, had: or(next.moves, null) });
      break;
    case "ask":
      s.need("asked", "inbox.tell", { to: ["applier"], says: or(decided.asks, null), why: or(next.kind, null), about: about.item });
      break;
    case "answer":
      // The question comes off the card, and the answer is said as the agent's.
      var cleared = s.need("unasked", "board.update", {
        id: about.item, fields: { question: "" }, was: { moved: card.moved },
      });
      if (cleared.unchanged) return {};
      s.need("answered", "emit", {
        topic: "card.answered", card: about.item, project: about.project, asker: or((nowOut.more || {}).asker, null),
        body: or(decided.note, null), by: by,
      });
      break;
  }
  return decided;
}

function finished() {
  return { end: "on", said: { later: false, up: false, after: "", next: 0 } };
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  try {
    var card = s.may("card", "board.get", { id: about.item });
    if (!ok(card)) return finished();
    var it = card.output || {};
    if (about.due >= 0 && about.visit !== it.moves) return finished();
    var decided = {};
    var rows = s.need("rows", "rows.read", { project: about.project, collection: "chain" });
    var said = s.may("said_on", "record.said", { id: about.item, since: ["card.worked", "card.asked"] });
    var rung = s.need("next", "chain.next", {
      rows: rows.rows, topic: about.topic, said: about.said, item: about.item, column: or(it.status, null),
      labels: or(it.labels, []), moved: or(it.moved, []), kept: or((it.more || {}).rung, []), due: about.due,
      worked: or(out(said).worked, []), project: about.project,
    });
    if (rung.came !== "acts" && rung.came !== "waiting") return finished();
    // The chain serializes waits per card. Check the visit under the board
    // lock, allowing a retry after this very write survived a stop.
    var kept = s.may("kept", "board.update", {
      id: about.item, fields: { rung: rung.keep },
      was: { moved: or(it.moved, []) },
    });
    if (!ok(kept) || out(kept).unchanged) return finished();
    var acts = rung.came === "acts";
    if (acts && rung.does === "tell") {
      s.need("tell", "inbox.tell", { to: or(rung.who, null), says: or(rung.says, null), why: or(rung.kind, null), about: about.item });
    }
    if (acts && rung.does === "review") {
      // As one of its stage's role would; what it decides is the stage's
      // to act on, and is said as the agent's.
      s.need("review", "emit", {
        topic: "review.due", card: about.item, project: about.project, stage: or(rung.column, null), again: true,
        by: or(rung.agent, null),
      });
    }
    if (acts && rung.does === "look") decided = looked(s, about, it, said, rung);
    return {
      end: "on",
      said: {
        visit: it.moves,
        later: or(rung.later, false),
        up: or(decided.later, false),
        after: or(decided.after, or(rung.after, "")),
        next: or(rung.next, 0),
      },
    };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
