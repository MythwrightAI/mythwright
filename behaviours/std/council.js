// std/council: a member of a channel that is several seats asked one thing,
// whose answers are counted. Somebody says `@<name> <what to look at>` in the
// channel, and a session is held in a thread under that message
// (`std/council-session`): each seat answers there, and what they came to
// is said there by the council and told to whoever asked, in their inbox.
//
// Its params are its settings: who sits on it (`seats`), whether they
// answer each for itself or talk it over first (`mode`), and what they are
// counted as (`outcome`). Set again, they hold from the next session.
//
//   mw apply std/council --key council-shop-review --param channel=shop \
//       --param name=review --param 'seats=["agent:shop-architect", "agent:shop-reviewer"]'
//
// and then, in #shop:  @review review this change: the branch shop-12
//
// An agent's seat is a turn of that agent, in its project's folder as any of
// its turns in the channel is, so a branch, a commit or a file of the
// project's repository named in what was asked is there for it to read.
//
// It keeps two tables in its channel's project, whose rows are written by
// its sessions and by nobody by hand (`by_hand: false`): its sessions, a row
// each (what was asked and by whom, what it was about, which round of that
// it is, what it came to and what changed since the round before), and its
// seats' answers, a row each (who, the word and the reason, and the word the
// round before). Declared as it is applied (version 2); a council applied
// before declares them as it is next asked. A council of a channel that is
// no project's keeps none.

var meta = {
  name: "std/council",
  process_name: "@${params.name}",
  version: 2,
  description: "A member of a channel made of several seats, asked one thing with an @, whose answers are counted.",
  takes: [
    { name: "channel", kind: "text", says: "The channel it is a member of." },
    { name: "name", kind: "text", default: "council", says: "What it is called. People ask it as @name." },
    {
      name: "seats", kind: "list",
      says: "Who sits on it, each `agent:<name>` (a turn of that agent), `person:<handle>` (asked in their inbox) or `bot:<command>` (what the command prints).",
    },
    { name: "mode", kind: "text", default: "independent", says: "`independent`: each seat answers for itself. `discuss`: its agents talk it over in the thread first, then each answers." },
    { name: "outcome", kind: "text", default: "verdict", says: "What the answers are counted as: a `verdict` (approved or not), a `score`, or a `summary` of what each said." },
    { name: "needed", kind: "number", default: 0, says: "Of a verdict: how many seats have to approve. More than half, if 0." },
    { name: "yes", kind: "text", default: "approve", says: "Of a verdict: the word a seat approves with." },
    { name: "no", kind: "text", default: "reject", says: "Of a verdict: the word a seat says it should not be with." },
    { name: "scale", kind: "number", default: 10, says: "Of a score: the highest there is." },
    { name: "turns", kind: "number", default: 6, says: "In `discuss`: how many turns its agents take before each answers, at most; from 1 to 20." },
    { name: "within", kind: "text", default: "", says: "How long an agent's seat may take, as `30m`; past it, it has not answered. None, if empty." },
    { name: "waits", kind: "text", default: "1d", says: "How long a person's seat is waited for, as `4h`; past it, they have not answered." },
  ],
  // A channel may be a project's or nobody's, whatever this was applied
  // for: so it hears the whole factory, and holds itself to its own.
  hears: [{ name: "asked", on: "channel.message", scope: "fleet" }],
  does: ["council.seated", "channel.ensure", "channel.join", "channel.leave", "collection.ensure"],
  ends: ["on"],
  stops: [{ do: "channel.leave", with: { channel: "${state.channel}", name: "${params.name}", kind: "council" } }],
  cases: [
    {
      name: "reads its seats before it takes part",
      view: { about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 }, done: [] },
      answer: { do: [{ key: "seats", do: "council.seated", with: { seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 } }] },
    },
    {
      name: "passes by a message that does not name it",
      view: { about: {}, kept: { channel: "c1", called: "review" }, heard: { data: { channel: "c1", mentions: ["ann"], author_kind: "user" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "is asked only by a person",
      view: { about: {}, kept: { channel: "c1", called: "review" }, heard: { data: { channel: "c1", mentions: ["review"], author_kind: "agent" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "holds a session in the thread of what asked it",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann", "agent:bo"], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d" },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }],
          tables: { project: "shop", sessions: "shop-review-sessions", seats: "shop-review-seats" } },
        heard: { data: { channel: "c1", channel_name: "shop", project: "shop", id: "m1", mentions: ["review"], author: "user:u1", author_kind: "user", author_name: "Ada", body: "@review look at shop-12" } },
        done: [],
      },
      answer: { do: [{ key: "session", do: "start", with: { blueprint: "std/council-session", as: "council-review-m1", with: {
        channel: "c1", channel_name: "shop", root: "m1", asked: "@review look at shop-12", asker: "user:u1", asker_name: "Ada",
        council: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }], mode: "independent", outcome: "verdict",
        needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d",
        project: "shop", sessions: "shop-review-sessions", seats_table: "shop-review-seats",
      } } }] },
    },
    {
      name: "a council applied before it kept tables declares them as it is next asked, in its channel's project",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d" },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }] },
        heard: { data: { channel: "c1", channel_name: "shop", project: "shop", id: "m1", mentions: ["review"], author: "user:u1", author_kind: "user", author_name: "Ada", body: "@review look" } },
        done: [],
      },
      answer: { do: [{ key: "sessions-table", do: "collection.ensure", with: sessionsTable("shop", "shop-review-sessions", "review", "shop") }] },
    },
  ],
};

var WAIT = {};

// The names of a council's tables: its channel's and its own, as `shop-review-sessions`.
function slug(words) {
  return String(words).toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "");
}

// Its sessions: a row each, written by the session (`std/council-session`).
function sessionsTable(project, name, called, channel) {
  return {
    project: project, name: name, title: "@" + called + " sessions", by_hand: false,
    description: "Each time @" + called + " in #" + channel + " was asked: what, by whom, about what and which round of it, and what its seats came to.",
    fields: {
      title: { type: "text", required: true },
      asked_by: { type: "actor" },
      about: { type: "text" },
      round: { type: "number" },
      outcome: { type: "choice", of: ["asking", "passed", "failed", "undecided", "scored", "unscored", "answered", "unanswered"],
        colours: { asking: "blue", passed: "green", failed: "red", undecided: "grey", scored: "green", unscored: "grey", answered: "green", unanswered: "grey" } },
      came_to: { type: "text" },
      since_last_round: { type: "text" },
      counted_as: { type: "choice", of: ["verdict", "score", "summary"], colours: { verdict: "blue", score: "purple", summary: "grey" } },
      talked_over: { type: "flag" },
      seats: { type: "number" },
      cost: { type: "number" },
      channel: { type: "text", hidden: true },
      thread: { type: "text", hidden: true },
    },
    groups: [
      { Asked: ["title", "asked_by", "about", "round"] },
      { "Came to": ["outcome", "came_to", "since_last_round"] },
      { How: ["counted_as", "talked_over", "seats", "cost"] },
    ],
    views: { all: { kind: "table" } },
  };
}

// Its seats' answers: a row a seat of each session.
function seatsTable(project, name, sessions, called) {
  return {
    project: project, name: name, title: "@" + called + " seats", by_hand: false,
    description: "What each seat of @" + called + " answered in each session: its word and its reason, and its word the round before.",
    fields: {
      title: { type: "text", required: true },
      session: { type: "record", of: sessions },
      kind: { type: "choice", of: ["agent", "person", "command"], colours: { agent: "blue", person: "green", command: "grey" } },
      round: { type: "number" },
      about: { type: "text" },
      word: { type: "text" },
      word_before: { type: "text" },
      reason: { type: "text" },
      answered: { type: "flag" },
      cost: { type: "number" },
      seconds: { type: "number" },
    },
    groups: [
      { Seat: ["title", "kind", "session", "round", "about"] },
      { Said: ["word", "word_before", "reason", "answered"] },
      { Took: ["cost", "seconds"] },
    ],
    views: { all: { kind: "table" } },
  };
}

// Declares its two tables in `project`, the keys of its steps beginning with `at`: what it then keeps of them.
function declared(s, at, project, called, channel) {
  var sessions = slug(channel + "-" + called + "-sessions");
  var seats = slug(channel + "-" + called + "-seats");
  s.need(at + "sessions-table", "collection.ensure", sessionsTable(project, sessions, called, channel));
  s.need(at + "seats-table", "collection.ensure", seatsTable(project, seats, sessions, called));
  return { project: project, sessions: sessions, seats: seats };
}

function steps(view) {
  var decided = [];
  var done = view.done || [];
  function find(key) {
    for (var i = 0; i < done.length; i++) if (done[i].key === key) return done[i];
    return null;
  }
  return {
    decided: decided,
    need: function (key, does, given) {
      decided.push({ key: key, do: does, with: given });
      var one = find(key);
      if (!one || one.status === "in hand") throw WAIT;
      if (one.status === "failed") {
        decided.push({ key: "failed-for", do: "fail", with: { message: "step `" + key + "` failed: " + (one.why || "") } });
        throw WAIT;
      }
      return one.output || {};
    },
  };
}

function next(view) {
  var s = steps(view);
  var about = view.about || {};
  var kept = view.kept || {};
  try {
    if (!view.heard) {
      // What it is set to is read before it takes part, so that settings
      // that make no sense are said now, and not when somebody asks it.
      var seats = s.need("seats", "council.seated", { seats: about.seats, mode: about.mode, outcome: about.outcome, needed: about.needed });
      var channel = s.need("channel", "channel.ensure", { name: about.channel });
      var join = s.need("join", "channel.join", { channel: channel.id, name: about.name, kind: "council" });
      var project = channel.project || (view.instance || {}).project || "";
      var tables = project ? declared(s, "", project, join.called, channel.name) : null;
      s.need("remember", "set", { channel: channel.id, called: join.called, seats: seats.seats, tables: tables });
      return { end: "on" };
    }
    var data = view.heard.data || {};
    // Only where it is, only when it is named, and only by a person: what
    // its seats say in its thread never asks it again.
    var named = (data.mentions || []).indexOf(kept.called) >= 0;
    if (data.channel !== kept.channel || !named || data.author_kind !== "user") return { end: "on" };
    // Applied before it kept tables, it declares them now, where its channel is a project's.
    var tables = kept.tables || null;
    if (!tables && data.project) {
      tables = declared(s, "", data.project, kept.called, data.channel_name || "council");
      s.need("tables", "set", { tables: tables });
    }
    s.need("session", "start", {
      blueprint: "std/council-session",
      as: "council-" + kept.called + "-" + data.id,
      with: {
        channel: data.channel,
        channel_name: data.channel_name,
        // Asked in a thread, it is held in that thread.
        root: data.thread || data.id,
        asked: data.body,
        asker: data.author,
        asker_name: data.author_name,
        council: kept.called,
        seats: kept.seats,
        mode: about.mode,
        outcome: about.outcome,
        needed: about.needed,
        yes: about.yes,
        no: about.no,
        scale: about.scale,
        turns: about.turns,
        within: about.within,
        waits: about.waits,
        project: tables ? tables.project : "",
        sessions: tables ? tables.sessions : "",
        seats_table: tables ? tables.seats : "",
      },
    });
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
