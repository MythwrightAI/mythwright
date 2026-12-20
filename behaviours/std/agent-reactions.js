// std/agent-reactions: what an agent was asked shows, by reactions of the
// agent's own, whether it is at work on it (card 1177), and, where it is
// told to, that it took it. As the turn begins, its ⏳ is put there; as
// the turn ends however it ends (answered, asked something back, failed,
// called off), the ⏳ is taken off. What a turn that failed or was called
// off says, it says as before: nothing of that is here.
//
// As a turn is queued for a message or a comment, the agent's `taken`
// emoji is put there and left: none since version 3 (card 1312, the
// owner's word: an agent does not thumb up every message it sees, its ⏳
// is enough); 👍 in versions 1 and 2.
//
// Which emoji, or none, are settings a person changes with no code, each
// heard the next time a turn is: an agent's own (`taken`, `working`, given
// to its instance: `mw apply --process <id> --param taken=👍`), else the
// factory's variables `reactions_taken` and `reactions_working` (`mw help
// activates`), else none taken and ⏳ working. Said empty, it is none.
//
// An agent's behaviour, as decision 0026 has it: every agent the factory
// starts activates it unless its slot says otherwise (`activates` of
// `std/agent`, `usual` the list that ships). Copy it, change it and load
// it under a name of your own (`mw blueprint load`), and name that in an
// agent's `activates` in its place.
//
// It decides nothing of whose a reaction is: `agent.react` puts the agent's
// own, credited to it, on what that agent's turn answers and nowhere else.
// A turn taken up by a daemon started again is said to begin again, and
// its ⏳ put again (which changes nothing where it is there); its end is
// heard whenever it comes, before or after a stop, so the ⏳ goes then.
//
// A turn still waiting for an agent that is stopped and hands what waits
// on (`hand_on`) is handed to another of its role: that one's taken emoji
// is put there in place of the first's, which is taken off (version 2,
// card 1204); with none taken, nothing is. It is heard by the agent that
// takes the turn: the first was stopped, and may hear nothing more.

var meta = {
  name: "std/agent-reactions",
  version: 3,
  description: "Marks what an agent was asked with its own reactions: ⏳ while it is at work on it, and what it takes only where it is told to.",
  takes: [
    { name: "slot", label: "Agent slot", kind: "text", sentence: "The agent whose turns these are, by its name." },
    {
      name: "working", label: "Reaction while working", kind: "text", optional: true,
      sentence: "What it puts on what it is at work on, and takes off when it is done; none, if empty. Not said, the factory's variable `reactions_working`, else ⏳.",
    },
    {
      name: "taken", label: "Reaction when accepted", kind: "text", optional: true,
      sentence: "What it puts on what it was asked as it takes it, and leaves there; none, if empty. Not said, the factory's variable `reactions_taken`, else none.",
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
      name: "told nothing, a turn taken puts nothing on what it was asked",
      view: {
        about: { slot: "maker" }, by: "taken",
        heard: { topic: "agent.turn.queued", data: { slot: "maker", turn: "turn_1", reply_to: "m_1" } },
        done: [],
      },
      answer: { end: "on" },
    },
    {
      name: "told nothing, a turn begun puts the hourglass on what it was asked",
      view: {
        about: { slot: "maker" }, by: "working",
        heard: { topic: "agent.turn.started", data: { slot: "maker", turn: "turn_1", reply_to: "m_1", kind: "message" } },
        done: [],
      },
      answer: { do: [{ key: "react", do: "agent.react", with: { turn: "turn_1", emoji: "⏳" } }] },
    },
    {
      name: "told nothing, a turn ended takes the hourglass off again",
      view: {
        about: { slot: "maker" }, by: "done",
        heard: { topic: "agent.turn.finished", data: { slot: "maker", turn: "turn_1", reply_to: "m_1", ok: true } },
        done: [],
      },
      answer: { do: [{ key: "react", do: "agent.react", with: { turn: "turn_1", emoji: "⏳", off: true } }] },
    },
    {
      name: "told nothing, a turn handed to it from an agent that was stopped moves nothing",
      view: {
        about: { slot: "second" }, by: "handed",
        heard: { topic: "agent.turn.handed", data: { slot: "second", turn: "turn_1", from: "maker", kind: "message", reply_to: "m_1" } },
        done: [],
      },
      answer: { end: "on" },
    },
    {
      name: "the factory's variables choose the emoji where the agent is told none of its own",
      view: {
        about: { slot: "maker" }, by: "taken", profile: { name: "", vars: { reactions_taken: "👀", reactions_working: "🔨" } },
        heard: { topic: "agent.turn.queued", data: { slot: "maker", turn: "turn_1", reply_to: "m_1" } },
        done: [],
      },
      answer: { do: [{ key: "react", do: "agent.react", with: { turn: "turn_1", emoji: "👀" } }] },
    },
    {
      name: "the factory's working variable is the emoji a turn begun puts on",
      view: {
        about: { slot: "maker" }, by: "working", profile: { name: "", vars: { reactions_working: "🔨" } },
        heard: { topic: "agent.turn.started", data: { slot: "maker", turn: "turn_1", reply_to: "m_1" } },
        done: [],
      },
      answer: { do: [{ key: "react", do: "agent.react", with: { turn: "turn_1", emoji: "🔨" } }] },
    },
    {
      name: "the agent's own emoji are chosen over the factory's, and its own none is none",
      view: {
        about: { slot: "maker", taken: "", working: "⏳" }, by: "taken", profile: { name: "", vars: { reactions_taken: "👀" } },
        heard: { topic: "agent.turn.queued", data: { slot: "maker", turn: "turn_1", reply_to: "m_1" } },
        done: [],
      },
      answer: { end: "on" },
    },
    {
      name: "a factory's variable that is no text is not an emoji, and the usual is put",
      view: {
        about: { slot: "maker" }, by: "working", profile: { name: "", vars: { reactions_working: 3 } },
        heard: { topic: "agent.turn.started", data: { slot: "maker", turn: "turn_1", reply_to: "m_1" } },
        done: [],
      },
      answer: { do: [{ key: "react", do: "agent.react", with: { turn: "turn_1", emoji: "⏳" } }] },
    },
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

// What each setting is where neither the agent nor the factory says.
var USUAL = { taken: "", working: "⏳" };

// Which emoji `setting` is: the agent's own where it was told one (empty
// for none), else the factory's variable `reactions_<setting>` where that
// is text, else the usual.
function chosen(view, setting) {
  var own = (view.about || {})[setting];
  if (typeof own === "string") return own;
  var vars = (view.profile || {}).vars || {};
  var factory = vars["reactions_" + setting];
  if (typeof factory === "string") return factory;
  return USUAL[setting];
}

// Which emoji what was heard calls for, and whether it is taken off.
// A turn handed to it takes the first agent's off (`from`) and puts its own on.
var CALLS = {
  taken: { setting: "taken", off: false },
  working: { setting: "working", off: false },
  done: { setting: "working", off: true },
  handed: { setting: "taken", off: false, moved: true },
};

function next(view) {
  var calls = view.heard ? CALLS[view.by] : null;
  if (!calls) return { end: "on" };
  var data = view.heard.data || {};
  var emoji = chosen(view, calls.setting);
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
