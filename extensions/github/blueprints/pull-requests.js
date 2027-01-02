// github/pull-requests: a pull request opened for each branch the lanes of
// one project send to the repository's remote, and where it is said: in
// the project's channel, and of the card, so that the card's history
// keeps it.
//
// What the blueprint of the same name did (version 3, in the manifest), as
// a blueprint, its steps under the text's names. Apply it once to a
// project whose fleet was started with `push`. It then lives for as long
// as pull requests are wanted, and stopping it is how that ends. A branch
// that already has a pull request is not given another: a card sent back
// from review and pushed again is in the pull request it had. Nothing here
// merges, closes or deletes anything.

var NAME = "github/pull-requests";

var meta = {
  name: NAME,
  version: "7",
  description: "Opens a pull request for each branch a project sends to the repository's remote, and says so in its channel and on the card.",
  takes: [
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where to say that a pull request was opened, or could not be. Left empty, the channel called what the project is, which is the one its fleet reports in." },
    { name: "base", label: "Base branch", kind: "text", default: "", sentence: "The branch each pull request asks to be merged into. Left empty, the repository's default branch." },
    { name: "key", label: "Secret name", kind: "text", default: "", sentence: "A secret the factory keeps that the program acts as at GitHub: a token of a bot's account or an application's, which says what it may do. Each pull request is then opened by that account. Left empty, the program acts as whoever is signed in to it on this device." },
  ],
  // Handed a key, the program goes by it and by nothing it has kept: the
  // pull requests are the key's account's, and never those of whoever
  // runs the daemon. With none named the variable is not set.
  env: { GH_TOKEN: { secret: "${params.key}" } },
  hears: [{ name: "pushed", on: "card.pushed", where: { project: "${instance.project}" } }],
  does: ["channel.ensure", "channel.post", "board.get", "github.account", "github.find", "github.open"],
  holds: ["extensions:github", "board:read", "channels:write", "secrets"],
  ends: ["done"],
  cases: [
    {
      name: "a branch that has no pull request is given one with the card's title and body and which card it was",
      view: {
        by: "pushed", instance: { project: "shop" }, about: { base: "" },
        heard: { data: { card: "shop-1", branch: "lane/shop-1", title: "Add a cart", project: "shop" } },
        done: [
          { key: "card", do: "board.get", status: "ended", output: { body: "Customers need one." } },
          { key: "there", do: "github.find", status: "ended", output: { found: false } },
        ],
      },
      answer: { do: [
        { key: "card", do: "board.get", with: { id: "shop-1" }, must: true },
        { key: "there", do: "github.find", with: { branch: "lane/shop-1" }, timeout: "2m" },
        { key: "open", do: "github.open", with: { branch: "lane/shop-1", title: "Add a cart", base: "", body: "Customers need one.\n\nCard shop-1\n" }, timeout: "2m" },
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
  // It hears of one project's branches, and the program is run in that project's folder.
  if (here === null || here === undefined) {
    run.fail("project", "This opens pull requests for one project's branches, so it is applied to a project: --project <project>.");
  }
  // The channel it says things in is there, made now where it was not: the
  // one named, or the one called what the project is.
  run.step("reports", "channel.ensure", { name: p.channel, otherwise: here, project: here });
  run.step("said_in", "set", { channel: run.out("reports", "id") });
  // The program is installed and signed in: said now, and not when the first branch arrives.
  run.step("account", "github.account", {}, { timeout: "1m" });
}

// ---- what it hears ---------------------------------------------------------

var HANDLERS = {};

HANDLERS.pushed = function (run, view, p, data) {
  run.step("card", "board.get", { id: data.card });
  // Whether the branch has a pull request already. What was pushed is in
  // it, and it is not given another.
  run.step("there", "github.find", { branch: data.branch }, { may: true, timeout: "2m" });
  // The card's title is the pull request's; its body is the card's, and which card it was.
  run.step("open", "github.open", {
    branch: data.branch, title: data.title, base: p.base,
    body: str(run.out("card", "body")) + "\n\nCard " + str(data.card) + "\n",
  }, { may: true, timeout: "2m", when: run.ok("there") && !run.out("there", "found") });
  // Said of the card, so that its history keeps where its pull request is.
  run.step("proposed", "emit", {
    topic: "card.proposed", card: data.card, project: data.project, branch: data.branch, url: run.out("open", "url"),
  }, { when: run.ok("open") });
  run.step("say", "channel.post", {
    channel: kept(view, "channel"),
    body: str(data.card) + ": a pull request for its branch " + str(data.branch) + " is open at " + str(run.out("open", "url")),
  }, { may: true, when: run.ok("open") });
  // A pull request that could not be opened is said where one that was opened would have been.
  run.step("trouble", "channel.post", {
    channel: kept(view, "channel"),
    body: str(data.card) + ": no pull request was opened for its branch " + str(data.branch) + ": " + str(or(run.error("there"), run.error("open"))),
  }, { may: true, when: run.failed("there") || run.failed("open") });
};
