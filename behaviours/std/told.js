// std/told: what waits for a person in a project is told to somebody, a
// line in their inbox (`inbox.tell`) from the factory's bot. A fleet
// attaches it (`uses`), and it tells of eight things: something `asked` in
// place of going on (a card's agent, or whoever plans a feature); a card
// `left` for a person; a card's agent `blocked`; a card that waits for a
// person to `review` it; one `held` for somebody to press what its column
// offers; a `plan` that waits to be accepted; something of the fleet that
// `failed`; and a command that runs `slow`.
//
// Whom is the project's table `tells`, beside its board: a row is somebody
// (`whom`: `applier`, whoever applied the fleet; what somebody is called
// after `@`; or an actor) and which of the eight they are told of (`of`;
// all, where a row says none). It starts with one row, `applier`, once.
// Whom a thing is told to and the sentence that says it are asked
// (`tells.whom`); nothing is worked out here. A question asked on a card is
// said on the card by whoever asked, naming whom it is put to, which is
// what tells them (`record.ask`).
//
// Whoever applied the fleet may be somebody who may put nothing in an
// inbox: then this says so once where the fleet reports, and stops.
//
// What the blueprint of the same name did (`blueprints/std/told.bp`,
// version 5), as a blueprint: each of the text's handlers is one of what it
// hears, under the same name, and its steps are decided one after another
// under the steps' names.

var meta = {
  name: "std/told",
  version: 8,
  description: "Tells somebody in their inbox of what waits for a person in a project: a question, a card to review, a plan to accept.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project whose fleet this is attached to." },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where the fleet reports; the project's own name, if empty." },
    {
      name: "whom", label: "Who to notify", kind: "list", default: [{ title: "applier", whom: "applier" }],
      sentence: "Who is told when it is first made: the rows the project's `tells` starts with. After that the table says, and this is not read again.",
    },
  ],
  one_at_a_time: true,
  hears: [
    { name: "asked", on: "card.asked", where: { project: "${params.project}" } },
    { name: "wondered", on: "feature.asked", where: { project: "${params.project}" } },
    { name: "left", on: "card.left", where: { project: "${params.project}" } },
    { name: "waited", on: "card.waits", where: { project: "${params.project}" } },
    { name: "held", on: "board.item.held", where: { project: "${params.project}" } },
    { name: "planned", on: "feature.planned", where: { project: "${params.project}" } },
    { name: "drafted", on: "card.planned", where: { project: "${params.project}" } },
    { name: "slow", on: "card.slow", where: { project: "${params.project}" } },
    // What fails in the fleet, as the fleet itself hears it: an instance
    // nobody called, one something other than the fleet called and let
    // fail, and a handler's run.
    { name: "trouble", on: "instance.failed", scope: "target" },
    { name: "let_be", on: "instance.failed", scope: "target" },
    { name: "slipped", on: "run.failed", scope: "target" },
  ],
  does: ["collection.ensure", "rows.start", "rows.read", "channel.ensure", "channel.post", "tells.whom", "record.ask", "inbox.tell"],
  holds: ["inbox", "board", "records", "projects", "channels"],
  ends: ["on"],
  cases: [
    {
      name: "a card left is told to whom the rows say",
      view: {
        about: { project: "shop", channel: "" }, by: "left",
        heard: { topic: "card.left", data: { card: "shop-1", project: "shop" } },
        done: [
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "whom", do: "tells.whom", status: "ended", output: { tells: true, to: ["applier"], says: "shop-1 is left.", why: "left", about: "shop-1" } },
        ],
      },
      answer: { do: [
        { key: "rows", do: "rows.read", with: { project: "shop", collection: "tells" }, must: true },
        { key: "whom", do: "tells.whom", with: { rows: [], of: "left", said: { card: "shop-1", project: "shop" }, project: "shop" }, must: true },
        { key: "tell", do: "inbox.tell", with: { to: ["applier"], says: "shop-1 is left.", why: "left", about: "shop-1" }, must: true },
      ] },
    },
    {
      name: "a card's plan that does not wait is passed by",
      view: { about: { project: "shop" }, by: "drafted", heard: { topic: "card.planned", data: { card: "shop-1", waits: false } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "what failed below an instance the fleet called and did not let be is passed by",
      view: {
        about: { project: "shop" }, instance: { id: "in_2", target: "in_1" }, by: "let_be",
        heard: { topic: "instance.failed", data: { called_by: "in_1", let_be: true } }, done: [],
      },
      answer: { end: "on" },
    },
  ],
};

var WAIT = {};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has settled.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.list = view.done || [];
  this.decided = [];
}
// Whether the step `key` is decided where a text's `when` asked whether it
// was to be done, as what is kept stood then: as it was, where the run has
// gone past it, and as `holds` says where this is as far as it has come.
// What is kept is as it is now, and a step before may have changed it.
Steps.prototype.when = function (key, holds) {
  var at = this.decided.length;
  return at < this.list.length ? this.list[at].key === key : !!holds;
};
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

// What a failed step's sentence says it failed of, under the steps it came
// up through.
function reason(error) {
  var rest = error || "";
  for (;;) {
    var at = rest.indexOf("` failed: ");
    if (rest.indexOf("step `") !== 0 || at < 0) return rest;
    rest = rest.slice(at + "` failed: ".length);
  }
}

var FIELDS = {
  title: { type: "text", required: true },
  // Somebody: `applier`, whoever applied the fleet; what somebody with an
  // account, or an agent, is called after `@`; or an actor. They are told
  // as whoever applied the fleet, so saying whom takes what telling takes.
  whom: { type: "text", takes: "inbox:write" },
  // Which things: `asked`, `left`, `blocked`, `review`, `held`, `plan`,
  // `failed`, `slow`. All of them, where it says none.
  of: { type: "list" },
};

var HISTORY = {
  "record.created": "{actor} added it",
  "record.updated": "{actor} changed its {changed}",
  "record.removed": "{actor} took it away",
};

// The table, and what it starts with, once: a table somebody emptied stays
// empty. Whoever applied the fleet says whom as themselves, and one who may
// tell nobody cannot: that is said once where the fleet reports, and this
// stops.
function made(s, view, about) {
  var tells = s.need("tells", "collection.ensure", {
    name: "tells", project: about.project, beside: "board", fields: FIELDS,
    views: { tells: { kind: "table" } }, history: HISTORY,
  });
  var first = null;
  if (s.when("first", !(view.kept || {}).seeded && tells.records == 0)) {
    first = s.may("first", "rows.start", { project: about.project, collection: "tells", rows: about.whom });
  }
  var failed = first !== null && first.status === "failed";
  if (!failed) {
    s.need("kept", "set", { seeded: true });
    return;
  }
  var reports = s.need("reports", "channel.ensure", { name: about.channel, otherwise: about.project, project: about.project });
  s.may("untold", "channel.post", {
    channel: reports.id,
    body: "Nobody is told of what waits for a person in " + about.project + ": " + reason(first.why) +
      ". Whoever applied the fleet may put nothing in an inbox. Apply the fleet again as somebody who may, saying `--force`, and they are told; or give the key `inbox` and apply it again.",
    detail: or(first.why, null),
  });
  s.need("gone", "stop", {});
}

// What a handler's `when` said, before anything is decided: whether what
// was heard is for it.
function heeds(view, data) {
  var called = or(data.called_by, "");
  switch (view.by) {
    case "drafted": return truthy(or(data.waits, false));
    case "trouble": return called === "";
    case "let_be": return called !== "" && truthy(or(data.let_be, false)) && called !== (view.instance || {}).target;
    case "slipped": return data.flow !== "main";
    default: return true;
  }
}

// Which of the eight each handler tells of; `waited` tells of what the
// card waits for (`review`).
var OF = {
  wondered: "asked", left: "left", held: "held", planned: "plan", drafted: "plan", slow: "slow",
  trouble: "failed", let_be: "failed", slipped: "failed",
};

function told(s, view, about, heard) {
  var data = heard.data || {};
  var rows = s.need("rows", "rows.read", { project: about.project, collection: "tells" });
  var asked = { rows: rows.rows, of: view.by === "asked" ? "asked" : view.by === "waited" ? data.kind : OF[view.by], said: data };
  if (view.by === "trouble" || view.by === "let_be" || view.by === "slipped") asked.from = or((heard.source || {}).instance, null);
  asked.project = about.project;
  var whom = s.need("whom", "tells.whom", asked);
  if (view.by === "asked") {
    // The question is said on the card by whoever asked it, naming whom it
    // is put to, and first the card's lead where its stage names one
    // (`naming`), which asks it there; asked of nobody, it says so, and
    // where the fleet reports.
    var put = s.need("put", "record.ask", {
      id: or(whom.about, null), says: or(whom.asks, null), to: or(whom.to, null), asker: or(data.asker, ""),
      otherwise: or(whom.unasked, null), once: "asked " + heard.seq, naming: or(data.naming, []),
    });
    if (truthy(put.nobody)) {
      var reports = s.need("reports", "channel.ensure", { name: about.channel, otherwise: about.project, project: about.project });
      s.may("untold", "channel.post", { channel: reports.id, body: or(whom.untold, null) });
    }
    return;
  }
  if (!truthy(whom.tells)) return;
  var tell = { to: or(whom.to, null), says: or(whom.says, null), why: or(whom.why, null), about: or(whom.about, null) };
  if (view.by === "slow") tell.once = or(whom.once, null);
  // Whose words it hands on, kept with the line whoever has the card since; a run begun before it was said
  // tells as it did.
  if (truthy(whom.agent)) tell.agent = whom.agent;
  // What failed is told and let be: the fleet has said it already.
  if (OF[view.by] === "failed") s.may("tell", "inbox.tell", tell);
  else s.need("tell", "inbox.tell", tell);
}

// `null`, `false`, `0`, `""`, `[]` and `{}` are false, as a text's `when` has them.
function truthy(value) {
  if (Array.isArray(value)) return value.length > 0;
  if (value !== null && typeof value === "object") return Object.keys(value).length > 0;
  return !!value;
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var heard = view.heard || {};
  try {
    if (!heard.topic) made(s, view, about);
    // What its `when` said, as the run began.
    else if (s.list.length === 0 && !heeds(view, heard.data || {})) return { end: "on" };
    else told(s, view, about, heard);
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
