// std/council-session: one asking of a council (`std/council`), held in the
// thread of the message that asked it. The council says in the thread who
// is asked; in `discuss`, its agents talk it over there first, a turn at a
// time (`discussion.next`), until they agree or have had as many turns as
// it allows; then each seat answers for itself, all at once. What they come
// to is counted (`council.tally`), said in the thread by the council, and
// told to whoever asked, in their inbox, the line opening the thread.
//
// An agent's seat is a turn of that agent asked in the thread, which it
// answers there as itself, in its project's folder as any turn of it in
// the channel is. A person's seat is told in their inbox, the line opening
// the thread, and is what they next say there, waited for as long as the
// council says (`waits`). A bot's seat is what its command prints, run
// with what was asked in its environment and never in the command. The
// word a person or a command chose is read from its words by the tally. Each seat is asked by a word of its own
// (`<root>:seat-<n>`), so one in hand as the daemon stops is found again
// and nobody is asked twice; what a seat answered is kept with its step.

var meta = {
  name: "std/council-session",
  version: 1,
  takes: [
    { name: "channel", kind: "text", says: "The channel's id." },
    { name: "channel_name", kind: "text", says: "What it is called." },
    { name: "root", kind: "text", says: "The message whose thread it is held in." },
    { name: "asked", kind: "text", says: "What the council was asked." },
    { name: "asker", kind: "text", says: "Who asked it, as an actor." },
    { name: "asker_name", kind: "text", default: "", says: "Who asked it, by name." },
    { name: "council", kind: "text", says: "What the council is called." },
    { name: "seats", kind: "list", says: "Its seats, each its `kind` and `who`, as `council.seated` read them." },
    { name: "mode", kind: "text", default: "independent", says: "`independent` or `discuss`." },
    { name: "outcome", kind: "text", default: "verdict", says: "`verdict`, `score` or `summary`." },
    { name: "needed", kind: "number", default: 0, says: "Of a verdict: how many have to approve." },
    { name: "yes", kind: "text", default: "approve", says: "Of a verdict: the word for it." },
    { name: "no", kind: "text", default: "reject", says: "Of a verdict: the word against it." },
    { name: "scale", kind: "number", default: 10, says: "Of a score: the highest there is." },
    { name: "turns", kind: "number", default: 6, says: "In `discuss`: how many turns at most." },
    { name: "within", kind: "text", default: "", says: "How long an agent's seat may take." },
    { name: "waits", kind: "text", default: "1d", says: "How long a person's seat is waited for." },
  ],
  does: ["channel.post", "discussion.next", "text.put", "agent.task", "shell", "council.tally", "inbox.tell"],
  ends: ["done"],
  cases: [
    {
      name: "says in the thread who is asked",
      view: { about: { channel: "c1", root: "m1", council: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }], mode: "independent", outcome: "verdict" }, done: [] },
      answer: { do: [{ key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 2 seats: ann and bo, each for itself, for a verdict." } }] },
    },
    {
      name: "counts the seats once each has answered",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "" },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-1", do: "agent.task", status: "ended", output: { slot: "ann", decision: "approve", reply: "Fine.", cost_usd: 0.5, duration_ms: 2000 } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/independent.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "seat-1", do: "agent.task", with: { slot: "ann", channel: "c1", thread: "thread:m1", prompt: "Look.", options: ["approve", "reject"], asking: "m1:seat-1", within: "" } },
        { key: "tally", do: "council.tally", with: { outcome: "verdict", seats: [{ by: "ann", decision: "approve", words: "Fine.", cost_usd: 0.5, took_ms: 2000 }], needed: 0, yes: "approve", no: "reject", scale: 10 } },
      ] },
    },
  ],
};

var WAIT = {};

function Steps(view) {
  this.done = {};
  var done = this.done;
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
// Decides `key`, and gives what it came to once it has settled (ended or failed).
Steps.prototype.decide = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given || {} });
  var one = this.done[key];
  return one && one.status !== "in hand" ? one : null;
};
// The same, for what it cannot go on without: what it gave once it has ended.
Steps.prototype.need = function (key, does, given) {
  var one = this.decide(key, does, given);
  if (!one) throw WAIT;
  if (one.status === "failed") {
    this.decided.push({ key: key + "-failed", do: "fail", with: { message: "step `" + key + "` failed: " + (one.why || "") } });
    throw WAIT;
  }
  return one.output || {};
};

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

function named(seat) {
  return seat.kind === "agent" ? seat.who : seat.kind === "person" ? "@" + seat.who : "`" + seat.who + "`";
}

function listed(names) {
  if (names.length < 2) return names.join("");
  return names.slice(0, -1).join(", ") + " and " + names[names.length - 1];
}

// What a seat may end with: of a verdict its two words, of a score each
// number up to the scale, of a summary nothing.
function options(about) {
  if (about.outcome === "verdict") return [about.yes, about.no];
  if (about.outcome !== "score") return [];
  var all = [];
  for (var n = 0; n <= or(about.scale, 10); n++) all.push(String(n));
  return all;
}

// The agents of the council talk it over in the thread, a turn at a time,
// until they agree or have had as many turns as it allows.
function discussed(s, about, agents) {
  var settings = { agents: agents, turns: or(about.turns, 6), agreeing: "all" };
  var at = s.need("first", "discussion.next", { settings: settings, stretch: { agents: agents, spoken: [], first: "" } });
  while (at.came === "turn") {
    var others = agents.filter(function (one) { return one !== at.slot; });
    var asks = s.need("talk-" + at.nth, "text.put", { parts: [{ from: "council/discuss.md", with: {
      council: about.council, channel: about.channel_name, others: listed(others), asker: about.asker_name,
      asked: about.asked, nth: at.nth, turns: or(about.turns, 6),
    } }] });
    var turn = s.decide("turn-" + at.nth, "agent.task", {
      slot: at.slot, channel: about.channel, thread: "thread:" + about.root, prompt: asks.text,
      options: ["reply", "agree"], asking: about.root + ":turn-" + at.nth, within: or(about.within, ""),
    });
    if (!turn) throw WAIT;
    // A turn that could not be taken says nothing, and the talk goes on.
    var word = turn.status === "ended" ? or((turn.output || {}).decision, "reply") : "reply";
    at = s.need("next-" + at.nth, "discussion.next", { settings: settings, stretch: at.then, slot: at.slot, decision: word });
  }
  return at;
}

// How a person answers, as they are told it: what their answer begins with.
function answering(about) {
  if (about.outcome === "verdict") return "Answer in its thread, beginning with `" + about.yes + "` or `" + about.no + "`.";
  if (about.outcome === "score") return "Answer in its thread, beginning with a score from 0 to " + or(about.scale, 10) + ".";
  return "Answer in its thread with what you make of it.";
}

// A person's seat: told in their inbox, the line opening the thread, and
// their answer what they next say in it, waited for as long as the
// council says. What they said is their seat's whole answer.
function person(s, about, seat, key, opened) {
  var told = s.decide(key + "-told", "inbox.tell", {
    to: "@" + seat.who,
    says: "@" + about.council + " in #" + about.channel_name + " asks you as one of its seats: " + about.asked + " " + answering(about),
    why: "seat",
    about: about.root,
    once: key,
    parts: [{ kind: "message", channel: about.channel, message: opened.id }],
  });
  // Not told yet, its seat is not yet waited for; not told at all, it could not be asked.
  if (!told) return null;
  if (told.status === "failed") return told;
  var who = ((told.output || {}).told || [])[0];
  if (!who) return { status: "failed", why: "@" + seat.who + " has no inbox to be asked in" };
  return s.decide(key, "wait", {
    event: "channel.message",
    scope: "fleet",
    where: "event.data.thread == '" + about.root + "' && event.data.author == '" + who + "'",
    timeout: or(about.waits, "1d"),
  });
}

// A bot's seat: its command, run with what was asked, and what it printed.
function bot(s, about, seat, key) {
  return s.decide(key, "shell", {
    run: seat.who,
    env: { ASKED: about.asked, ASKER: about.asker_name, CHANNEL: about.channel_name, COUNCIL: about.council },
  });
}

// What each seat said, in the order of the seats, once all have; a seat
// that could not answer said nothing, in the words of why.
function seated(s, about, prompt, opened) {
  var all = true;
  var said = [];
  (about.seats || []).forEach(function (seat, at) {
    var key = "seat-" + (at + 1);
    var one = null;
    if (seat.kind === "agent") {
      one = s.decide(key, "agent.task", {
        slot: seat.who, channel: about.channel, thread: "thread:" + about.root, prompt: prompt,
        options: options(about), asking: about.root + ":" + key, within: or(about.within, ""),
      });
    } else {
      one = seat.kind === "person" ? person(s, about, seat, key, opened) : bot(s, about, seat, key);
    }
    if (!one) {
      all = false;
      return;
    }
    if (seat.kind !== "agent") {
      said.push(other(seat, one, about));
      return;
    }
    var out = one.output || {};
    if (one.status === "failed" || out.available === false || out.cut) {
      var why = one.status === "failed" ? or(one.why, "") : out.cut ? "its time ran out" : "it was not there to ask";
      said.push({ by: seat.who, decision: "", words: "could not answer: " + why });
      return;
    }
    // Its own figures stay with its answer: what its turn cost and took.
    said.push({ by: or(out.slot, seat.who), decision: or(out.decision, ""), words: or(out.reply, ""),
      cost_usd: or(out.cost_usd, null), took_ms: or(out.duration_ms, null) });
  });
  if (!all) throw WAIT;
  return said;
}

// What a person or a command said, as a seat's answer: the word it is
// counted by is read from its words (`reads`), by the tally.
function other(seat, one, about) {
  var by = seat.kind === "person" ? "@" + seat.who : seat.who;
  var out = one.output || {};
  if (one.status === "failed") return { by: by, decision: "", words: "could not answer: " + or(one.why, "") };
  if (seat.kind === "person") {
    if (out.timed_out) return { by: by, decision: "", words: "did not answer in " + or(about.waits, "1d") };
    return { by: by, decision: "", words: or(((out.event || {}).data || {}).body, ""), reads: true };
  }
  return { by: by, decision: "", words: or(out.stdout, "").trim(), reads: true };
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var seats = about.seats || [];
  try {
    var how = about.mode === "discuss" ? "after talking it over" : "each for itself";
    var opened = s.need("opened", "channel.post", {
      channel: about.channel, thread: about.root, as: about.council, kind: "council",
      body: "Asking " + seats.length + (seats.length === 1 ? " seat: " : " seats: ") + listed(seats.map(named)) + ", " + how +
        ", for a" + (about.outcome === "verdict" ? " verdict." : " " + about.outcome + "."),
    });
    if (about.mode === "discuss") {
      discussed(s, about, seats.filter(function (one) { return one.kind === "agent"; }).map(function (one) { return one.who; }));
    }
    var asks = s.need("asks", "text.put", { parts: [{ from: "council.md", with: {
      council: about.council, channel: about.channel_name, seats: seats.length, asker: about.asker_name, asked: about.asked,
      mode: [{ from: about.mode === "discuss" ? "council/discussed.md" : "council/independent.md" }],
      how: [{ from: "council/" + about.outcome + ".md", with: { yes: about.yes, no: about.no, scale: about.scale } }],
    } }] });
    var said = seated(s, about, asks.text, opened);
    var tally = s.need("tally", "council.tally", {
      outcome: about.outcome, seats: said, needed: about.needed, yes: about.yes, no: about.no, scale: about.scale,
    });
    var lines = said.map(function (one, at) {
      var word = or((tally.decisions || [])[at], one.decision);
      return "- " + one.by + (word !== "" ? " (" + word + ")" : "") + ": " + one.words.split("\n")[0];
    });
    var final = s.need("said", "channel.post", {
      channel: about.channel, thread: about.root, as: about.council, kind: "council",
      body: tally.says + "\n\n" + lines.join("\n"),
    });
    s.need("told", "inbox.tell", {
      to: about.asker,
      says: "@" + about.council + " in #" + about.channel_name + ": " + tally.says,
      why: "council",
      about: about.root,
      place: about.channel,
      parts: [{ kind: "message", channel: about.channel, message: final.id }],
    });
    return { end: "done", said: { came: tally.came, says: tally.says, figures: tally.figures, seats: said } };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
