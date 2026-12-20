// std/proposal: how one card is to be done, said before anybody does it.
//
// One stands for each card for as long as the card is in the column its
// stage plans (`does: plan` in a fleet's `stages`). An agent of the stage's
// role is given the card and reads it (`std/proposal-round`), and asks
// what it needs to know (its question is put on the card, and what
// somebody then says there is the answer); proposes how the fleet would do
// it (kept on the card as its plan, and the card goes on where its stage
// says, or waits for a person to accept it); or leaves it, having been
// told of something that changes nothing.
//
// The same agent has the card throughout, in one conversation, and is told
// when the card's words are changed, when something is said on it, and
// when it is sent back to this column with what was wrong (a move said late
// as the daemon came back is the card coming, and no sending back: 7): so many times
// and no more (`rounds`), after which the card is left for a person. Moved
// out of the column, the card is somebody else's, and this ends. Who has
// the card and whether it may be put to them again is `agent.round`'s.
//
// What the blueprint of the same name did (`blueprints/std/proposal.bp`,
// version 5), as a blueprint: each of the text's handlers is one of what it
// hears, under the same name, and its steps are decided one after another
// under the steps' names. What it keeps is what the text kept.

var meta = {
  name: "std/proposal",
  version: 7,
  description: "Has an agent say how a card would be done, for somebody to accept, before anybody does it.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project it works in." },
    { name: "item", label: "Card", kind: "text", sentence: "The card's id." },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where to report; nowhere if empty." },
    {
      name: "agent", label: "Agent", kind: "text", default: "",
      sentence: "Which agent. If empty, the one the card is given to if it is an agent's, and else whichever of the role the stage's `picks` says; every round after is that one's.",
    },
    { name: "role", label: "Role", kind: "text", default: "architect", sentence: "The role whose agents plan." },
    {
      name: "after_restart", label: "After restart", choices: ["", "again", "leave"], kind: "text", default: "again",
      sentence: "What becomes of what an agent had in hand here when the daemon is stopped and started again: `again`, it goes on; `leave`, it is left where it is for a person, and the channel says why.",
    },
    {
      name: "restarts", label: "Restarts", kind: "number", default: 3,
      sentence: "How many times at most the daemon may be started again in the middle of the same piece of work before it is left for a person, whatever `after_restart` says.",
    },
    { name: "picks", label: "How to choose an agent", choices: ["", "first", "turn", "least", "rank"], kind: "text", default: "first", sentence: "Which of the role's agents it is, of those with as little in hand as each other: `first`, `turn`, `least` or `rank`." },
    { name: "from", label: "Starting point", kind: "text", default: "backlog", sentence: "The column whose cards are planned: where the card is while this lives." },
    {
      name: "to", label: "Destination", kind: "text", default: "",
      sentence: "The column a card goes to when it has a plan. With none it stays where it is, for a person to accept the plan by moving it on.",
    },
    { name: "rounds", label: "Rounds", kind: "number", default: 8, sentence: "How many times its agent is told of the card before it is left for a person." },
    { name: "note", label: "Note", kind: "text", default: "", sentence: "What was said as the card was moved here, when it was sent back: its agent is told." },
    {
      name: "hands", label: "Hand on the planned card", kind: "flag", default: true,
      sentence: "With a plan, the card is handed on by whoever planned it, to `to`. Its stage says otherwise where it has more to do with a planned card first, and then hands the card on itself.",
    },
    {
      name: "told", label: "Instructions", kind: "text",
      default: "Read the card. If something you need in order to say how it would be done is missing, ask for it: one question, in a sentence or two, and nothing else. Otherwise say how the fleet would do it: the pieces of work there are, in the order they would be done, what each one waits on, and how one would know the whole is done. Write it for whoever will do the work and whoever will look it over; they are shown it with the card.\n",
      sentence: "What its agent is told of how a card is planned, beside what its row of the fleet's agents says.",
    },
  ],
  // One round at a time: a round asks an agent, and what is said on the
  // card while it does is for the round after.
  one_at_a_time: true,
  hears: [
    { name: "first", on: "instance.active", scope: "own" },
    { name: "carried", on: "instance.active", scope: "own" },
    { name: "changed", on: "board.item.updated", where: { id: "${params.item}" } },
    { name: "said", on: "record.commented", where: { id: "${params.item}" } },
    { name: "moved", on: "board.item.moved", where: { id: "${params.item}" } },
    { name: "removed", on: "board.item.removed", where: { id: "${params.item}" } },
  ],
  does: ["agent.round", "channel.post"],
  holds: ["board", "channels", "agents", "blueprints"],
  ends: ["on"],
  cases: [
    {
      name: "its card moved out of the column ends it",
      view: {
        about: { item: "shop-1", from: "backlog", channel: "" }, kept: { begun: true, open: true, rounds: 1 }, by: "moved",
        heard: { topic: "board.item.moved", data: { to: "ready" } }, done: [],
      },
      answer: { do: [{ key: "gone", do: "stop", with: {}, must: true }] },
    },
    {
      name: "a move into its column said late is the card coming, which began it, and no sending back",
      view: {
        about: { project: "shop", item: "shop-1", from: "draft", channel: "c1" },
        kept: { begun: true, open: true, rounds: 1, next: "a1", whom: "a1" }, by: "moved",
        heard: { topic: "board.item.moved", seq: 9, data: { from: "done", to: "draft", late: true } }, done: [],
      },
      answer: { end: "on" },
    },
    {
      name: "a card gone round as often as it may is left for a person",
      view: {
        about: { project: "shop", item: "shop-1", from: "backlog", channel: "c1" },
        kept: { begun: true, open: false, rounds: 8, whom: "a1" }, by: "moved",
        heard: { topic: "board.item.moved", data: { to: "backlog" } }, done: [],
      },
      answer: { do: [{ key: "enough", do: "channel.post", with: {
        channel: "c1", body: "shop-1 has been put to a1 8 times, which is as often as it may be: it is left in backlog for a person.",
      }, must: true }] },
    },
  ],
};

var WAIT = {};

// What it keeps, where it has kept nothing yet: as the text began.
var KEPT = { begun: false, rounds: 0, agent: "", next: "", its: "agent:", open: false, whom: "its agent" };

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has settled.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.list = view.done || [];
  this.decided = [];
}
// A step the text does not let fail: what it gave, once it has ended. Where
// it fails, so does the run, as the text's did.
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given, must: true });
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};
// A step the text lets fail: what became of it, once it has settled.
Steps.prototype.may = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given });
  var one = this.done[key];
  if (!one || one.status === "in hand") throw WAIT;
  return one;
};
// Whether the step `key` is decided where a text's `when` asked whether it
// was to be done, as what is kept stood then: as it was, where the run has
// gone past it, and as `holds` says where this is as far as it has come.
// What is kept is as it is now, and a step before may have changed it.
Steps.prototype.when = function (key, holds) {
  var at = this.decided.length;
  return at < this.list.length ? this.list[at].key === key : !!holds;
};

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

function kept(view) {
  var now = {};
  var held = view.kept || {};
  for (var name in KEPT) now[name] = or(held[name], KEPT[name]);
  return now;
}

// One round: the card put to its agent, by the word of the event that
// brought it there (`round-<seq>`), so that stopped as it asks its agent
// it finds the turn it asked for. What it came to is counted.
function round(s, about, state, heard, given, counts) {
  var asked = {
    project: about.project, item: about.item, channel: about.channel, agent: given.agent, role: about.role,
    picks: about.picks, after_restart: about.after_restart, restarts: about.restarts, from: about.from, to: about.to,
    hands: about.hands, told: about.told, asking: "round-" + heard.seq, why: given.why,
  };
  if (given.note !== undefined) asked.note = given.note;
  var came = s.may("round", "call", { blueprint: "std/proposal-round", with: asked });
  if (!counts && came.status !== "ended") return;
  var counted = s.need("counted", "agent.round", {
    had: state.rounds, most: about.rounds, took: or((came.output || {}).agent, null), has: state.agent, named: about.agent,
  });
  s.need("kept", "set", {
    rounds: counted.rounds, agent: counted.agent, next: counted.next, its: counted.its, open: counted.open,
    whom: counted.whom,
  });
}

// Whether what was heard is for the handler it was heard by, as the text's
// `when` said.
function heeds(view, state) {
  var heard = view.heard || {};
  var data = heard.data || {};
  var own = (heard.source || {}).instance === (view.instance || {}).id;
  switch (view.by) {
    case "first": return own && !state.begun;
    case "carried": return own && state.begun;
    case "changed": return state.open && truthy(data.reworded) && (heard.source || {}).actor != state.its;
    case "said": return state.open && or(data.by, "") != state.its;
    case "moved": return state.begun;
    default: return true;
  }
}

// `null`, `false`, `0`, `""`, `[]` and `{}` are false, as a text's `when` has them.
function truthy(value) {
  if (Array.isArray(value)) return value.length > 0;
  if (value !== null && typeof value === "object") return Object.keys(value).length > 0;
  return !!value;
}

// The card was moved. Out of the column, it is somebody else's now and
// this ends; back into it, sent back from where its plan was looked at,
// its agent is told what was said as it was moved; gone round as often
// as it may, it is left for a person.
function moved(s, about, state, heard) {
  var data = heard.data || {};
  var here = data.to == about.from;
  // Said late, as the daemon came back, a move into the column is the card
  // coming: what began this, when the stage looked at its column before the
  // move was said (card 629). A card sent back is said as it is moved.
  if (here && truthy(data.late)) return;
  if (!here) s.need("gone", "stop", {});
  if (s.when("round", here && state.rounds > 0 && truthy(state.open))) {
    round(s, about, state, heard, { agent: state.next, why: "back", note: or(data.note, "") }, false);
  }
  var whom = state.whom, rounds = state.rounds;
  if (about.channel != "" && s.when("enough", here && !truthy(state.open))) {
    s.need("enough", "channel.post", {
      channel: about.channel,
      body: about.item + " has been put to " + whom + " " + rounds + " times, which is as often as it may be: it is left in " +
        about.from + " for a person.",
    });
  }
  if (s.when("leaves", here && !truthy(state.open))) {
    s.need("leaves", "emit", {
      topic: "card.left", card: about.item, project: about.project,
      why: "it has been put to " + whom + " " + rounds + " times, which is as often as it may be",
    });
  }
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var heard = view.heard || {};
  var state = kept(view);
  try {
    // Applied again where it stands, it takes what it is now told where
    // it is: what it keeps of its rounds is said again (`carried`).
    if (!heard.topic) {
      if (state.begun) s.need("carry", "set", { begun: true, open: true });
      return { end: "on" };
    }
    // What its `when` said, as the run began.
    if (s.list.length === 0 && !heeds(view, state)) return { end: "on" };
    var data = heard.data || {};
    switch (view.by) {
      case "first":
        // From here it hears everything that becomes of its card.
        s.need("begun", "set", { begun: true, open: true });
        round(s, about, state, heard, { agent: about.agent, why: "came", note: about.note }, true);
        break;
      case "carried":
        // Carried over: how many rounds there may be may be another
        // number. Nothing is counted.
        var counted = s.need("counted", "agent.round", {
          had: state.rounds, most: about.rounds, counts: false, has: state.agent, named: about.agent,
        });
        s.need("kept", "set", { next: counted.next, its: counted.its, open: counted.open, whom: counted.whom });
        break;
      case "changed":
        round(s, about, state, heard, { agent: state.next, why: "changed" }, true);
        break;
      case "said":
        // The answer to what it asked, or a word on what it proposed.
        round(s, about, state, heard, { agent: state.next, why: "said", note: or(data.body, "") }, true);
        break;
      case "moved":
        moved(s, about, state, heard);
        break;
      case "removed":
        // Taken off the board, there is nothing to plan.
        s.need("gone", "stop", {});
        break;
    }
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
