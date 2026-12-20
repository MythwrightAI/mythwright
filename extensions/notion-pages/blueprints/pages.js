// notion-pages/pages: the cards of one project that are linked with a page
// of a Notion database kept in step with it, a ticket at a time.
//
// What the blueprint of the same name did (version 1, in the manifest), as
// a blueprint, its handlers and their steps under the text's names. It is
// `github/issues` done for a Notion database: the same table of links, the
// same blocks that say what crosses (`sides.cross`, `sides.owed`), and the
// same care where the daemon is stopped in the middle of something that
// cannot be done twice.
//
// Nothing crosses unless it is linked. A link is a row of the project's
// table `links`, which names a card, a page's id, or both: a row that
// names a card has a page made for it; one that names a page has a card
// made for it; one that names both ties two tickets that were there
// already. Adding a row takes what running the program takes
// (`extensions:notion-pages`). A card is linked for somebody who labels
// it, where this was told a label for that (`out_label`), and a page by
// being ticked in a checkbox of the database, where this was told one
// (`in_property`).
//
// Of a linked ticket the title, the body (a text property of the
// database) and whether it is done (a checkbox of the database) are kept
// the same on both sides. Which side moved is told by what the two last
// agreed on, which the link keeps (`sides.cross`). What is said on the
// page is said on the card, once each, and never as public. What is said
// on the card stays here unless whoever said it marked it public and
// holds what linking takes; then it is said on the page, once.
//
// Notion says nothing this can read of whether whoever changed a page or
// said something on it is a member of the workspace or a guest, so whose
// changes are taken is everyone's or nobody's (`takes_in`).
//
// What changed in Notion is heard as it happens where Notion can reach
// this factory: a caller says `notion.called`. Where it cannot, apply this
// with `timer`, and it asks once a minute (`notion-pages/pages-timer`).
// Notion says when a page was edited to the minute, so each of the pages
// edited last that is linked is read again as it is, whether or not it
// was read in the same minute.
//
// Nothing here removes anything, on the board or in Notion; a link that
// is taken away stops its ticket being kept in step, and leaves both as
// they are.

var NAME = "notion-pages/pages";
var SCOPE = "extensions:notion-pages";

var meta = {
  name: NAME,
  version: "6",
  description: "Keeps the cards of a project that are linked with a page of a Notion database in step with it.",
  takes: [
    { name: "database", label: "Database", kind: "text", sentence: "The id of the Notion database whose pages are kept in step with this project's cards: the 32 letters and digits in its address." },
    { name: "key", label: "Secret name", kind: "text", sentence: "A secret the factory keeps that the program acts as in Notion: the secret of an integration the database is shared with, with leave to read, insert and update content and to read and insert comments." },
    { name: "title_property", label: "Title property", kind: "text", default: "Name", sentence: "The database's title property, which is a card's title." },
    { name: "body_property", label: "Body property", kind: "text", default: "Description", sentence: "A text property of the database that is a card's body." },
    { name: "done_property", label: "Done property", kind: "text", default: "Done", sentence: "A checkbox property of the database that says a page is done." },
    { name: "mark_property", label: "Mark property", kind: "text", default: "Card", sentence: "A text property of the database that holds the card a page was made for, by which it is found again." },
    { name: "in_property", label: "In property", kind: "text", default: "", sentence: "A checkbox property of the database that links a page: a page ticked there has a card made for it. Left empty, a page is linked only by a row of `links`." },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where to say that a ticket was linked, or that something could not be done. Left empty, the channel called what the project is." },
    { name: "out_label", label: "Outgoing label", kind: "text", default: "", sentence: "A label that links a card: a card given it has a page made for it, where whoever labelled it holds `extensions:notion-pages`. Left empty, a card is linked only by a row of `links`." },
    { name: "closed", label: "Column when closed", kind: "text", default: "", sentence: "The column a card is put in when its page is ticked done, and whose cards have their page ticked. Left empty, the board's last." },
    { name: "reopened", label: "Column when reopened", kind: "text", default: "", sentence: "The column a card is put in when its page is no longer ticked done, or made for a page that is not. Left empty, the board's first." },
    { name: "prefer", label: "Which side wins a conflict", choices: ["here", "there"], kind: "text", default: "here", sentence: "Which side is taken where a ticket changed on both since they last agreed: `here` or `there`." },
    { name: "takes_in", label: "Whose changes to accept", choices: ["everyone", "nobody"], kind: "text", default: "everyone", sentence: "Whose changes of a page's title or body in Notion are taken into its card once the two are linked, and whose words there may answer what an agent asked on the card: `everyone` who may write in the database; or `nobody`, so that the card's words are changed only here." },
    { name: "timer", label: "Check for changes every minute", kind: "flag", default: false, sentence: "Whether to ask Notion once a minute what changed, for a factory Notion cannot reach." },
  ],
  // The integration's secret, named by a setting and handed to every step.
  env: { NOTION_KEY: { secret: "${params.key}" } },
  hears: [
    { name: "linked", on: "record.*", where: { project: "${instance.project}", collection: "links" }, turn: "${event.data.id}" },
    { name: "reworded", on: "board.item.updated", where: { project: "${instance.project}" } },
    { name: "moved", on: "board.item.moved", where: { project: "${instance.project}" } },
    { name: "added", on: "board.item.created", where: { project: "${instance.project}" } },
    { name: "relabelled", on: "board.item.updated", where: { project: "${instance.project}" } },
    { name: "labelled", on: "notion.labelled", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.card}" },
    { name: "said", on: "record.commented", where: { project: "${instance.project}", collection: "board" } },
    { name: "called", on: "notion.called", outside: true },
    { name: "first", on: "instance.active", scope: "own" },
    { name: "started", on: "system.started" },
    { name: "look", on: "notion.look", where: { project: "${instance.project}" } },
    { name: "heard", on: "notion.heard", where: { project: "${instance.project}" }, turn: "page-${event.data.page}" },
    { name: "make", on: "notion.out", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.link}" },
    { name: "bring", on: "notion.in", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.link}" },
    { name: "keep", on: "notion.due", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.link}" },
    { name: "answered", on: "notion.answered", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.card}" },
    { name: "say", on: "notion.said", scope: "own", where: { project: "${instance.project}" }, turn: "${event.data.link}" },
  ],
  does: [
    "channel.ensure", "channel.post", "board.list", "board.get", "board.add", "board.update", "board.move",
    "board.said", "collection.ensure", "rows.read", "record.get", "record.add", "record.update", "record.comment",
    "actor.holds", "sides.cross", "sides.owed", "notion-pages.account", "notion-pages.changed", "notion-pages.page",
    "notion-pages.find", "notion-pages.open", "notion-pages.edit", "notion-pages.tick", "notion-pages.said-find",
    "notion-pages.say",
  ],
  holds: ["extensions:notion-pages", "board", "records", "projects", "channels:write", "blueprints", "emit", "secrets"],
  ends: ["done"],
  cases: [
    {
      name: "told to take the changes of somebody it has no word for it fails, saying which it takes",
      view: { about: { database: "d", key: "k", prefer: "here", takes_in: "trusted", timer: false }, instance: { project: "shop" } },
      answer: { do: [{ key: "taken", do: "fail", with: { message: "`takes_in` is whose changes of a page in Notion are taken into its card, `everyone` or `nobody`: Notion says nothing this can read of who has standing in a workspace. It is `trusted`." } }] },
    },
    {
      name: "a page listed as ticked to link, and linked with nothing, is read as it is",
      view: {
        by: "heard", instance: { project: "shop" },
        about: { in_property: "Linked", title_property: "Name", body_property: "Description", done_property: "Done" },
        heard: { data: { page: "p1", ticked: true } },
        done: [
          { key: "linked", do: "rows.read", status: "ended", output: { those: [] } },
          { key: "news", do: "rows.read", status: "ended", output: { those: [] } },
        ],
      },
      answer: { do: [
        { key: "linked", do: "rows.read", with: { collection: "links", saying: { page: "p1" } }, must: true },
        { key: "news", do: "rows.read", with: { collection: "links", saying: { page: "p1", card: { said: true } } }, must: true },
        { key: "listed", do: "notion-pages.page", with: { page: "p1", title: "Name", body: "Description", done: "Done", ticked: "Linked" }, timeout: "2m" },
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
  if (here === null || here === undefined) {
    run.fail("project", "This keeps one project's cards in step with the pages of a Notion database, so it is applied to a project: --project <project>.");
  }
  if (["here", "there"].indexOf(p.prefer) < 0) {
    run.fail("sided", "`prefer` is which side is taken where a ticket changed on both, `here` or `there`; it is `" + str(p.prefer) + "`.");
  }
  if (["everyone", "nobody"].indexOf(p.takes_in) < 0) {
    run.fail("taken", "`takes_in` is whose changes of a page in Notion are taken into its card, `everyone` or `nobody`: Notion says nothing this can read of who has standing in a workspace. It is `" + str(p.takes_in) + "`.");
  }
  // The channel it reports in is there, made now where it was not.
  run.step("reports", "channel.ensure", { name: p.channel, otherwise: here, project: here });
  run.step("said_in", "set", { channel: run.out("reports", "id") });
  // Notion is reached, takes the integration's secret and lets it see the
  // database: said now, and not when the first ticket is linked.
  run.step("account", "notion-pages.account", { database: p.database }, { timeout: "1m" });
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
    takes: SCOPE,
    fields: {
      card: { type: "record", of: "board" },
      page: { type: "text" },
      url: { type: "text" },
      // What the two last agreed on: what tells which side moved.
      agreed_title: { type: "text", quiet: true, hidden: true },
      agreed_body: { type: "text", quiet: true, hidden: true },
      agreed_closed: { type: "flag", quiet: true, hidden: true },
      // What was said there and has been said here, by its id there.
      came: { type: "list", quiet: true, hidden: true },
      // `bringing`, while a card is being made for the page.
      state: { type: "text", quiet: true },
    },
  });
  // Asked on a timer, for a factory Notion cannot reach.
  run.step("asks", "start", {
    blueprint: "notion-pages/pages-timer", as: "timer", with: { database: p.database, key: p.key },
  }, { when: p.timer === true });
  run.step("asks_not", "stop", { instance: "timer", missing_ok: true }, { when: p.timer !== true });
}

// ---- what it hears ---------------------------------------------------------

var HANDLERS = {};

HANDLERS.linked = function (run, view, p, data) {
  var topic = (view.heard || {}).topic;
  if (!(has(["record.created", "record.updated"], topic) && data.through == null)) throw END;
  run.step("link", "record.get", { id: data.id }, { may: true });
  var card = or(run.out("link", "data.card"), ""), page = or(run.out("link", "data.page"), "");
  var linked = run.ok("link");
  var to = { project: project(view), link: data.id };
  // It names a card and no page: one is made.
  run.step("out", "emit", merged({ topic: "notion.out" }, to), { when: linked && card !== "" && page === "" });
  // It names a page and no card: one is made.
  run.step("in", "emit", merged({ topic: "notion.in" }, to), { when: linked && card === "" && page !== "" });
  // It names both: they are brought together.
  run.step("both", "emit", merged({ topic: "notion.due" }, to), { when: linked && card !== "" && page !== "" });
};

function merged(one, two) {
  var all = {};
  [one, two].forEach(function (each) { for (var key in each) all[key] = each[key]; });
  return all;
}

// Each link a card has that names a page too is brought together.
function due(run, view, card) {
  run.step("link", "rows.read", { collection: "links", saying: { card: card, page: { said: true } } });
  run.each("due", "emit", { topic: "notion.due", project: project(view) }, links(run.out("link", "those")));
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
    topic: "notion.labelled", project: project(view), card: data.id, actor: ((view.heard || {}).source || {}).actor,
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

// A card that may have the label that links, linked for whoever labelled
// it: so they are asked for what linking takes.
HANDLERS.labelled = function (run, view, p, data) {
  run.step("card", "board.get", { id: data.card }, { may: true });
  run.step("link", "rows.read", { collection: "links", saying: { card: data.card } });
  var unlinked = or(run.out("link", "those"), [])[0] == null;
  // Whether whoever labelled it holds what making a ticket public takes, now.
  run.step("may", "actor.holds", { actor: data.actor, scope: SCOPE }, {
    may: true, when: run.ok("card") && has(run.out("card", "labels"), p.out_label) && unlinked,
  });
  run.step("add", "record.add", { collection: "links", fields: { card: data.card } }, { when: run.out("may", "holds") === true });
  run.step("out", "emit", { topic: "notion.out", project: project(view), link: run.out("add", "id") }, { when: run.ok("add") });
  // Labelled by somebody who may not make a ticket public, it stays here, and that is said.
  run.step("left", "channel.post", {
    channel: kept(view, "channel"),
    body: data.card + " has the label " + p.out_label + ", and was not linked with a page in Notion: whoever labelled it does not hold `extensions:notion-pages`, which making a ticket public takes. Somebody who does can link it with a row of the project's `links`.",
  }, { may: true, when: run.out("may", "holds") === false });
};

// Something was said on a card and marked public, by somebody and not by a blueprint.
HANDLERS.said = function (run, view, p, data) {
  if (!(data.public === true && data.through == null)) throw END;
  var heard = view.heard || {};
  run.step("link", "rows.read", { collection: "links", saying: { card: data.id, page: { said: true } } });
  run.each("say", "emit", {
    topic: "notion.said", project: project(view), card: data.id, body: data.body, mark: heard.seq,
    actor: (heard.source || {}).actor,
  }, links(run.out("link", "those")));
};

// Notion said something happened to a page of the database. Of what it
// says only which page is taken: the page is read as it is.
HANDLERS.called = function (run, view, p, data) {
  if (!(at(data, "entity.type") === "page" && at(data, "data.parent.id") === p.database)) throw END;
  run.step("heard", "emit", { topic: "notion.heard", project: project(view), page: at(data, "entity.id") });
};

HANDLERS.first = function (run, view) {
  if (((view.heard || {}).source || {}).instance !== (view.instance || {}).id) throw END;
  run.step("look", "emit", { topic: "notion.look", project: project(view) });
};

HANDLERS.started = function (run, view) {
  run.step("look", "emit", { topic: "notion.look", project: project(view) });
};

HANDLERS.look = function (run, view, p) {
  run.step("changed", "notion-pages.changed", { database: p.database }, { timeout: "2m" });
  run.each("heard", "emit", { topic: "notion.heard", project: project(view) }, (run.out("changed", "pages") || []).map(function (page) {
    return { page: page.id, ticked: or(at((at(page, "properties") || {})[p.in_property], "checkbox"), false) };
  }));
};

// The page as the program reads it, with the properties this was told.
function reading(p, page, ticked) {
  var read = { page: page, title: p.title_property, body: p.body_property, done: p.done_property };
  if (ticked) read.ticked = p.in_property;
  return read;
}

// A page may have changed.
HANDLERS.heard = function (run, view, p, data) {
  run.step("linked", "rows.read", { collection: "links", saying: { page: data.page } });
  // Its link, where it is linked with a card.
  run.step("news", "rows.read", { collection: "links", saying: { page: data.page, card: { said: true } } });
  run.each("due", "emit", { topic: "notion.due", project: project(view) }, links(run.out("news", "those")));
  var unlinked = p.in_property !== "" && or(run.out("linked", "those"), [])[0] == null;
  // Linked with nothing, where a tick links. Heard of with no word of its
  // tick, the page as it is now says whether it is ticked.
  var read = reading(p, data.page, true);
  run.step("called", "notion-pages.page", read, { may: true, timeout: "2m", when: unlinked && data.ticked == null });
  // Listed as ticked, it is read as it is all the same, and that says whether it is.
  run.step("listed", "notion-pages.page", read, { may: true, timeout: "2m", when: unlinked && data.ticked === true });
  run.step("add", "record.add", {
    collection: "links", fields: { page: data.page, url: or(run.out("called", "url"), run.out("listed", "url")) },
  }, { when: or(run.out("called", "ticked"), run.out("listed", "ticked"), false) === true });
  run.step("in", "emit", { topic: "notion.in", project: project(view), link: run.out("add", "id") }, { when: run.ok("add") });
};

// A link names a card and no page: one is made for it, unless one that
// carries the card in its mark is there already. A page that was made is
// said by Notion as it is made, and is not looked for again then.
HANDLERS.make = function (run, view, p, data) {
  run.step("link", "record.get", { id: data.link }, { may: true });
  if (run.failed("link")) throw END;
  if (or(run.out("link", "data.page"), "") !== "") throw END;
  var card = run.out("link", "data.card");
  run.step("card", "board.get", { id: card });
  var find = { database: p.database, mark: p.mark_property, card: card };
  var open = {
    database: p.database, mark: p.mark_property, title_property: p.title_property, body_property: p.body_property,
    card: card, title: run.out("card", "title"), body: run.out("card", "body"),
  };
  // A page that carries the card in its mark was made for it before, by a run the daemon stopped in.
  run.step("found", "notion-pages.find", find, { may: true, timeout: "2m" });
  run.step("open", "notion-pages.open", open, { may: true, timeout: "2m", when: run.ok("found") && !run.out("found", "found") });
  // Making it failed, or the daemon stopped in that step, which is not
  // done twice and says so as a failure whether or not the page had been
  // made. It is looked for by its mark.
  run.step("there", "notion-pages.find", find, { may: true, timeout: "2m", when: run.failed("open") });
  // Not there, though making it was tried: it was not made, and is made now.
  run.step("again", "notion-pages.open", open, {
    may: true, timeout: "2m", when: run.failed("open") && run.ok("there") && !run.out("there", "found"),
  });
  var made = ["again", "open", "there", "found"];
  var page = or.apply(null, made.map(function (one) { return run.out(one, "page"); }));
  var url = or.apply(null, made.map(function (one) { return run.out(one, "url"); }));
  // The link says which page it is, and what the two agree on.
  run.step("keep", "record.update", {
    id: data.link,
    fields: { page: page, url: url, agreed_title: run.out("card", "title"), agreed_body: run.out("card", "body"), agreed_closed: false },
  }, { when: or(page, "") !== "" });
  run.step("told", "channel.post", {
    channel: kept(view, "channel"), body: str(card) + " is linked with a page in Notion: " + str(url),
  }, { may: true, when: run.ok("keep") });
  // And is brought together with it, a card that is closed already included.
  run.step("due", "emit", { topic: "notion.due", project: project(view), link: data.link }, { when: run.ok("keep") });
  // Said only where no page is there for it in the end.
  run.step("trouble", "channel.post", {
    channel: kept(view, "channel"),
    body: str(card) + ": no page was made for it in Notion: " + str(or(run.error("found"), run.error("again"), run.error("there"), run.error("open"))),
  }, { may: true, when: !run.ok("keep") });
};

// A link names a page and no card: one is made for it. A daemon that stops
// as the card is added has the step done again when it is back, which
// finds the card it added (adding one is the same done twice). That a card
// is being made is written first all the same: a run cut short another way
// leaves the link saying so with no card, and a link found so is left for
// a person and not given a second card.
HANDLERS.bring = function (run, view, p, data) {
  run.step("link", "record.get", { id: data.link }, { may: true });
  if (run.failed("link")) throw END;
  if (or(run.out("link", "data.card"), "") !== "") throw END;
  var page = run.out("link", "data.page");
  var half = run.out("link", "data.state") === "bringing";
  run.step("half", "channel.post", {
    channel: kept(view, "channel"),
    body: "The link " + data.link + " with page " + str(page) + " was left half made: a card may have been added for it as the daemon stopped. Name that card in the link, or empty the link's `state` to have one made.",
  }, { may: true, when: half });
  if (half) throw END;
  run.step("page", "notion-pages.page", reading(p, page, false), { may: true, timeout: "2m" });
  if (run.failed("page")) {
    run.step("trouble", "channel.post", {
      channel: kept(view, "channel"), body: "No card was made for page " + str(page) + " in Notion: " + str(run.error("page")),
    }, { may: true });
    throw END;
  }
  run.step("bringing", "record.update", { id: data.link, fields: { state: "bringing" } });
  var closed = run.out("page", "closed");
  var card = { title: run.out("page", "title"), body: run.out("page", "body") };
  run.step("open", "board.add", merged(card, { status: kept(view, "reopened") }), { when: !closed });
  run.step("shut", "board.add", merged(card, { status: kept(view, "closed") }), { when: !!closed });
  var id = or(run.out("open", "id"), run.out("shut", "id"));
  // The link says which card it is, and what the two agree on.
  run.step("keep", "record.update", {
    id: data.link,
    fields: { card: id, url: run.out("page", "url"), state: "", agreed_title: card.title, agreed_body: card.body, agreed_closed: closed },
  });
  run.step("told", "channel.post", {
    channel: kept(view, "channel"), body: str(id) + " was made for a page in Notion: " + str(run.out("page", "url")),
  }, { may: true });
  // And what was said on the page is said on the card.
  run.step("due", "emit", { topic: "notion.due", project: project(view), link: data.link });
};

// What was said, its pieces put together.
function plain(item) {
  return (item.rich_text || []).map(function (piece) { return str(piece.plain_text); }).join("");
}

// A linked ticket is brought together: what moved on either side since the
// two last agreed crosses, and what was said on the page is said on the card.
HANDLERS.keep = function (run, view, p, data) {
  run.step("link", "record.get", { id: data.link }, { may: true });
  // A link that was taken away keeps nothing in step.
  if (run.failed("link")) throw END;
  var link = run.out("link", "data") || {};
  if (or(link.card, "") === "" || or(link.page, "") === "") throw END;
  run.step("card", "board.get", { id: link.card }, { may: true });
  // A card that was taken off the board is not put back, and its page is left as it is.
  if (run.failed("card")) throw END;
  // The page as it is now.
  run.step("there", "notion-pages.page", reading(p, link.page, false), { may: true, timeout: "2m" });
  if (run.failed("there")) {
    run.step("trouble", "channel.post", {
      channel: kept(view, "channel"), body: link.card + " was not brought together with its page in Notion: " + str(run.error("there")),
    }, { may: true });
    throw END;
  }
  var here = run.steps.card.out, there = run.steps.there.out;
  // Which of the title and the body moved, on which side, and whether what moved there is taken.
  var words = run.step("words", "sides.cross", {
    here: { title: here.title, body: here.body },
    there: { title: there.title, body: there.body },
    last: { title: or(link.agreed_title), body: or(link.agreed_body) },
    prefer: p.prefer,
    takes: p.takes_in,
  }).out;
  // What moved here is said there, and what did not is left as it is there.
  run.step("edit", "notion-pages.edit", {
    page: link.page, sends: words.sends, title: or(at(words, "goes.title"), ""), body: or(at(words, "goes.body"), ""),
    title_property: p.title_property, body_property: p.body_property,
  }, { timeout: "2m", when: has(["out", "both"], words.came) });
  // What moved there, and is taken, is said here.
  run.step("take_title", "board.update", { id: link.card, title: at(words, "comes.title") }, { when: has(words.takes, "title") });
  run.step("take_body", "board.update", { id: link.card, body: or(at(words, "comes.body"), "") }, { when: has(words.takes, "body") });
  // What the two agree on, as one write.
  run.step("agree", "record.update", {
    id: data.link, fields: { agreed_title: at(words, "agreed.title"), agreed_body: or(at(words, "agreed.body"), "") },
  });
  // Whether it is done, the same way. A card is done by being in the
  // column that was said, and a page by being ticked.
  var shut = run.step("shut", "sides.cross", {
    here: { closed: here.status === kept(view, "closed") },
    there: { closed: there.closed },
    last: { closed: or(link.agreed_closed) },
    prefer: p.prefer,
  }).out;
  run.step("tick", "notion-pages.tick", {
    page: link.page, done: p.done_property, closed: at(shut, "goes.closed"),
  }, { timeout: "2m", when: at(shut, "goes.closed") !== null });
  run.step("closed", "board.move", { id: link.card, to: kept(view, "closed"), note: "its page in Notion was ticked done" }, { when: at(shut, "comes.closed") === true });
  run.step("reopened", "board.move", { id: link.card, to: kept(view, "reopened"), note: "its page in Notion was no longer ticked done" }, { when: at(shut, "comes.closed") === false });
  run.step("agreed", "record.update", { id: data.link, fields: { agreed_closed: at(shut, "agreed.closed"), url: there.url } });
  // What was said on the page and has not been said on the card.
  run.step("owed", "sides.owed", { things: there.said, had: or(link.came, []) });
  // Each is said on the card, with who said it there, never as public, and
  // then kept as said. What was said from here carries its mark, and is
  // kept as said and not said back. Whether it may answer what an agent
  // asked on the card goes by whose words are taken.
  run.each("hear", "each", null, (run.out("owed", "those") || []).map(function (item) {
    var each = new Item();
    var marked = has(at(item, "rich_text.0.plain_text"), "[said ");
    var who = or(at(item, "display_name.resolved_name"), "Somebody");
    each.step("said", "record.comment", {
      id: link.card, body: str(who) + " said in Notion:\n\n" + plain(item) + "\n\n" + str(there.url),
    }, { when: !marked });
    each.step("kept", "record.update", { id: data.link, fields: { came: item.kept } });
    each.step("anybodys", "emit", {
      topic: "notion.answered", project: project(view), card: link.card, by: at(item, "created_by.id"), body: plain(item),
    }, { when: p.takes_in === "everyone" && !marked });
    return each.parts;
  }));
};

// Something said on a page by somebody whose words are taken: whether it
// answers what an agent asked on the card is asked of the board, as it is
// of what a person says on the card.
HANDLERS.answered = function (run, view, p, data) {
  run.step("what", "board.said", { id: data.card, by: "notion:" + str(data.by) });
  var answer = run.out("what", "came") === "answer";
  run.step("taken", "board.update", { id: data.card, fields: { question: "" } }, { when: answer });
  run.step("answer", "emit", {
    topic: "card.answered", card: data.card, project: project(view), asker: run.out("what", "asker"), body: data.body,
  }, { when: answer });
};

// Something said on a linked card and marked public is said on its page,
// once, for whoever said it: so they are asked for what making something
// public takes.
HANDLERS.say = function (run, view, p, data) {
  run.step("link", "record.get", { id: data.link }, { may: true });
  if (run.failed("link")) throw END;
  var page = run.out("link", "data.page");
  // Whether whoever said it holds what making something public takes, now.
  run.step("may", "actor.holds", { actor: data.actor, scope: SCOPE }, { may: true });
  if (!or(run.out("may", "holds"), false)) {
    run.step("kept_here", "channel.post", {
      channel: kept(view, "channel"),
      body: "Something said on " + str(data.card) + " was marked public and was not said on its page in Notion: whoever said it does not hold `extensions:notion-pages`, which making something public takes.",
    }, { may: true });
    throw END;
  }
  var find = { page: page, mark: data.mark };
  var say = { page: page, mark: data.mark, body: str(run.out("may", "name")) + " said:\n\n" + str(data.body) };
  // Said there before, by a run the daemon stopped in, it carries the mark.
  run.step("found", "notion-pages.said-find", find, { may: true, timeout: "2m" });
  run.step("say", "notion-pages.say", say, { may: true, timeout: "2m", when: run.ok("found") && !run.out("found", "found") });
  // Looked for again by its mark, whether saying it went well or not. A
  // step the daemon stopped in is not done twice, and says so as a
  // failure, whether or not it had been said.
  run.step("there", "notion-pages.said-find", find, { may: true, timeout: "2m", when: run.ok("say") || run.failed("say") });
  // Not there, though saying it was tried: it was not said, and is said now.
  run.step("again", "notion-pages.say", say, {
    may: true, timeout: "2m", when: run.failed("say") && run.ok("there") && !run.out("there", "found"),
  });
  // Said only where nothing on the page carries the mark in the end.
  run.step("trouble", "channel.post", {
    channel: kept(view, "channel"),
    body: "What was said publicly on " + str(data.card) + " was not said on its page in Notion: " + str(or(run.error("found"), run.error("again"), run.error("say"), run.error("there"))),
  }, { may: true, when: !or(run.out("found", "found"), false) && !or(run.out("there", "found"), false) && !run.ok("again") });
};
