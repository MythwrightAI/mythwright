// std/flags: a project's feature flags, a row a flag in its `flags`
// table: what it is called, what it is for, whose it is, the day it is to
// be taken out and what kind of value it says (on or off, a percentage,
// or a word). What a flag says in each environment is that environment's
// variable `FLAG_<NAME>`, changed on the Environments page or with
// `mw flag set`, each change kept in the row's history
// (docs/environments.md).
//
// Turning a flag on, or wider, where the environment's rule names who
// approves, by somebody it does not name, waits for one of them
// (`project.flag.asked`): it is written once one lets it, while whoever
// asked still holds what changing a flag takes, and only while it is the
// change asked last there (`flag.set` holds that): an approval never
// undoes a later change. Turning one off never waits.
//
// A flag past its day is told to whose it is, once a flag and a day, as
// this is first there, as a row is written and each day at `looks_at`.
//
// What `blueprints/std/flags.bp` and `std/flags-due` did, as one
// blueprint.

var meta = {
  name: "std/flags",
  version: "3",
  description: "A project's feature flags, a row a flag, whose value in each environment is a variable of that environment.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project whose flags these are." },
    {
      name: "looks_at", label: "When to check", kind: "text", default: "09:00 UTC",
      sentence: "When each day it looks for flags past their day, as a time of day with its zone, such as " +
        "`09:00 Europe/Zagreb`.",
    },
  ],
  // What looks at the rows takes turns; a change that waits for a go-ahead
  // takes turns by the change asked, beside them, so that each waits for its own.
  one_at_a_time: true,
  hears: [
    { name: "first", on: "instance.active", scope: "own" },
    { name: "written", on: "record.*", where: { project: "${params.project}", collection: "flags" } },
    { name: "daily", at: "${params.looks_at}" },
    { name: "asked", on: "project.flag.asked", where: { project: "${params.project}" }, turn: "${event.data.asked}" },
  ],
  does: ["collection.ensure", "rows.read", "flags.due", "inbox.tell", "approval.ask", "actor.holds", "flag.set"],
  holds: ["projects", "records", "inbox", "blueprints"],
  ends: ["done"],
  cases: [
    {
      name: "what is past its day is told, once a flag and a day",
      view: {
        about: { project: "shop" }, heard: { topic: "record.updated", data: {} },
        done: [
          { key: "rows", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "due", do: "flags.due", status: "ended", output: { due: [
            { record: "shop-flags-1", until: "2020-01-31", to: "user:ada", says: "Take it out." },
          ] } },
        ],
      },
      answer: { do: [
        { key: "rows", do: "rows.read", with: { project: "shop", collection: "flags" } },
        { key: "due", do: "flags.due", with: { rows: [] } },
        { key: "told", do: "inbox.tell", with: { why: "due" }, each: [
          { to: "user:ada", says: "Take it out.", about: "shop-flags-1", once: "shop-flags-1/2020-01-31" },
        ] },
      ] },
    },
    {
      name: "a change that was not let go on is told to whoever asked",
      view: {
        about: { project: "shop" },
        heard: { topic: "project.flag.asked", data: {
          by: "user:ada", by_name: "Ada", name: "beta", shown: "on", environment: "prod", record: "shop-flags-1",
        } },
        done: [{ key: "approved", do: "approval.ask", status: "failed", why: "Grace said no" }],
      },
      answer: { do: [
        { key: "approved", do: "approval.ask", with: {
          says: "Ada asks to set the flag beta to on in prod.", environment: "prod",
        } },
        { key: "declined", do: "inbox.tell", with: {
          to: "user:ada", says: "The flag beta was not set to on in prod: Grace said no", about: "shop-flags-1",
          why: "flag",
        } },
      ] },
    },
  ],
};

var FIELDS = {
  name: { type: "text", required: true },
  about: { type: "text" },
  owner: { type: "actor" },
  until: { type: "date" },
  kind: { type: "choice", of: ["switch", "percentage", "word"] },
};

var HISTORY = {
  "record.created": "{actor} added it",
  "record.updated": "{actor} changed its {changed}",
  "record.removed": "{actor} took it away",
  "project.flag.changed": "{actor} set it to {shown} in {environment}[ for {asked_by_name}]",
  "project.flag.unchanged": "approved after the flag was changed: nothing written",
};

function next(view) {
  var about = view.about || {};
  var heard = view.heard || {};
  var steps = new Steps(view);
  if (!heard.topic) {
    var table = {
      name: "flags", project: about.project, title: "Flags", fields: FIELDS,
      views: { flags: { kind: "table" } }, history: HISTORY,
    };
    if (!steps.need("table", "collection.ensure", table)) return steps.answer();
    return { end: "done", said: {} };
  }
  if (heard.topic === "project.flag.asked") return asked(steps, heard.data || {});
  // As it is first there itself, and not as anything else is.
  if (heard.topic === "instance.active" && ((heard.source || {}).instance !== (view.instance || {}).id)) {
    return { end: "done", said: {} };
  }
  return due(steps, about);
}

// Which are past their day, each told to whose it is, once a flag and a day.
function due(steps, about) {
  var rows = steps.need("rows", "rows.read", { project: about.project, collection: "flags" });
  if (!rows) return steps.answer();
  var due = steps.need("due", "flags.due", { rows: rows.rows });
  if (!due) return steps.answer();
  // Each told one after another, as one decision however many are due,
  // as the text's step over them was: one that cannot be told ends it.
  var told = (due.due || []).map(function (one) {
    return { to: one.to, says: one.says, about: one.record, once: one.record + "/" + one.until };
  });
  if (told.length > 0 && !steps.decide("told", "inbox.tell", { why: "due" }, told)) return steps.answer();
  return { end: "done", said: {} };
}

// Somebody asked for a flag to be turned on, or wider, where the
// environment's rule says who approves: one of them lets it first.
function asked(steps, data) {
  var approved = steps.decide("approved", "approval.ask", {
    says: data.by_name + " asks to set the flag " + data.name + " to " + data.shown + " in " + data.environment + ".",
    environment: data.environment,
  });
  if (!approved) return steps.answer();
  if (approved.status !== "ended") {
    var why = "The flag " + data.name + " was not set to " + data.shown + " in " + data.environment + ": " +
      (approved.why || "");
    if (!steps.decide("declined", "inbox.tell", { to: data.by, says: why, about: data.record, why: "flag" })) {
      return steps.answer();
    }
    return { end: "done", said: {} };
  }
  // Whether whoever asked still holds what changing a flag takes.
  var may = steps.decide("may", "actor.holds", { actor: data.by, scope: "projects:write" });
  if (!may) return steps.answer();
  if (may.status !== "ended" || !(may.output || {}).holds) return { end: "done", said: {} };
  var set = steps.need("set", "flag.set", {
    flag: data.name, record: data.record, kind: data.kind, environment: data.environment, value: data.value,
    asked_by: data.by, asked_by_name: data.by_name, approved_by: (approved.output || {}).approved_by,
    // Written only while it is still the change asked last and the flag
    // says what it said then: an approval never undoes a later change.
    asked: data.asked, was: data.was === undefined ? null : data.was,
  });
  if (!set) return steps.answer();
  if (set.unchanged) {
    var overtaken = "The flag " + data.name + " was approved to be " + data.shown + " in " + data.environment +
      " after it was changed or asked for again there, so nothing was written.";
    if (!steps.decide("overtaken", "inbox.tell", { to: data.by, says: overtaken, about: data.record, why: "flag" })) {
      return steps.answer();
    }
  }
  return { end: "done", said: {} };
}

// What has been decided so far, a step at a time: each decided only once
// the one before it has settled, as a text's steps go one after another.
function Steps(view) {
  this.done = {};
  var done = this.done;
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
  this.failing = null;
}
// Decides `key`, and gives what it came to once it has settled (ended or
// failed); with `each`, done for each of a list (what each says said over
// `given`) as one decision.
Steps.prototype.decide = function (key, does, given, each) {
  var decision = { key: key, do: does, with: given || {} };
  if (each) decision.each = each;
  this.decided.push(decision);
  var done = this.done[key];
  return done && done.status !== "in hand" ? done : null;
};
// The same, for what it cannot go on without: what it gave, once it has
// ended; where it failed, the run fails with what it said.
Steps.prototype.need = function (key, does, given) {
  var done = this.decide(key, does, given);
  if (!done) return null;
  if (done.status === "ended") return done.output || {};
  this.failing = { key: key, why: done.why || "" };
  return null;
};
Steps.prototype.answer = function () {
  if (this.failing) {
    this.decided.push({ key: this.failing.key + "-failed", do: "fail", with: { message: this.failing.why } });
  }
  return { do: this.decided };
};
