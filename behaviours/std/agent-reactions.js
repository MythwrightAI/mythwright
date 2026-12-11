// std/agent-reactions: what an agent was asked shows, by reactions of the
// agent's own, that it took it and whether it is at work on it (card 1177).
// As a turn of the agent is queued for a message or a comment, its 👍 is
// put there; as the turn begins, its ⏳; as the turn ends however it ends
// (answered, asked something back, failed, called off), the ⏳ is taken
// off. What a turn that failed or was called off says, it says as before:
// nothing of that is here.
//
// An agent's behaviour, as decision 0026 has it: every agent the factory
// starts activates it unless its slot says otherwise (`activates` of
// `std/agent`, `usual` the list that ships). Which emoji, or none, are its
// settings. Copy it, change it and load it under a name of your own
// (`mw blueprint load`), and name that in an agent's `activates` in its
// place.
//
// It decides nothing of whose a reaction is: `agent.react` puts the agent's
// own, credited to it, on what that agent's turn answers and nowhere else.
// A turn taken up by a daemon started again is said to begin again, and
// its ⏳ put again (which changes nothing where it is there); its end is
// heard whenever it comes, before or after a stop, so the ⏳ goes then.
//
// A turn still waiting for an agent that is stopped and hands what waits
// on (`hand_on`) is handed to another of its role: that one's 👍 is put
// there in place of the first's, which is taken off (version 2, card
// 1204). It is heard by the agent that takes the turn: the first was
// stopped, and may hear nothing more.

var meta = {
  name: "std/agent-reactions",
  version: 2,
  description: "Marks what an agent was asked with its own reactions: 👍 as it takes it, ⏳ while it is at work on it.",
  takes: [
    { name: "slot", kind: "text", sentence: "The agent whose turns these are, by its name." },
    {
      name: "working", kind: "text", default: "⏳",
      sentence: "What it puts on what it is at work on, and takes off when it is done; none, if empty.",
    },
    {
      name: "taken", kind: "text", default: "👍",
      sentence: "What it puts on what it was asked as it takes it, and leaves there; none, if empty.",
    },
  ],
  // In the order its turns were said to be taken, begun and ended: a short
  // turn's ⏳ is never taken off before it was put on.
  one_at_a_time: true,
  // Whichever project a turn of its agent is in: an agent of no project
  // works where it is asked.
  hears: [
    { name: "taken", on: "agent.turn.queued", scope: "fleet", where: { slot: "${params.slot}" } },
    { name: "working", on: "agent.turn.started", scope: "fleet", where: { slot: "${params.slot}" } },
    { name: "done", on: "agent.turn.finished", scope: "fleet", where: { slot: "${params.slot}" } },
    { name: "handed", on: "agent.turn.handed", scope: "fleet", where: { slot: "${params.slot}" } },
  ],
  does: ["agent.react"],
  ends: ["on"],
  cases: [
    {
      name: "a turn begun on what it was asked puts the agent's working emoji on it",
      view: {
        about: { slot: "maker", working: "⏳", taken: "👍" }, by: "working",
        heard: { topic: "agent.turn.started", data: { slot: "maker", turn: "turn_1", reply_to: "m_1", kind: "message" } },
        done: [],
      },
      answer: { do: [{ key: "react", do: "agent.react", with: { turn: "turn_1", emoji: "⏳" } }] },
    },
    {
      name: "a turn ended takes the working emoji off again",
      view: {
        about: { slot: "maker", working: "⏳", taken: "👍" }, by: "done",
        heard: { topic: "agent.turn.finished", data: { slot: "maker", turn: "turn_1", reply_to: "shop-1#12", ok: true } },
        done: [],
      },
      answer: { do: [{ key: "react", do: "agent.react", with: { turn: "turn_1", emoji: "⏳", off: true } }] },
    },
    {
      name: "a turn that failed or was called off takes it off all the same",
      view: {
        about: { slot: "maker", working: "⏳", taken: "👍" }, by: "done",
        heard: { topic: "agent.turn.finished", data: { slot: "maker", turn: "turn_1", reply_to: "m_1", ok: false, error: "Ada called it off", called_off: true } },
        done: [],
      },
      answer: { do: [{ key: "react", do: "agent.react", with: { turn: "turn_1", emoji: "⏳", off: true } }] },
    },
    {
      name: "a turn taken puts the agent's taken emoji on what it was asked",
      view: {
        about: { slot: "maker", working: "⏳", taken: "👍" }, by: "taken",
        heard: { topic: "agent.turn.queued", data: { slot: "maker", turn: "turn_1", reply_to: "m_1" } },
        done: [],
      },
      answer: { do: [{ key: "react", do: "agent.react", with: { turn: "turn_1", emoji: "👍" } }] },
    },
    {
      name: "a turn a daemon started again takes up puts the working emoji on again",
      view: {
        about: { slot: "maker", working: "⏳", taken: "👍" }, by: "working",
        heard: { topic: "agent.turn.started", data: { slot: "maker", turn: "turn_1", reply_to: "m_1", again: 1, taken_up: true } },
        done: [],
      },
      answer: { do: [{ key: "react", do: "agent.react", with: { turn: "turn_1", emoji: "⏳" } }] },
    },
    {
      name: "a turn nothing asked for, a card's round, is passed by",
      view: {
        about: { slot: "maker", working: "⏳", taken: "👍" }, by: "working",
        heard: { topic: "agent.turn.started", data: { slot: "maker", turn: "turn_1", kind: "task" } },
        done: [],
      },
      answer: { end: "on" },
    },
    {
      name: "an emoji set to none is not put on",
      view: {
        about: { slot: "maker", working: "⏳", taken: "" }, by: "taken",
        heard: { topic: "agent.turn.queued", data: { slot: "maker", turn: "turn_1", reply_to: "m_1" } },
        done: [],
      },
      answer: { end: "on" },
    },
    {
      name: "waits while it reacts, and ends once it has, however that went",
      view: {
        about: { slot: "maker", working: "⏳", taken: "👍" }, by: "working",
        heard: { topic: "agent.turn.started", data: { slot: "maker", turn: "turn_1", reply_to: "m_1" } },
        done: [{ key: "react", do: "agent.react", status: "failed", why: "the channel is archived" }],
      },
      answer: { end: "on" },
    },
    {
      name: "a turn handed to it from an agent that was stopped moves the taken emoji from that agent to it",
      view: {
        about: { slot: "second", working: "⏳", taken: "👍" }, by: "handed",
        heard: { topic: "agent.turn.handed", data: { slot: "second", turn: "turn_1", from: "maker", kind: "message", reply_to: "m_1" } },
        done: [],
      },
      answer: {
        do: [
          { key: "unmarked", do: "agent.react", with: { turn: "turn_1", emoji: "👍", off: true, from: "maker" } },
          { key: "react", do: "agent.react", with: { turn: "turn_1", emoji: "👍" } },
        ],
      },
    },
    {
      name: "a handed turn waits while either is in hand, and ends once both are done, however they went",
      view: {
        about: { slot: "second", working: "⏳", taken: "👍" }, by: "handed",
        heard: { topic: "agent.turn.handed", data: { slot: "second", turn: "turn_1", from: "maker", kind: "message", reply_to: "m_1" } },
        done: [
          { key: "unmarked", do: "agent.react", status: "failed", why: "maker put nothing there" },
          { key: "react", do: "agent.react", status: "ok" },
        ],
      },
      answer: { end: "on" },
    },
    {
      name: "a handed turn that answers nothing, a card's round, is passed by",
      view: {
        about: { slot: "second", working: "⏳", taken: "👍" }, by: "handed",
        heard: { topic: "agent.turn.handed", data: { slot: "second", turn: "turn_1", from: "maker", kind: "task" } },
        done: [],
      },
      answer: { end: "on" },
    },
    {
      name: "applied, it waits to hear its agent's turns",
      view: { about: { slot: "maker", working: "⏳", taken: "👍" }, done: [] },
      answer: { end: "on" },
    },
  ],
};

// Which emoji what was heard calls for, and whether it is taken off.
// A turn handed to it takes the first agent's off (`from`) and puts its own on.
var CALLS = {
  taken: { setting: "taken", off: false },
  working: { setting: "working", off: false },
  done: { setting: "working", off: true },
  handed: { setting: "taken", off: false, moved: true },
};

function next(view) {
  var about = view.about || {};
  var calls = view.heard ? CALLS[view.by] : null;
  if (!calls) return { end: "on" };
  var data = view.heard.data || {};
  var emoji = about[calls.setting] || "";
  // Only what somebody asked it shows it: a turn of a card's round, a task, answers nothing.
  if (emoji === "" || !data.reply_to || !data.turn) return { end: "on" };
  var wanted = [];
  if (calls.moved && data.from) {
    wanted.push({ key: "unmarked", do: "agent.react", with: { turn: data.turn, emoji: emoji, off: true, from: data.from } });
  }
  var given = { turn: data.turn, emoji: emoji };
  if (calls.off) given.off = true;
  wanted.push({ key: "react", do: "agent.react", with: given });
  // Ends once each is done, however it went: one in hand is waited for.
  var done = view.done || [];
  var settled = 0;
  for (var i = 0; i < done.length; i++) {
    if (done[i].status !== "in hand" && (done[i].key === "react" || done[i].key === "unmarked")) settled++;
  }
  if (settled >= wanted.length) return { end: "on" };
  return { do: wanted };
}
