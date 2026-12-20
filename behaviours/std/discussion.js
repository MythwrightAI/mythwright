// std/discussion: one stretch of a discussion in a channel's thread, which
// `std/discuss` starts. Its agents take turns until it is agreed, needs a
// person or has had as many turns as the channel allows, and what is said
// as it ends is said: with a lead that agreed, the lead answers the person
// in the channel; otherwise the factory's bot says how it ended in the
// thread. Whoever is to be told is told in their inbox, the line opening
// where it ended.
//
// What the blueprints `std/discussion` (version 1) and
// `std/discussion-turn` (version 2) did between them, as one blueprint:
// the text called one more `std/discussion-turn` for each turn, since the
// language has no going round; here the turns are decisions of one run,
// each keyed by which turn it is. Every agent's turn is asked with the
// word the text asked it with (`<root>:<stretch>:<nth>`), so a turn in
// hand as the daemon stops is found again and nobody is asked twice, and
// what was said as it ended is not said again (`says` of `discussion.end`).

var meta = {
  name: "std/discussion",
  version: 2,
  description: "One stretch of a discussion in a thread: its agents take turns until it is agreed, needs a person or has had as many turns as the channel allows.",
  takes: [
    { name: "channel", label: "Channel", kind: "text", says: "The channel's id." },
    { name: "channel_name", label: "Channel name", kind: "text", says: "What it is called." },
    { name: "root", label: "Root message", kind: "text", says: "The message its thread hangs from." },
    { name: "stretch", label: "Stretch", kind: "number", says: "Which stretch of the discussion this is." },
    { name: "agents", label: "Agents", kind: "list", says: "Who take part, whoever speaks first first." },
    { name: "spoken", label: "Who has spoken", kind: "list", default: [], says: "Who has said something in it already." },
    { name: "first", label: "First speaker", kind: "text", default: "", says: "Who speaks first." },
    { name: "settings", label: "Settings", kind: "table", says: "What the channel offers, as `discussion.offer` keeps it." },
  ],
  does: ["discussion.next", "discussion.turned", "discussion.ending", "discussion.end", "agent.task", "channel.post", "inbox.tell"],
  ends: ["on"],
  cases: [
    {
      name: "asks whose turn is first",
      view: { about: { root: "m1", stretch: 1, agents: ["a", "b"], spoken: [], first: "a", settings: { lead: "" } }, done: [] },
      answer: { do: [{ key: "first", do: "discussion.next", with: { settings: { lead: "" }, stretch: { agents: ["a", "b"], spoken: [], first: "a" } } }] },
    },
    {
      name: "the first turn is asked by its word",
      view: {
        about: { channel: "c1", root: "m1", stretch: 1, agents: ["a", "b"], spoken: [], first: "", settings: {} },
        done: [{ key: "first", do: "discussion.next", status: "ended", output: { came: "turn", slot: "a", nth: 1, asked: "Say", then: { nth: 0 } } }],
      },
      answer: {
        do: [
          { key: "first", do: "discussion.next", with: { settings: {}, stretch: { agents: ["a", "b"], spoken: [], first: "" } } },
          { key: "turn-1", do: "agent.task", with: { slot: "a", channel: "c1", thread: "thread:m1", prompt: "Say", options: ["reply", "agree", "needs"], asking: "m1:1:1" } },
        ],
      },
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

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

// The agents' turns, one after another, until the stretch ends: how it
// ended, after how many turns, and what the last turn said.
function turns(s, about, first) {
  var at = first;
  var words = null;
  while (at.came === "turn") {
    var nth = at.nth;
    var turn = s.need("turn-" + nth, "agent.task", {
      slot: at.slot,
      channel: about.channel,
      thread: "thread:" + about.root,
      prompt: at.asked,
      options: ["reply", "agree", "needs"],
      asking: about.root + ":" + about.stretch + ":" + nth,
    });
    var decision = or(turn.decision, "");
    s.need("counted-" + nth, "discussion.turned", {
      root: about.root,
      stretch: about.stretch,
      nth: nth,
      slot: at.slot,
      word: decision,
    });
    var next = s.need("next-" + nth, "discussion.next", {
      settings: about.settings,
      stretch: at.then,
      slot: at.slot,
      decision: decision,
    });
    words = turn.reply;
    at = next;
  }
  return { came: at.came, turns: at.turns, words: words };
}

function next(view) {
  var s = steps(view);
  var about = view.about || {};
  try {
    var first = s.need("first", "discussion.next", {
      settings: about.settings,
      stretch: { agents: about.agents, spoken: about.spoken, first: about.first },
    });
    var came = turns(s, about, first);
    var ending = s.need("ending", "discussion.ending", {
      settings: about.settings,
      came: came.came,
      agents: about.agents,
      turns: came.turns,
      channel: about.channel_name,
      words: came.words,
    });
    var ended = s.need("ended", "discussion.end", {
      root: about.root,
      stretch: about.stretch,
      came: came.came,
      status: ending.status,
    });
    var line = null;
    if (ended.says && ending.lead !== "") {
      // Agreed with a lead: the lead answers the person in the channel.
      s.need("answer", "agent.task", {
        slot: (about.settings || {}).lead,
        channel: about.channel,
        thread: "thread:" + about.root,
        answers: about.root,
        prompt: ending.lead,
        asking: about.root + ":" + about.stretch + ":answer",
      });
    }
    if (ended.says && ending.lead === "") {
      // Otherwise the factory's bot says in the thread how it ended.
      line = s.need("line", "channel.post", { channel: about.channel, thread: about.root, body: ending.line });
    }
    if (ended.says && ending.tells && ended.to !== "") {
      s.need("told", "inbox.tell", {
        to: ended.to,
        says: ending.says,
        why: "discussed",
        about: about.root,
        place: about.channel,
        parts: [{ kind: "message", channel: about.channel, message: or(line && line.id, about.root) }],
      });
    }
    // This stretch is over.
    s.need("over", "stop", {});
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
