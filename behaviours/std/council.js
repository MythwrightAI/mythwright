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

var meta = {
  name: "std/council",
  version: 1,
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
  does: ["council.seated", "channel.ensure", "channel.join", "channel.leave"],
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
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }] },
        heard: { data: { channel: "c1", channel_name: "shop", id: "m1", mentions: ["review"], author: "user:u1", author_kind: "user", author_name: "Ada", body: "@review look at shop-12" } },
        done: [],
      },
      answer: { do: [{ key: "session", do: "start", with: { blueprint: "std/council-session", as: "council-review-m1", with: {
        channel: "c1", channel_name: "shop", root: "m1", asked: "@review look at shop-12", asker: "user:u1", asker_name: "Ada",
        council: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }], mode: "independent", outcome: "verdict",
        needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d",
      } } }] },
    },
  ],
};

var WAIT = {};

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
      s.need("remember", "set", { channel: channel.id, called: join.called, seats: seats.seats });
      return { end: "on" };
    }
    var data = view.heard.data || {};
    // Only where it is, only when it is named, and only by a person: what
    // its seats say in its thread never asks it again.
    var named = (data.mentions || []).indexOf(kept.called) >= 0;
    if (data.channel !== kept.channel || !named || data.author_kind !== "user") return { end: "on" };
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
      },
    });
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
