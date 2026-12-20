// tracker/tickets: the cards of one project that are linked with a ticket
// of our tracker kept in step with it: its title, its body and whether it
// is closed. A link is a row of the project's table `links` that names a
// card, a ticket or both.
//
// It is the shape of the packages that ship and keep a tracker in step,
// cut to what every tracker has. What
// those do besides (labels that link, what is said on a ticket, whose
// changes are taken) is added from there, a handler at a time. Each
// handler's steps are decided one after another under names of their own
// (`open`, `keep`, ...), so that `down --at open --of tracker/tickets`
// stops where a case says, and what may not be done twice is looked for
// again: a ticket made for a card says which card it was made for, and is
// found by it.

var NAME = "tracker/tickets";

var meta = {
  name: NAME,
  version: "5",
  description: "Keeps the cards of a project that are linked with a ticket of the tracker in step with it: its title, its body and whether it is closed.",
  takes: [
    { name: "key", label: "Secret name", kind: "text", default: "", sentence: "A secret the factory keeps that our tracker's command acts as. Left empty, it acts as whoever runs the daemon." },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where to say what could not be done. Left empty, the channel called what the project is." },
    { name: "prefer", label: "Which side wins a conflict", choices: ["here", "there"], kind: "text", default: "here", sentence: "Which side is taken where a ticket changed on both since they last agreed: `here` or `there`." },
    { name: "takes_in", label: "Whose changes to accept", choices: ["everyone", "nobody"], kind: "text", default: "everyone", sentence: "Whose changes of a ticket's title or body are taken into its card: `everyone`, or `nobody`." },
    { name: "timer", label: "Check for changes every minute", kind: "flag", default: false, sentence: "Whether to ask the tracker once a minute what changed." },
  ],
  // The key the command acts as, named by a setting and handed to every step.
  env: { TRACKER_TOKEN: { secret: "${params.key}" } },
  hears: [
    // A row of `links` was added or changed by somebody.
    { name: "linked", on: "record.*", where: { project: "${instance.project}", collection: "links" }, turn: "${event.data.id}" },
    // A card's title or body was changed, by anything but this.
    { name: "reworded", on: "board.item.updated", where: { project: "${instance.project}" } },
    // A card came to the last column, or left it.
    { name: "moved", on: "board.item.moved", where: { project: "${instance.project}" } },
    // Whoever can reach this factory says a ticket changed.
    { name: "called", on: "tracker.called", outside: true },
    // As this starts, is applied again, or the daemon comes back, it looks once.
    { name: "first", on: "instance.active", scope: "own" },
    { name: "started", on: "system.started" },
    // Asked what changed.
    { name: "look", on: "tracker.look", where: { project: "${instance.project}" } },
    // A ticket may have changed.
    { name: "heard", on: "tracker.heard", where: { project: "${instance.project}" }, turn: "ticket-${event.data.ticket}" },
    // A link names a card and no ticket, a ticket and no card, or both.
    { name: "make", on: "tracker.out", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.link}" },
    { name: "bring", on: "tracker.in", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.link}" },
    { name: "keep", on: "tracker.due", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.link}" },
  ],
  does: [
    "channel.ensure", "channel.post", "board.list", "board.get", "board.add", "board.update", "board.move",
    "collection.ensure", "rows.read", "record.get", "record.update", "sides.cross", "tracker.account",
    "tracker.changed", "tracker.ticket", "tracker.find", "tracker.open", "tracker.edit", "tracker.close",
    "tracker.reopen",
  ],
  holds: ["extensions:tracker", "board", "records", "projects", "channels:write", "blueprints", "emit", "secrets"],
  ends: ["done"],
  cases: [
    {
      name: "applied to no project it fails, saying how it is applied",
      view: { about: { key: "", channel: "", prefer: "here", takes_in: "everyone", timer: false }, instance: {} },
      answer: { do: [{ key: "project", do: "fail", with: { message: "This keeps one project's cards in step with our tracker's tickets, so it is applied to a project: --project <project>." } }] },
    },
    {
      name: "a row of links that names a card has a ticket made for it",
      view: {
        by: "linked", instance: { project: "shop" },
        heard: { topic: "record.created", data: { id: "shop-links-1" } },
        done: [{ key: "link", do: "record.get", status: "ended", output: { data: { card: "shop-1" } } }],
      },
      answer: { do: [
        { key: "link", do: "record.get", with: { id: "shop-links-1" } },
        { key: "out", do: "emit", with: { topic: "tracker.out", project: "shop", link: "shop-links-1" }, must: true },
      ] },
    },
    {
      name: "a card this moved is not looked at again",
      view: { by: "moved", instance: { project: "shop" }, kept: { closed: "done" }, heard: { data: { id: "shop-1", to: "done", through: "tracker/tickets@3" } } },
      answer: { end: "done", said: {} },
    },
  ],
};

// ---- the steps, one after another under their names -----------------------

var WAIT = {};
var END = {};

function Run(view) {
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.done = done;
  this.decided = [];
  this.steps = {};
}

// `name` done as `does` with `given`, unless `how.when` is false: what it
// came to once it has (`ok`, `failed`, `out`, `error`). What may fail
// (`how.may`) is read as it came out; what may not, the run fails with,
// under the step's name.
Run.prototype.step = function (name, does, given, how) {
  how = how || {};
  if (how.when === false) return (this.steps[name] = { ok: false, failed: false, out: null, error: null });
  var decision = { key: name, do: does, with: given || {} };
  if (!how.may) decision.must = true;
  if (how.timeout) decision.timeout = how.timeout;
  this.decided.push(decision);
  var done = this.done[name];
  if (!done || done.status === "in hand") throw WAIT;
  var ended = done.status === "ended";
  return (this.steps[name] = {
    ok: ended, failed: !ended, out: ended ? done.output || {} : null, error: ended ? null : done.why || "",
  });
};

// `name` done as `does` for each of `items`, one after another, with what
// each item says said over `given`: one decision however many there are,
// its items recorded as they go. Nothing is decided for an empty list.
Run.prototype.each = function (name, does, given, items) {
  if (items.length === 0) return (this.steps[name] = { ok: false, failed: false, out: null, error: null });
  this.decided.push({ key: name, do: does, with: given || {}, each: items, must: true });
  var done = this.done[name];
  if (!done || done.status === "in hand") throw WAIT;
  return (this.steps[name] = { ok: true, failed: false, out: done.output || [], error: null });
};

// What a step gave, by the path of a field in it: nothing for a step that
// was passed over or failed.
Run.prototype.out = function (name, path) {
  var step = this.steps[name];
  return at(step ? step.out : null, path || "");
};
Run.prototype.ok = function (name) { return !!(this.steps[name] && this.steps[name].ok); };
Run.prototype.failed = function (name) { return !!(this.steps[name] && this.steps[name].failed); };
Run.prototype.error = function (name) { return this.steps[name] ? this.steps[name].error : null; };

Run.prototype.fail = function (name, message) {
  this.decided.push({ key: name, do: "fail", with: { message: message } });
  throw WAIT;
};

function at(value, path) {
  var parts = path === "" ? [] : path.split(".");
  for (var i = 0; i < parts.length; i++) {
    if (value === null || value === undefined) return null;
    value = value[parts[i]];
  }
  return value === undefined ? null : value;
}

// The first of them that is something.
function or() {
  for (var i = 0; i < arguments.length; i++) {
    if (arguments[i] !== null && arguments[i] !== undefined) return arguments[i];
  }
  return null;
}

// A value as a sentence says it.
function str(value) {
  if (value === null || value === undefined) return "";
  return typeof value === "string" ? value : JSON.stringify(value);
}

// Whether a list holds it.
function has(within, what) {
  return within !== null && within !== undefined && within.indexOf(what) >= 0;
}

// Whether this did it: a change it made is not looked at again.
function ours(through) {
  return through === NAME || (typeof through === "string" && through.indexOf(NAME + "@") === 0);
}

function next(view) {
  var run = new Run(view);
  var handler = view.by ? HANDLERS[view.by] : applied;
  try {
    if (handler) handler(run, view, view.about || {}, (view.heard || {}).data || {});
    return { end: "done", said: {} };
  } catch (e) {
    if (e === WAIT) return { do: run.decided };
    if (e === END) return { end: "done", said: {} };
    throw e;
  }
}

function project(view) {
  return (view.instance || {}).project;
}

function kept(view, name) {
  return or((view.kept || {})[name], "");
}

// ---- as it is applied ------------------------------------------------------

function applied(run, view, p) {
  var here = project(view);
  // It keeps one project's tickets.
  if (here === null || here === undefined) {
    run.fail("project", "This keeps one project's cards in step with our tracker's tickets, so it is applied to a project: --project <project>.");
  }
  // The channel it reports in is there, made now where it was not.
  run.step("reports", "channel.ensure", { name: p.channel, otherwise: here, project: here });
  run.step("said_in", "set", { channel: run.out("reports", "id") });
  // The tracker is reached and takes the key.
  run.step("account", "tracker.account", {}, { timeout: "1m" });
  // The project's board, whose first and last columns are where a card begins and ends.
  run.step("board", "board.list", {});
  run.step("ends", "set", { closed: run.out("board", "last"), reopened: run.out("board", "first") });
  // The tickets that are linked, a row each. Adding one makes a ticket
  // public, so it takes what running the command takes.
  run.step("links", "collection.ensure", {
    name: "links",
    takes: "extensions:tracker",
    fields: {
      card: { type: "record", of: "board" },
      ticket: { type: "text" },
      url: { type: "text" },
      // What the two last agreed on: what tells which side moved.
      agreed_title: { type: "text", quiet: true, hidden: true },
      agreed_body: { type: "text", quiet: true, hidden: true },
      agreed_closed: { type: "flag", quiet: true, hidden: true },
      // When the ticket had last changed as the two were brought together.
      seen: { type: "text", quiet: true, hidden: true },
      // `bringing`, while a card is being made for the ticket.
      state: { type: "text", quiet: true },
    },
  });
  // Asked on a timer.
  run.step("asks", "start", { blueprint: "tracker/tickets-timer", as: "timer", with: { key: p.key } }, { when: p.timer === true });
  run.step("asks_not", "stop", { instance: "timer", missing_ok: true }, { when: p.timer !== true });
}

// ---- what it hears ---------------------------------------------------------

var HANDLERS = {};

HANDLERS.linked = function (run, view, p, data) {
  var topic = (view.heard || {}).topic;
  if (!(has(["record.created", "record.updated"], topic) && data.through == null)) throw END;
  run.step("link", "record.get", { id: data.id }, { may: true });
  var card = or(run.out("link", "data.card"), ""), ticket = or(run.out("link", "data.ticket"), "");
  var linked = run.ok("link");
  var to = { project: project(view), link: data.id };
  // It names a card and no ticket: one is made.
  run.step("out", "emit", merged({ topic: "tracker.out" }, to), { when: linked && card !== "" && ticket === "" });
  // It names a ticket and no card: one is made.
  run.step("in", "emit", merged({ topic: "tracker.in" }, to), { when: linked && card === "" && ticket !== "" });
  // It names both: they are brought together.
  run.step("both", "emit", merged({ topic: "tracker.due" }, to), { when: linked && card !== "" && ticket !== "" });
};

function merged(one, two) {
  var all = {};
  [one, two].forEach(function (each) { for (var key in each) all[key] = each[key]; });
  return all;
}

// Each link a card has that names a ticket too is brought together.
function due(run, view, card) {
  run.step("link", "rows.read", { collection: "links", saying: { card: card, ticket: { said: true } } });
  run.each("due", "emit", { topic: "tracker.due", project: project(view) }, links(run.out("link", "those")));
}

// Each link, as what is said over what each of a list says.
function links(those) {
  return (those || []).map(function (link) { return { link: link }; });
}

HANDLERS.reworded = function (run, view, p, data) {
  if (!(data.reworded && !ours(data.through))) throw END;
  due(run, view, data.id);
};

HANDLERS.moved = function (run, view, p, data) {
  var closed = kept(view, "closed");
  if (!(data.to === closed || data.from === closed)) throw END;
  // What this moved is not looked at again.
  if (ours(data.through)) throw END;
  due(run, view, data.id);
};

// Whoever can reach this factory says a ticket changed: only which ticket
// is taken, and it is read as it is.
HANDLERS.called = function (run, view, p, data) {
  run.step("heard", "emit", { topic: "tracker.heard", project: project(view), ticket: data.ticket });
};

HANDLERS.first = function (run, view) {
  if (((view.heard || {}).source || {}).instance !== (view.instance || {}).id) throw END;
  run.step("look", "emit", { topic: "tracker.look", project: project(view) });
};

HANDLERS.started = function (run, view) {
  run.step("look", "emit", { topic: "tracker.look", project: project(view) });
};

HANDLERS.look = function (run, view) {
  run.step("changed", "tracker.changed", {}, { timeout: "2m" });
  run.each("heard", "emit", { topic: "tracker.heard", project: project(view) }, (run.out("changed", "tickets") || []).map(function (ticket) {
    return { ticket: ticket.id, stamp: ticket.stamp };
  }));
};

// A ticket may have changed: its link, unless it has seen it as it now is.
HANDLERS.heard = function (run, view, p, data) {
  run.step("news", "rows.read", {
    collection: "links", saying: { ticket: data.ticket, card: { said: true }, seen: { not: or(data.stamp, "") } },
  });
  run.each("due", "emit", { topic: "tracker.due", project: project(view) }, links(run.out("news", "those")));
};

// A link names a card and no ticket: one is made for it, unless one made
// for it is there already, by a run the daemon stopped in.
HANDLERS.make = function (run, view, p, data) {
  run.step("link", "record.get", { id: data.link }, { may: true });
  if (run.failed("link") || or(run.out("link", "data.ticket"), "") !== "") throw END;
  var card = run.out("link", "data.card");
  run.step("card", "board.get", { id: card });
  var open = { card: card, title: run.out("card", "title"), body: run.out("card", "body") };
  run.step("found", "tracker.find", { card: card }, { may: true });
  run.step("open", "tracker.open", open, { may: true, when: run.ok("found") && !run.out("found", "found") });
  // Making it failed, or the daemon stopped in that step, which is not
  // done twice whether or not the ticket was made. It is looked for.
  run.step("there", "tracker.find", { card: card }, { may: true, when: run.failed("open") });
  run.step("again", "tracker.open", open, {
    may: true, when: run.failed("open") && run.ok("there") && !run.out("there", "found"),
  });
  var made = ["again", "open", "there", "found"];
  var ticket = or.apply(null, made.map(function (one) { return run.out(one, "ticket"); }));
  var url = or.apply(null, made.map(function (one) { return run.out(one, "url"); }));
  // The link says which ticket it is, and what the two agree on.
  run.step("keep", "record.update", {
    id: data.link,
    fields: { ticket: ticket, url: url, agreed_title: run.out("card", "title"), agreed_body: run.out("card", "body"), agreed_closed: false },
  }, { when: or(ticket, "") !== "" });
  run.step("due", "emit", { topic: "tracker.due", project: project(view), link: data.link }, { when: run.ok("keep") });
  // Said only where no ticket is there for it in the end.
  run.step("trouble", "channel.post", {
    channel: kept(view, "channel"),
    body: str(card) + ": no ticket was made for it: " + str(or(run.error("found"), run.error("again"), run.error("there"), run.error("open"))),
  }, { may: true, when: !run.ok("keep") });
};

// A link names a ticket and no card: one is made for it. Adding a card is
// the same done twice, so a daemon stopped as it is added finds it when
// the step is done again. It is written as being made first all the
// same: a run cut short another way leaves the link saying so, for a
// person, and adds no second card.
HANDLERS.bring = function (run, view, p, data) {
  run.step("link", "record.get", { id: data.link }, { may: true });
  if (run.failed("link") || or(run.out("link", "data.card"), "") !== "") throw END;
  if (run.out("link", "data.state") === "bringing") throw END;
  run.step("ticket", "tracker.ticket", { ticket: run.out("link", "data.ticket") });
  run.step("bringing", "record.update", { id: data.link, fields: { state: "bringing" } });
  var closed = run.out("ticket", "closed");
  var card = { title: run.out("ticket", "title"), body: run.out("ticket", "body") };
  run.step("open", "board.add", merged(card, { status: kept(view, "reopened") }), { when: !closed });
  run.step("shut", "board.add", merged(card, { status: kept(view, "closed") }), { when: !!closed });
  run.step("keep", "record.update", {
    id: data.link,
    fields: {
      card: or(run.out("open", "id"), run.out("shut", "id")), url: run.out("ticket", "url"), state: "",
      agreed_title: card.title, agreed_body: card.body, agreed_closed: closed,
    },
  });
};

// A linked ticket is brought together: what moved on either side since the
// two last agreed crosses.
HANDLERS.keep = function (run, view, p, data) {
  run.step("link", "record.get", { id: data.link }, { may: true });
  if (run.failed("link")) throw END;
  var link = run.out("link", "data") || {};
  if (or(link.card, "") === "" || or(link.ticket, "") === "") throw END;
  run.step("card", "board.get", { id: link.card }, { may: true });
  // A card that was taken off the board is not put back.
  if (run.failed("card")) throw END;
  run.step("there", "tracker.ticket", { ticket: link.ticket });
  var here = run.steps.card.out, there = run.steps.there.out;
  // Which of the title and the body moved, on which side, and whether what moved there is taken.
  var words = run.step("words", "sides.cross", {
    here: { title: here.title, body: here.body },
    there: { title: there.title, body: there.body },
    last: { title: or(link.agreed_title), body: or(link.agreed_body) },
    prefer: p.prefer,
    takes: p.takes_in,
  }).out;
  run.step("edit", "tracker.edit", {
    ticket: link.ticket, sends: words.sends, title: or(at(words, "goes.title"), ""), body: or(at(words, "goes.body"), ""),
  }, { when: has(["out", "both"], words.came) });
  run.step("take_title", "board.update", { id: link.card, title: at(words, "comes.title") }, { when: has(words.takes, "title") });
  run.step("take_body", "board.update", { id: link.card, body: or(at(words, "comes.body"), "") }, { when: has(words.takes, "body") });
  // Whether it is closed, the same way. A card is closed by being in the board's last column.
  var shut = run.step("shut", "sides.cross", {
    here: { closed: here.status === kept(view, "closed") },
    there: { closed: there.closed },
    last: { closed: or(link.agreed_closed) },
    prefer: p.prefer,
  }).out;
  var ticket = { ticket: link.ticket };
  run.step("close", "tracker.close", ticket, { when: at(shut, "goes.closed") === true });
  run.step("reopen", "tracker.reopen", ticket, { when: at(shut, "goes.closed") === false });
  run.step("closed", "board.move", { id: link.card, to: kept(view, "closed"), note: "its ticket was closed" }, { when: at(shut, "comes.closed") === true });
  run.step("reopened", "board.move", { id: link.card, to: kept(view, "reopened"), note: "its ticket was opened again" }, { when: at(shut, "comes.closed") === false });
  run.step("agreed", "record.update", {
    id: data.link,
    fields: {
      agreed_title: at(words, "agreed.title"), agreed_body: or(at(words, "agreed.body"), ""),
      agreed_closed: at(shut, "agreed.closed"), seen: there.stamp,
    },
  });
};
