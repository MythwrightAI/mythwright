// github/issues: the cards of one project that are linked with an issue on
// GitHub kept in step with it, a ticket at a time.
//
// What the blueprint of the same name did (version 2, in the manifest), as
// a blueprint, its handlers and their steps under the text's names.
//
// Nothing crosses unless it is linked. A link is a row of the project's
// table `links`, which names a card, an issue, or both: a row that names a
// card has an issue made for it; one that names an issue's number has a
// card made for it; one that names both ties two tickets that were there
// already. Whoever adds a row has made a ticket public, so adding one
// takes what running the program takes (`extensions:github`). A card is
// linked for somebody who labels it, and an issue for whoever labels it
// there, only where this was told a label for that (`out_label`,
// `in_label`).
//
// Of a linked ticket the title, the body, and whether it is open or closed
// are kept the same on both sides. Which side moved is told by what the
// two last agreed on, which the link keeps (`sides.cross`), so what was
// sent never comes back as a change. What is said on the issue is said on
// the card, once each, and never as public. What is said on the card stays
// here unless whoever said it marked it public and holds what linking
// takes; then it is said on the issue, once.
//
// Whoever can write an issue is nobody the factory knows, and a card's
// words are what an agent works from. So whose changes of an issue's title
// and body are taken, and whose words there may answer what an agent
// asked, is said once (`takes_in`): everyone's; only those of somebody
// GitHub says has standing in the repository, which it is unless said, a
// change by anybody else being held in the link until somebody here says
// which stands; or nobody's. What that comes to for a ticket is
// `sides.cross`'s to say, handed whether the issue as it stands is
// trusted, which the package's own action works out from what GitHub says
// of who wrote it.
//
// What changed on GitHub is heard as it happens where GitHub can reach
// this factory: a caller says `issues.called` (the package's page says how
// one is described). Where it cannot, apply this with `timer`, and it asks
// once a minute (`github/issues-timer`). Either way an issue is read as it
// is at that moment, and nothing a call says of it is taken.
//
// Nothing here removes anything, on the board or on GitHub; a link that is
// taken away stops its ticket being kept in step, and leaves both as they
// are. What it does is said in a channel of the project, which it makes
// sure of as it is applied. Nothing it does rests on that being said: a
// line that cannot be posted is let be, and what follows goes on.

var NAME = "github/issues";

var meta = {
  name: NAME,
  version: "7",
  description: "Keeps the cards of a project that are linked with an issue on GitHub in step with it.",
  takes: [
    { name: "key", label: "Secret name", kind: "text", default: "", sentence: "A secret the factory keeps that the program acts as at GitHub: a token of a bot's account or an application's, with leave to read and write this repository's issues and nothing else. Left empty, the program acts as whoever is signed in to it on this device." },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where to say that a ticket was linked, or that something could not be done. Left empty, the channel called what the project is." },
    { name: "out_label", label: "Outgoing label", kind: "text", default: "", sentence: "A label that links a card: a card given it has an issue made for it, where whoever labelled it holds `extensions:github`. Left empty, a card is linked only by a row of `links`." },
    { name: "in_label", label: "Incoming label", kind: "text", default: "", sentence: "A label on GitHub that links an issue: an issue that has it has a card made for it. Left empty, an issue is linked only by a row of `links`." },
    { name: "closed", label: "Column when closed", kind: "text", default: "", sentence: "The column a card is put in when its issue is closed, and whose cards have their issue closed. Left empty, the board's last." },
    { name: "reopened", label: "Column when reopened", kind: "text", default: "", sentence: "The column a card is put in when its issue is opened again, or made for an issue that is open. Left empty, the board's first." },
    { name: "prefer", label: "Which side wins a conflict", choices: ["here", "there"], kind: "text", default: "here", sentence: "Which side is taken where a ticket changed on both since they last agreed: `here` or `there`." },
    { name: "takes_in", label: "Whose changes to accept", choices: ["everyone", "trusted", "nobody"], kind: "text", default: "trusted", sentence: "Whose changes of an issue's title or body on GitHub are taken into its card once the two are linked, and whose words there may answer what an agent asked on the card: `everyone`, anybody who can write there; `trusted`, only somebody GitHub says has standing in the repository (its owner, a member of its organisation, a collaborator), a change by anybody else being held until somebody here says which stands; or `nobody`, so that the card's words are changed only here." },
    { name: "timer", label: "Check for changes every minute", kind: "flag", default: false, sentence: "Whether to ask GitHub once a minute what changed, for a factory GitHub cannot reach." },
  ],
  // Handed a key, the program goes by it; with none named it is not set.
  env: { GH_TOKEN: { secret: "${params.key}" } },
  hears: [
    { name: "linked", on: "record.*", where: { project: "${instance.project}", collection: "links" }, turn: "${event.data.id}" },
    { name: "reworded", on: "board.item.updated", where: { project: "${instance.project}" } },
    { name: "moved", on: "board.item.moved", where: { project: "${instance.project}" } },
    { name: "added", on: "board.item.created", where: { project: "${instance.project}" } },
    { name: "relabelled", on: "board.item.updated", where: { project: "${instance.project}" } },
    { name: "labelled", on: "ticket.labelled", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.card}" },
    { name: "said", on: "record.commented", where: { project: "${instance.project}", collection: "board" } },
    { name: "called", on: "issues.called", outside: true },
    { name: "first", on: "instance.active", scope: "own" },
    { name: "started", on: "system.started" },
    { name: "look", on: "issues.look", where: { project: "${instance.project}" } },
    { name: "heard", on: "issues.heard", where: { project: "${instance.project}" }, turn: "issue-${event.data.number}" },
    { name: "make", on: "ticket.out", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.link}" },
    { name: "bring", on: "ticket.in", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.link}" },
    { name: "keep", on: "ticket.due", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.link}" },
    { name: "answered", on: "ticket.answered", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.card}" },
    { name: "say", on: "ticket.said", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.link}" },
  ],
  does: [
    "channel.ensure", "channel.post", "board.list", "board.get", "board.add", "board.update", "board.move",
    "board.said", "collection.ensure", "rows.read", "record.get", "record.add", "record.update", "record.comment",
    "actor.holds", "sides.cross", "sides.owed", "github.account", "github.repository", "github.changed",
    "github.issue", "github.issue-find", "github.issue-open", "github.issue-edit", "github.issue-close",
    "github.issue-reopen", "github.said-find", "github.say",
  ],
  holds: ["extensions:github", "board", "records", "projects", "channels:write", "blueprints", "emit", "secrets"],
  ends: ["done"],
  cases: [
    {
      name: "a call about another repository is passed over",
      view: { by: "called", instance: { project: "shop" }, kept: { repository: "acme/shop" }, heard: { data: { repository: { full_name: "acme/other" }, issue: { number: 1 } } } },
      answer: { end: "done", said: {} },
    },
    {
      name: "an issue made for a card is looked for again by its mark",
      view: {
        by: "make", instance: { project: "shop" }, heard: { data: { link: "shop-links-1" } },
        done: [
          { key: "link", do: "record.get", status: "ended", output: { data: { card: "shop-1" } } },
          { key: "card", do: "board.get", status: "ended", output: { title: "Add a cart", body: "" } },
          { key: "found", do: "github.issue-find", status: "ended", output: { found: false } },
          { key: "open", do: "github.issue-open", status: "ended", output: {} },
        ],
      },
      answer: { do: [
        { key: "link", do: "record.get", with: { id: "shop-links-1" } },
        { key: "card", do: "board.get", with: { id: "shop-1" }, must: true },
        { key: "found", do: "github.issue-find", with: { card: "shop-1" }, timeout: "2m" },
        { key: "open", do: "github.issue-open", with: { card: "shop-1", title: "Add a cart", body: "" }, timeout: "2m" },
        { key: "there", do: "github.issue-find", with: { card: "shop-1" }, timeout: "2m" },
      ] },
    },
  ],
};

// ---- the steps, one after another under the text's names -----------------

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
// came to once it has (`ok`, `failed`, `out`, `error`, as the text's
// `steps.<name>`). What the text lets fail (`how.may`) is read as it came
// out; what it does not, the run fails with, under the step's name.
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
// each item says said over `given`; or, where `does` is `each`, each item
// the decisions of an `Item`, done one after another for that item. One
// decision however many there are, as the text's step over a list was,
// its items recorded as they go, so a list of thousands is one: what it
// came to once all are done, as `step` says it, `out` what each gave.
// Nothing is decided for an empty list.
Run.prototype.each = function (name, does, given, items, how) {
  how = how || {};
  if (how.when === false || items.length === 0) return (this.steps[name] = { ok: false, failed: false, out: null, error: null });
  var decision = { key: name, do: does, each: items };
  if (does !== "each") decision.with = given || {};
  if (!how.may) decision.must = true;
  this.decided.push(decision);
  var done = this.done[name];
  if (!done || done.status === "in hand") throw WAIT;
  var ended = done.status === "ended";
  return (this.steps[name] = {
    ok: ended, failed: !ended, out: ended ? done.output || [] : null, error: ended ? null : done.why || "",
  });
};

// The decisions done for one item of a list (`Run.each` with `each`), each
// as `Run.step` decides one, under the name the text's task gave it.
function Item() { this.parts = []; }
Item.prototype.step = function (name, does, given, how) {
  how = how || {};
  if (how.when === false) return;
  var part = { key: name, do: does, with: given || {} };
  if (!how.may) part.must = true;
  if (how.timeout) part.timeout = how.timeout;
  this.parts.push(part);
};

// What a step gave, by the path of a field in it: nothing for a step that
// was passed over or failed, as the text's `steps.<name>.out.<path>`.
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

// The first of them that is something, as a text's `??`.
function or() {
  for (var i = 0; i < arguments.length; i++) {
    if (arguments[i] !== null && arguments[i] !== undefined) return arguments[i];
  }
  return null;
}

// A value as a text written with it says it.
function str(value) {
  if (value === null || value === undefined) return "";
  return typeof value === "string" ? value : JSON.stringify(value);
}

// Whether a list holds it, or a text has it in it, as a text's `in`.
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
  // It keeps one project's tickets, and the program is run in that project's folder.
  if (here === null || here === undefined) {
    run.fail("project", "This keeps one project's cards in step with its issues, so it is applied to a project: --project <project>.");
  }
  if (["here", "there"].indexOf(p.prefer) < 0) {
    run.fail("sided", "`prefer` is which side is taken where a ticket changed on both, `here` or `there`; it is `" + str(p.prefer) + "`.");
  }
  if (["everyone", "trusted", "nobody"].indexOf(p.takes_in) < 0) {
    run.fail("taken", "`takes_in` is whose changes of an issue on GitHub are taken into its card, `everyone`, `trusted` or `nobody`; it is `" + str(p.takes_in) + "`.");
  }
  // The channel it reports in is there, made now where it was not: the one
  // named, or the one called what the project is, which a project that has
  // no fleet has not got.
  run.step("reports", "channel.ensure", { name: p.channel, otherwise: here, project: here });
  run.step("said_in", "set", { channel: run.out("reports", "id") });
  // The program is installed and signed in: said now, and not when the first ticket is linked.
  run.step("account", "github.account", {}, { timeout: "1m" });
  // Which repository the project's folder is of. A call about another is passed over.
  run.step("where", "github.repository", {}, { timeout: "1m" });
  run.step("whose", "set", { repository: run.out("where", "name") });
  // The board, whose first and last columns are where a card begins and ends unless another is said.
  run.step("board", "board.list", {});
  run.step("ends", "set", { closed: p.closed }, { when: p.closed !== "" });
  run.step("ends_last", "set", { closed: run.out("board", "last") }, { when: p.closed === "" });
  run.step("begins", "set", { reopened: p.reopened }, { when: p.reopened !== "" });
  run.step("begins_first", "set", { reopened: run.out("board", "first") }, { when: p.reopened === "" });
  // The tickets that are linked, a row each. Adding one makes a ticket
  // public, so it takes what running the program takes.
  run.step("links", "collection.ensure", {
    name: "links",
    takes: "extensions:github",
    fields: {
      // The card, the issue's number, or both.
      card: { type: "record", of: "board" },
      issue: { type: "number" },
      url: { type: "text" },
      // What the two last agreed on: what tells which side moved.
      agreed_title: { type: "text", quiet: true, hidden: true },
      agreed_body: { type: "text", quiet: true, hidden: true },
      agreed_closed: { type: "flag", quiet: true, hidden: true },
      // What was said there and has been said here, and what was said here
      // and has been said there, by its name there.
      came: { type: "list", quiet: true, hidden: true },
      sent: { type: "list", quiet: true, hidden: true },
      // When the issue had last changed as the two were brought together, as GitHub says it.
      seen: { type: "text", quiet: true, hidden: true },
      // `bringing`, while a card is being made for the issue.
      state: { type: "text", quiet: true },
      // A change of the issue's title or body by somebody GitHub does not
      // say has standing there is not taken: it waits, and meanwhile
      // neither side's title and body are written over the other's.
      // Somebody here says which stands: `take`, what is on GitHub; or
      // `keep`, what is on the card.
      held: { type: "choice", of: ["waiting", "take", "keep"] },
      held_by: { type: "text", quiet: true },
    },
  });
  // Asked on a timer, for a factory GitHub cannot reach.
  run.step("asks", "start", { blueprint: "github/issues-timer", as: "timer", with: { key: p.key } }, { when: p.timer === true });
  run.step("asks_not", "stop", { instance: "timer", missing_ok: true }, { when: p.timer !== true });
}

// ---- what it hears ---------------------------------------------------------

var HANDLERS = {};

HANDLERS.linked = function (run, view, p, data) {
  var topic = (view.heard || {}).topic;
  if (!(has(["record.created", "record.updated"], topic) && data.through == null)) throw END;
  run.step("link", "record.get", { id: data.id }, { may: true });
  var card = or(run.out("link", "data.card"), ""), issue = or(run.out("link", "data.issue"), 0);
  var linked = run.ok("link");
  var to = { project: project(view), link: data.id };
  // It names a card and no issue: one is made.
  run.step("out", "emit", merged({ topic: "ticket.out" }, to), { when: linked && card !== "" && issue === 0 });
  // It names an issue and no card: one is made.
  run.step("in", "emit", merged({ topic: "ticket.in" }, to), { when: linked && card === "" && issue > 0 });
  // It names both: they are brought together.
  run.step("both", "emit", merged({ topic: "ticket.due" }, to), { when: linked && card !== "" && issue > 0 });
};

function merged(one, two) {
  var all = {};
  [one, two].forEach(function (each) { for (var key in each) all[key] = each[key]; });
  return all;
}

// Each link a card has that names an issue too is brought together.
function due(run, view, card) {
  run.step("link", "rows.read", { collection: "links", saying: { card: card, issue: { said: true } } });
  run.each("due", "emit", { topic: "ticket.due", project: project(view) }, links(run.out("link", "those")));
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

function labelled(run, view, p, data) {
  run.step("labelled", "emit", {
    topic: "ticket.labelled", project: project(view), card: data.id, actor: ((view.heard || {}).source || {}).actor,
  });
}

HANDLERS.added = function (run, view, p, data) {
  if (!(p.out_label !== "" && !ours(data.through))) throw END;
  labelled(run, view, p, data);
};

HANDLERS.relabelled = function (run, view, p, data) {
  if (!(p.out_label !== "" && has(data.changed, "labels") && !ours(data.through))) throw END;
  labelled(run, view, p, data);
};

// A card that may have the label that links. Linked here, it is linked as
// whoever applied this, for whoever labelled it: so they are asked for
// what linking takes.
HANDLERS.labelled = function (run, view, p, data) {
  run.step("card", "board.get", { id: data.card }, { may: true });
  run.step("link", "rows.read", { collection: "links", saying: { card: data.card } });
  var unlinked = or(run.out("link", "those"), [])[0] == null;
  // Whether whoever labelled it holds what making a ticket public takes, now.
  run.step("may", "actor.holds", { actor: data.actor, scope: "extensions:github" }, {
    may: true, when: run.ok("card") && has(run.out("card", "labels"), p.out_label) && unlinked,
  });
  run.step("add", "record.add", { collection: "links", fields: { card: data.card } }, { when: run.out("may", "holds") === true });
  run.step("out", "emit", { topic: "ticket.out", project: project(view), link: run.out("add", "id") }, { when: run.ok("add") });
  // Labelled by somebody who may not make a ticket public, it stays here, and that is said.
  run.step("left", "channel.post", {
    channel: kept(view, "channel"),
    body: data.card + " has the label " + p.out_label + ", and was not linked with an issue on GitHub: whoever labelled it does not hold `extensions:github`, which making a ticket public takes. Somebody who does can link it with a row of the project's `links`.",
  }, { may: true, when: run.out("may", "holds") === false });
};

// Something was said on a card and marked public, by somebody and not by a blueprint.
HANDLERS.said = function (run, view, p, data) {
  if (!(data.public === true && data.through == null)) throw END;
  var heard = view.heard || {};
  run.step("link", "rows.read", { collection: "links", saying: { card: data.id, issue: { said: true } } });
  run.each("say", "emit", {
    topic: "ticket.said", project: project(view), card: data.id, body: data.body, mark: heard.seq,
    actor: (heard.source || {}).actor,
  }, links(run.out("link", "those")));
};

// GitHub said something happened to an issue of this repository. Of what
// it says only which issue is taken: the issue is read as it is.
HANDLERS.called = function (run, view, p, data) {
  var issue = data.issue;
  if (!(at(data, "repository.full_name") === kept(view, "repository") && issue != null && issue.pull_request == null)) throw END;
  run.step("heard", "emit", { topic: "issues.heard", project: project(view), number: issue.number });
};

HANDLERS.first = function (run, view) {
  if (((view.heard || {}).source || {}).instance !== (view.instance || {}).id) throw END;
  run.step("look", "emit", { topic: "issues.look", project: project(view) });
};

HANDLERS.started = function (run, view) {
  run.step("look", "emit", { topic: "issues.look", project: project(view) });
};

HANDLERS.look = function (run, view) {
  run.step("changed", "github.changed", {}, { timeout: "2m" });
  run.each("heard", "emit", { topic: "issues.heard", project: project(view) }, (run.out("changed", "issues") || []).map(function (issue) {
    return { number: issue.number, stamp: or(issue.stamp), labels: or(issue.labels) };
  }));
};

// An issue may have changed.
HANDLERS.heard = function (run, view, p, data) {
  run.step("linked", "rows.read", { collection: "links", saying: { issue: data.number } });
  // Its link, unless the link has seen it as it now is.
  run.step("news", "rows.read", {
    collection: "links", saying: { issue: data.number, card: { said: true }, seen: { not: or(data.stamp, "") } },
  });
  run.each("due", "emit", { topic: "ticket.due", project: project(view) }, links(run.out("news", "those")));
  var unlinked = p.in_label !== "" && or(run.out("linked", "those"), [])[0] == null;
  // Linked with nothing, and a label links. Heard of with no word of its
  // labels, the issue as it is now says whether it has the label.
  run.step("called", "github.issue", { number: data.number }, { may: true, timeout: "2m", when: unlinked && data.labels == null });
  // Listed with the label among those it has now, it is read as it is all
  // the same, and that says whether it has it.
  run.step("listed", "github.issue", { number: data.number }, {
    may: true, timeout: "2m", when: unlinked && has(or(data.labels, []), p.in_label),
  });
  var labels = or(run.out("called", "labels"), run.out("listed", "labels"), []);
  run.step("add", "record.add", {
    collection: "links", fields: { issue: data.number, url: or(run.out("called", "url"), run.out("listed", "url")) },
  }, { when: has(labels, p.in_label) });
  run.step("in", "emit", { topic: "ticket.in", project: project(view), link: run.out("add", "id") }, { when: run.ok("add") });
};

// A link names a card and no issue: one is made for it, unless one that
// carries the card's mark is there already.
HANDLERS.make = function (run, view, p, data) {
  run.step("link", "record.get", { id: data.link }, { may: true });
  if (run.failed("link")) throw END;
  if (or(run.out("link", "data.issue"), 0) > 0) throw END;
  var card = run.out("link", "data.card");
  run.step("card", "board.get", { id: card });
  var find = { card: card };
  var open = { card: card, title: run.out("card", "title"), body: run.out("card", "body") };
  // An issue that carries the card's mark was made for it before, by a run the daemon stopped in.
  run.step("found", "github.issue-find", find, { may: true, timeout: "2m" });
  run.step("open", "github.issue-open", open, { may: true, timeout: "2m", when: run.ok("found") && !run.out("found", "found") });
  // Looked for again by its mark, whether making it went well or not. A
  // step the daemon stopped in is not done twice, and says so as a
  // failure, whether or not the issue had been made.
  run.step("there", "github.issue-find", find, { may: true, timeout: "2m", when: run.ok("open") || run.failed("open") });
  // Not there, though making it was tried: it was not made, and is made now.
  run.step("again", "github.issue-open", open, {
    may: true, timeout: "2m", when: run.failed("open") && run.ok("there") && !run.out("there", "found"),
  });
  run.step("last", "github.issue-find", find, { may: true, timeout: "2m", when: run.ok("again") });
  var looked = ["last", "there", "found"];
  var number = or.apply(null, looked.map(function (one) { return run.out(one, "number"); }));
  var url = or.apply(null, looked.map(function (one) { return run.out(one, "url"); }));
  var found = !!(run.out("found", "found") || run.out("there", "found") || run.out("last", "found"));
  // The link says which issue it is, and what the two agree on.
  run.step("keep", "record.update", {
    id: data.link,
    fields: { issue: number, url: url, agreed_title: run.out("card", "title"), agreed_body: run.out("card", "body"), agreed_closed: false },
  }, { when: found });
  run.step("told", "channel.post", {
    channel: kept(view, "channel"), body: str(card) + " is linked with an issue on GitHub: " + str(url),
  }, { may: true, when: run.ok("keep") });
  // And is brought together with it, a card that is closed already included.
  run.step("due", "emit", { topic: "ticket.due", project: project(view), link: data.link }, { when: run.ok("keep") });
  // Said only where no issue carries the card's mark in the end.
  run.step("trouble", "channel.post", {
    channel: kept(view, "channel"),
    body: str(card) + ": no issue was made for it on GitHub: " + str(or(run.error("found"), run.error("again"), run.error("open"), run.error("there"), run.error("last"))),
  }, { may: true, when: !found });
};

// A link names an issue and no card: one is made for it. A daemon that
// stops as the card is added has the step done again when it is back,
// which finds the card it added (adding one is the same done twice). That
// a card is being made is written first all the same: a run cut short
// another way leaves the link saying so with no card, and a link found so
// is left for a person and not given a second card.
HANDLERS.bring = function (run, view, p, data) {
  run.step("link", "record.get", { id: data.link }, { may: true });
  if (run.failed("link")) throw END;
  if (or(run.out("link", "data.card"), "") !== "") throw END;
  var issue = run.out("link", "data.issue");
  var half = run.out("link", "data.state") === "bringing";
  run.step("half", "channel.post", {
    channel: kept(view, "channel"),
    body: "The link " + data.link + " with issue " + str(issue) + " was left half made: a card may have been added for it as the daemon stopped. Name that card in the link, or empty the link's `state` to have one made.",
  }, { may: true, when: half });
  if (half) throw END;
  run.step("issue", "github.issue", { number: issue }, { may: true, timeout: "2m" });
  if (run.failed("issue")) {
    run.step("trouble", "channel.post", {
      channel: kept(view, "channel"), body: "No card was made for issue " + str(issue) + " on GitHub: " + str(run.error("issue")),
    }, { may: true });
    throw END;
  }
  run.step("bringing", "record.update", { id: data.link, fields: { state: "bringing" } });
  var closed = run.out("issue", "closed");
  var card = { title: run.out("issue", "title"), body: run.out("issue", "body") };
  run.step("open", "board.add", merged(card, { status: kept(view, "reopened") }), { when: !closed });
  run.step("shut", "board.add", merged(card, { status: kept(view, "closed") }), { when: !!closed });
  var id = or(run.out("open", "id"), run.out("shut", "id"));
  // The link says which card it is, and what the two agree on.
  run.step("keep", "record.update", {
    id: data.link,
    fields: { card: id, url: run.out("issue", "url"), state: "", agreed_title: card.title, agreed_body: card.body, agreed_closed: closed },
  });
  run.step("told", "channel.post", {
    channel: kept(view, "channel"), body: str(id) + " was made for an issue on GitHub: " + str(run.out("issue", "url")),
  }, { may: true });
  // And what was said on the issue is said on the card.
  run.step("due", "emit", { topic: "ticket.due", project: project(view), link: data.link });
};

// A linked ticket is brought together: what moved on either side since the
// two last agreed crosses, and what was said on the issue is said on the card.
HANDLERS.keep = function (run, view, p, data) {
  run.step("link", "record.get", { id: data.link }, { may: true });
  // A link that was taken away keeps nothing in step.
  if (run.failed("link")) throw END;
  var link = run.out("link", "data") || {};
  if (or(link.card, "") === "" || or(link.issue, 0) === 0) throw END;
  run.step("card", "board.get", { id: link.card }, { may: true });
  // A card that was taken off the board is not put back, and its issue is left as it is.
  if (run.failed("card")) throw END;
  // The issue as it is now.
  run.step("there", "github.issue", { number: link.issue }, { may: true, timeout: "2m" });
  if (run.failed("there")) {
    run.step("trouble", "channel.post", {
      channel: kept(view, "channel"), body: link.card + " was not brought together with its issue on GitHub: " + str(run.error("there")),
    }, { may: true });
    throw END;
  }
  var here = run.steps.card.out, there = run.steps.there.out;
  // Which of the title and the body moved, on which side, and whether what
  // moved there is taken, by whose changes are and who wrote the issue as it stands.
  var words = run.step("words", "sides.cross", {
    here: { title: here.title, body: here.body },
    there: { title: there.title, body: there.body },
    last: { title: or(link.agreed_title), body: or(link.agreed_body) },
    prefer: p.prefer,
    takes: p.takes_in,
    trusted: there.trusted,
    held: or(link.held, ""),
  }).out;
  // What moved here is said there, and what did not is left as it is there.
  run.step("edit", "github.issue-edit", {
    number: link.issue, card: link.card, sends: words.sends, title: or(at(words, "goes.title"), ""), body: or(at(words, "goes.body"), ""),
  }, { timeout: "2m", when: has(["out", "both"], words.came) });
  // What moved there, and is taken, is said here.
  run.step("take_title", "board.update", { id: link.card, title: at(words, "comes.title") }, { when: has(words.takes, "title") });
  run.step("take_body", "board.update", { id: link.card, body: or(at(words, "comes.body"), "") }, { when: has(words.takes, "body") });
  // What the two agree on, with nothing held, as one write.
  run.step("agree", "record.update", {
    id: data.link,
    fields: { agreed_title: at(words, "agreed.title"), agreed_body: or(at(words, "agreed.body"), ""), held: or(words.holds), held_by: "" },
  }, { when: words.holds == null });
  // A change there that is not taken is held, with who made it.
  run.step("hold", "record.update", { id: data.link, fields: { held: "waiting", held_by: there.author } }, { when: words.holds === "waiting" });
  // Said on the card once, as it comes to be held, and never as public.
  run.step("tell", "record.comment", {
    id: link.card,
    body: "The title or the body of this card's issue on GitHub was changed by " + str(there.author) + ", who has no standing in the repository, and was not taken: " + str(there.url) + "\n\nUntil somebody says which stands, the card's title and body and the issue's are kept apart. In the link " + data.link + ", set `held` to `take` to have what is on GitHub come in, or to `keep` to have the card's put back over it.",
  }, { when: !!words.newly });
  // Whether it is closed, the same way. A card is closed by being in the column that was said.
  var shut = run.step("shut", "sides.cross", {
    here: { closed: here.status === kept(view, "closed") },
    there: { closed: there.closed },
    last: { closed: or(link.agreed_closed) },
    prefer: p.prefer,
  }).out;
  run.step("close", "github.issue-close", { number: link.issue }, { timeout: "2m", when: at(shut, "goes.closed") === true });
  run.step("reopen", "github.issue-reopen", { number: link.issue }, { timeout: "2m", when: at(shut, "goes.closed") === false });
  run.step("closed", "board.move", { id: link.card, to: kept(view, "closed"), note: "its issue on GitHub was closed" }, { when: at(shut, "comes.closed") === true });
  run.step("reopened", "board.move", { id: link.card, to: kept(view, "reopened"), note: "its issue on GitHub was opened again" }, { when: at(shut, "comes.closed") === false });
  run.step("agreed", "record.update", {
    id: data.link, fields: { agreed_closed: at(shut, "agreed.closed"), seen: there.stamp, url: there.url },
  });
  // What was said on the issue and has not been said on the card. What was said from here is not said back.
  run.step("owed", "sides.owed", { things: there.said, had: or(link.came, []), also: or(link.sent, []), except: "ours" });
  // Each is said on the card, with who said it there and whether GitHub
  // says they have standing, never as public, and then kept as said.
  // Whether it may answer what an agent asked on the card goes by whose
  // words are taken. However many there are, one decision over them.
  run.each("hear", "each", null, (run.out("owed", "those") || []).map(function (item) {
    var each = new Item();
    each.step("said", "record.comment", {
      id: link.card, body: str(item.who) + " said on GitHub:\n\n" + str(item.body) + "\n\n" + str(item.url),
    });
    each.step("kept", "record.update", { id: data.link, fields: { came: item.kept } });
    var answered = { topic: "ticket.answered", project: project(view), card: link.card, by: item.by, body: item.body };
    each.step("anybodys", "emit", answered, { when: p.takes_in === "everyone" });
    each.step("somebodys", "emit", answered, { when: p.takes_in === "trusted" && !!item.trusted });
    return each.parts;
  }));
};

// Something said on an issue by somebody whose words are taken: whether it
// answers what an agent asked on the card is asked of the board, as it is
// of what a person says on the card. What a blueprint says on a card
// answers nothing by itself.
HANDLERS.answered = function (run, view, p, data) {
  run.step("what", "board.said", { id: data.card, by: "github:" + str(data.by) });
  var answer = run.out("what", "came") === "answer";
  run.step("taken", "board.update", { id: data.card, fields: { question: "" } }, { when: answer });
  run.step("answer", "emit", {
    topic: "card.answered", card: data.card, project: project(view), asker: run.out("what", "asker"), body: data.body,
  }, { when: answer });
};

// Something said on a linked card and marked public is said on its issue,
// once, for whoever said it: so they are asked for what making something
// public takes.
HANDLERS.say = function (run, view, p, data) {
  run.step("link", "record.get", { id: data.link }, { may: true });
  if (run.failed("link")) throw END;
  var number = run.out("link", "data.issue");
  // Whether whoever said it holds what making something public takes, now.
  run.step("may", "actor.holds", { actor: data.actor, scope: "extensions:github" }, { may: true });
  if (!or(run.out("may", "holds"), false)) {
    run.step("kept_here", "channel.post", {
      channel: kept(view, "channel"),
      body: "Something said on " + str(data.card) + " was marked public and was not said on its issue on GitHub: whoever said it does not hold `extensions:github`, which making something public takes.",
    }, { may: true });
    throw END;
  }
  var find = { number: number, mark: data.mark };
  var say = { number: number, mark: data.mark, body: str(run.out("may", "name")) + " said:\n\n" + str(data.body) };
  // Said there before, by a run the daemon stopped in, it carries the mark.
  run.step("found", "github.said-find", find, { may: true, timeout: "2m" });
  run.step("say", "github.say", say, { may: true, timeout: "2m", when: run.ok("found") && !run.out("found", "found") });
  // Looked for again by its mark, whether saying it went well or not. A
  // step the daemon stopped in is not done twice, and says so as a
  // failure, whether or not it had been said.
  run.step("there", "github.said-find", find, { may: true, timeout: "2m", when: run.ok("say") || run.failed("say") });
  // Not there, though saying it was tried: it was not said, and is said now.
  run.step("again", "github.say", say, {
    may: true, timeout: "2m", when: run.failed("say") && run.ok("there") && !run.out("there", "found"),
  });
  run.step("last", "github.said-find", find, { may: true, timeout: "2m", when: run.ok("again") });
  var found = !!(run.out("found", "found") || run.out("there", "found") || run.out("last", "found"));
  // Its name there, beside those of what was said there from here before.
  run.step("owed", "sides.owed", {
    things: [{ id: or(run.out("last", "id"), run.out("there", "id"), run.out("found", "id")) }],
    had: or(run.out("link", "data.sent"), []),
  }, { when: found });
  run.step("keep", "record.update", { id: data.link, fields: { sent: run.out("owed", "kept") } }, { when: run.ok("owed") });
  // Said only where nothing on the issue carries the mark in the end.
  run.step("trouble", "channel.post", {
    channel: kept(view, "channel"),
    body: "What was said publicly on " + str(data.card) + " was not said on its issue on GitHub: " + str(or(run.error("found"), run.error("again"), run.error("say"), run.error("there"), run.error("last"))),
  }, { may: true, when: !found });
};
