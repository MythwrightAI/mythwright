// Like std/chain, wait by starting std/later and hearing its own later.over.
// A chain's review rung is for a person already asked. That event here
// cancels a timer: we want only the hand-backs nobody has taken up.
var project = { project: "${params.project}" };
var meta = {
  name: "std/handbacks",
  version: "1",
  description: "Times hand-backs left in Review and tells one owner, with one fallback for a missed delivery.",
  takes: [
    { name: "project", kind: "text", says: "The project whose board to watch." },
    { name: "column", kind: "text", default: "review", says: "The column work comes back to." },
    { name: "after", kind: "duration", default: "15m", says: "How long a hand-back can wait." },
    { name: "owner", kind: "text", says: "One actor (agent:name or user:id) or applier." },
    { name: "fallback", kind: "text", default: "applier", says: "One actor or applier, tried if the owner has no inbox." },
  ],
  one_at_a_time: true,
  hears: [
    { name: "moved", on: "board.item.moved", where: project },
    { name: "removed", on: "board.item.removed", where: project },
    { name: "person", on: "card.waits", where: project },
    { name: "left", on: "card.left", where: project },
    { name: "held", on: "board.item.held", where: project },
    { name: "review", on: "agent.turn.started", scope: "fleet", where: project },
    { name: "due", on: "later.over", scope: "own" },
  ],
  does: ["collection.ensure", "board.get", "inbox.tell", "record.add", "record.update"],
  holds: ["board:read", "records:write", "projects:write", "inbox:write", "blueprints"],
  ends: ["on"],
  cases: [
    {
      name: "a timer for a previous visit cannot tell about this one",
      view: { by: "due", heard: { topic: "later.over", data: { about: "shop-1", says: { visit: 7 } } },
        kept: { open: [{ card: "shop-1", visit: 12 }] }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "one handle could name both a person and an agent",
      view: { about: { owner: "@ada", fallback: "applier" }, done: [] },
      answer: { do: [{ key: "invalid", do: "fail", must: true, with: { message: "Give each recipient as agent:name, user:id or applier." } }] },
    },
  ],
};

var fields = {
  card: { type: "text" }, moves: { type: "number" }, since: { type: "number" },
  owner: { type: "text" }, fallback: { type: "text" }, passed: { type: "list" },
  told: { type: "text" }, ended: { type: "number" }, elapsed_ms: { type: "number" },
};

function recipient(name) {
  return name === "applier" || /^(agent|user):[^\s:]+$/.test(name);
}

function timer(one) {
  return "handback-" + one.visit;
}

function watch(step, about) {
  if (!recipient(about.owner) || !recipient(about.fallback)) {
    step("invalid", "fail", { message: "Give each recipient as agent:name, user:id or applier." });
    return;
  }
  step("table", "collection.ensure", {
    project: about.project, name: "handbacks", fields: fields, anew: true, by_hand: false,
    views: { handbacks: { kind: "table" } },
  });
}

function due(step, about, one) {
  var card = step("card", "board.get", { id: one.card }, true);
  if (card.status !== about.column || Number((card.moved || [])[3]) !== one.moves) return;

  function tell(key, who) {
    return step(key, "inbox.tell", {
      to: [who], why: "handback", about: one.card,
      once: "handback " + one.card + " move " + one.moves + " " + key,
      says: one.card + " is still in " + about.column + " after " + one.after + ".",
    });
  }
  var owner = tell("owner", about.owner);
  var passed = owner.passed || [];
  var delivery = owner;
  if (passed.length) {
    delivery = tell("fallback", about.fallback);
    passed = passed.concat(delivery.passed || []);
  }
  var row = step("episode", "record.add", {
    project: about.project, collection: "handbacks",
    fields: { card: one.card, moves: one.moves, since: one.since, owner: about.owner,
      fallback: about.fallback, passed: passed, told: (delivery.told || [])[0] || "" },
  });
  step("saved", "keep", { in: "open", by: "card", what: {
    card: one.card, visit: one.visit, since: one.since, row: row.id,
  } });
}

function handle(step, view) {
  var about = view.about || {}, heard = view.heard;
  if (!heard || !heard.topic) return watch(step, about);
  var data = heard.data, by = view.by;
  var id = data.id || data.card || data.about;
  if (by === "review") {
    var thread = (data.thread || "").split(":");
    if (thread[0] !== "review") return;
    id = thread[1];
  }
  var open = (view.kept || {}).open || [];
  var one = open.filter(function (entry) { return entry.card === id; })[0];
  if (by === "moved" && data.to === about.column) {
    if (one || !data.moves) return;
    var episode = { card: id, visit: heard.seq, since: heard.ts, moves: data.moves, after: about.after };
    step("arm", "start", {
      blueprint: "std/later", as: timer(episode),
      with: { after: about.after, about: id, says: { visit: heard.seq } },
    });
    step("saved", "keep", { in: "open", by: "card", what: episode });
    return;
  }
  if (!one) return;
  if (by === "due") {
    if (!one.row && one.visit === data.says.visit) due(step, about, one);
    return;
  }
  if (by === "held" && data.coming !== one.moves) return;
  if (one.row) {
    step("end", "record.update", { id: one.row, fields: {
      ended: heard.ts, elapsed_ms: Math.max(0, heard.ts - one.since),
    } });
  } else {
    step("cancel", "stop", { instance: timer(one), missing_ok: true });
  }
  step("saved", "drop", { from: "open", by: "card", is: id });
}

// As in std/watch-workers, the last step changes what the next run sees.
var WAIT = {};
function next(view) {
  var done = {}, steps = [];
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  function step(key, action, args, optional) {
    steps.push({ key: key, do: action, with: args, must: !optional });
    var one = done[key];
    if (!one || one.status === "in hand" || (!optional && one.status !== "ended")) throw WAIT;
    return one.output || {};
  }
  try {
    if (!done.saved || done.saved.status !== "ended") handle(step, view);
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: steps };
    throw e;
  }
}
