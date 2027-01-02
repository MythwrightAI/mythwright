// github/work: a project's Git table, a row for each piece of work (a card
// whose branch reached the repository's remote), with what GitHub knows of
// it: where its branch is and how many commits it has, its pull request
// (where it is read, how it stands, its checks and what was decided of
// it), the issues it closes, and when the branch and the pull request last
// changed. The table sits beside the project's board, a row about a card,
// and is written only from here: nobody fills it by hand.
//
// What the blueprint of the same name did (version 1, in the manifest), as
// a blueprint, its handlers and their steps under the text's names.
//
// A row is made when a card's branch reaches the remote (`card.pushed`,
// said by the round that sends it), and is read again as it is then:
// where its branch is, from the card's place, and its pull request, from
// GitHub. It is read again as GitHub says something of a pull request
// where GitHub can reach this factory (a caller that says `work.called`:
// the package's page says how one is described), when this starts or is
// applied again, and when the daemon comes back. Of what a call says only
// which branch is taken: the pull request is read as it is.
//
// Apply it to a project whose program is signed in. Where it is not,
// applying it is refused saying how to sign it in, and no table is made.
// Nothing here changes anything on GitHub.

var NAME = "github/work";

var meta = {
  name: NAME,
  version: "6",
  description: "A project's Git table: a row for each piece of work whose branch reached the remote, with what GitHub knows of its branch, pull request and checks.",
  takes: [
    { name: "key", label: "Secret name", kind: "text", default: "", sentence: "A secret the factory keeps that the program acts as at GitHub: a token of a bot's account or an application's, with leave to read this repository's pull requests. Left empty, the program acts as whoever is signed in to it on this device." },
  ],
  env: { GH_TOKEN: { secret: "${params.key}" } },
  hears: [
    // A card's branch reached the remote: it is a piece of work, with a row of its own from now on.
    { name: "pushed", on: "card.pushed", where: { project: "${instance.project}" }, turn: "${event.data.card}" },
    // GitHub said something happened to a pull request of this repository.
    { name: "called", on: "work.called", outside: true },
    // When this starts, is applied again, or the daemon comes back, each row is read again.
    { name: "first", on: "instance.active", scope: "own" },
    { name: "started", on: "system.started" },
    { name: "look", on: "work.look", where: { project: "${instance.project}" } },
    // A branch's row is read again as it is now.
    { name: "heard", on: "work.heard", where: { project: "${instance.project}" }, turn: "branch-${event.data.branch}" },
  ],
  does: [
    "collection.ensure", "rows.read", "record.add", "record.update", "place.changed", "place.head",
    "github.account", "github.repository", "github.work",
  ],
  holds: ["extensions:github", "board:read", "records", "projects", "shell", "emit", "secrets"],
  ends: ["done"],
  cases: [
    {
      name: "a branch of no card's is passed over",
      view: {
        by: "heard", instance: { project: "shop" }, heard: { data: { branch: "main" } },
        done: [{ key: "row", do: "rows.read", status: "ended", output: { those: [], chosen: [] } }],
      },
      answer: { end: "done", said: {} },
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

function applied(run, view) {
  var here = project(view);
  // It keeps one project's table, and the program is run in that project's folder.
  if (here === null || here === undefined) {
    run.fail("project", "This keeps a table of one project's pieces of work, so it is applied to a project: --project <project>.");
  }
  // The program is installed and signed in. Where it is not, nothing is made.
  run.step("account", "github.account", {}, { timeout: "1m" });
  // Which repository the project's folder is of. A call about another is passed over.
  run.step("where", "github.repository", {}, { timeout: "1m" });
  run.step("whose", "set", { repository: run.out("where", "name") });
  // The project's pieces of work, a row each, beside its board and about its cards, written only from here.
  run.step("table", "collection.ensure", {
    name: "git",
    title: "Git",
    beside: "board",
    about: "card",
    by_hand: false,
    fields: {
      card: { type: "record", of: "board" },
      branch: { type: "text" },
      commit: { type: "text" },
      commits: { type: "number" },
      branch_changed: { type: "text" },
      pull_request: { type: "text" },
      state: { type: "text" },
      checks: { type: "text" },
      reviews: { type: "text" },
      pull_request_changed: { type: "text" },
      issues: { type: "list" },
    },
    groups: [
      { Branch: ["branch", "commit", "commits", "branch_changed"] },
      { "Pull request": ["pull_request", "state", "checks", "reviews", "pull_request_changed"] },
      { Issues: ["issues"] },
    ],
  });
}

// ---- what it hears ---------------------------------------------------------

var HANDLERS = {};

HANDLERS.pushed = function (run, view, p, data) {
  run.step("had", "rows.read", { collection: "git", saying: { card: data.card } });
  run.step("add", "record.add", { collection: "git", fields: { card: data.card, branch: data.branch } }, {
    when: or(run.out("had", "those"), [])[0] == null,
  });
  run.step("heard", "emit", { topic: "work.heard", project: project(view), branch: data.branch });
};

// GitHub said something happened to a pull request of this repository. Of
// what it says only the branch is taken.
HANDLERS.called = function (run, view, p, data) {
  if (!(at(data, "repository.full_name") === kept(view, "repository") && data.pull_request != null)) throw END;
  run.step("heard", "emit", { topic: "work.heard", project: project(view), branch: at(data, "pull_request.head.ref") });
};

HANDLERS.first = function (run, view) {
  if (((view.heard || {}).source || {}).instance !== (view.instance || {}).id) throw END;
  run.step("look", "emit", { topic: "work.look", project: project(view) });
};

HANDLERS.started = function (run, view) {
  run.step("look", "emit", { topic: "work.look", project: project(view) });
};

HANDLERS.look = function (run, view) {
  run.step("rows", "rows.read", { collection: "git" });
  run.each("heard", "emit", { topic: "work.heard", project: project(view) }, (run.out("rows", "rows") || []).map(function (row) {
    return { branch: or(row.branch) };
  }));
};

// A branch's row is read again as it is now.
HANDLERS.heard = function (run, view, p, data) {
  // The row of the branch, where it is a piece of work's. A branch of no card's is passed over.
  run.step("row", "rows.read", { collection: "git", saying: { branch: data.branch } });
  var row = or(run.out("row", "those"), [])[0];
  var worked = row != null;
  var card = at(run.out("row", "chosen"), "0.card");
  // Where the card was worked, which holds its branch while its place is there.
  run.step("worked", "place.changed", { item: card }, { may: true, when: worked });
  // Where its branch is now.
  run.step("head", "place.head", { item: card, dir: run.out("worked", "dir") }, {
    may: true, when: run.ok("worked") && !!run.out("worked", "there"),
  });
  // Its pull request as it stands, where it has one.
  run.step("pull", "github.work", { branch: data.branch }, { may: true, timeout: "2m", when: worked });
  var pull = run.out("pull") || {};
  // What GitHub knows of it, kept in its row.
  run.step("kept", "record.update", {
    id: row,
    fields: {
      commit: or(pull.commit), commits: or(pull.commits), branch_changed: or(pull.committed), pull_request: or(pull.url),
      state: or(pull.state), checks: or(pull.checks), reviews: or(pull.reviews), pull_request_changed: or(pull.changed),
      issues: or(pull.issues),
    },
  }, { when: run.ok("pull") && !!pull.found });
  // With no pull request, where its branch is, from the card's place.
  run.step("branch", "record.update", { id: row, fields: { commit: run.out("head", "commit") } }, {
    when: run.ok("head") && pull.found !== true,
  });
};
