// std/proposal-round: one round of a proposal, a card put to its agent
// once, for a turn (`std/turn`).
//
// The agent reads the card and either asks what it needs to know, says how
// the card would be done, or leaves it as it is. What it asks is said of
// the card for the board's cards to put on it (`std/cards`); what it
// proposes is kept on the card as its plan and the card is moved on, where
// its stage says to, or stays for a person to accept; or, where its stage
// has more to do with a planned card first (`hands`), that it has a plan
// is said for the stage, which hands it on. Every round of one card is one
// conversation, so the agent that began with it is the one that goes on.
//
// What the blueprint of the same name did
// (`blueprints/std/proposal-round.bp`, version 7), as a blueprint: its
// steps decided one after another under their names, asking in the text's
// words (`prompts/proposal-round.md`), and its turn asked by the word it is
// handed (`asking`), so a round stopped as it asks its agent finds the
// turn it asked for.

var meta = {
  name: "std/proposal-round",
  // 9: it requires each topic it says of whoever applies it, by its name, so a key without one is refused as it is
  // applied and not first as its agent asks or plans (card 1573). What it does is 8's.
  version: 9,
  description: "One round of a card's proposal: its agent asks what it needs to know, says how the card would be done, or leaves it as it is.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project it works in." },
    { name: "item", label: "Card", kind: "text", sentence: "The card's id." },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where it reports; nowhere if empty." },
    { name: "agent", label: "Agent", kind: "text", default: "", sentence: "Which agent; the role's, if empty." },
    { name: "role", label: "Role", kind: "text", default: "architect", sentence: "Whose agent plans it." },
    { name: "picks", label: "How to choose an agent", choices: ["", "first", "turn", "least", "rank"], kind: "text", default: "first", sentence: "How it is picked: `first`, `turn`, `least` or `rank`." },
    { name: "after_restart", label: "After restart", choices: ["", "again", "leave"], kind: "text", default: "again", sentence: "After a stop in its turn: `again` or `leave`." },
    { name: "restarts", label: "Restarts", kind: "number", default: 3, sentence: "Turns begun again, at most." },
    { name: "from", label: "Starting point", kind: "text", default: "backlog", sentence: "Where the card is planned." },
    { name: "to", label: "Destination", kind: "text", default: "", sentence: "Where it goes planned; stays, if empty." },
    { name: "told", label: "Instructions", kind: "text", default: "", sentence: "What the agent is told besides." },
    {
      name: "why", label: "What brought the card here", choices: ["new", "changed", "said", "back", "came"], kind: "text", default: "new",
      sentence: "What brought the card to its agent: `new`, `changed`, `said`, `back`, or `came` (new where nothing was said as it came, and sent back where something was).",
    },
    { name: "note", label: "Note", kind: "text", default: "", sentence: "What was said, for `said` and `back`." },
    {
      name: "asking", label: "Card round", kind: "text", default: "",
      sentence: "Which round of the card this is, in a word of whatever asks for it that it says for this round and for no other: a round the daemon was stopped in as it asked its agent finds the turn it asked for.",
    },
    {
      name: "hands", label: "Hand on the planned card", kind: "flag", default: true,
      sentence: "With a plan, the card is handed on from here, to `to`. Not where its stage has more to do with a planned card first: then that it has a plan is said for its stage (`stage.came`), which hands the card on.",
    },
  ],
  does: ["board.get", "text.put", "channel.post", "board.update", "board.move"],
  holds: ["board", "channels", "agents", "blueprints"],
  requires: ["emit:card.asked", "emit:card.planned", "emit:stage.came"],
  ends: ["on"],
  cases: [
    {
      name: "a card no longer where it is planned is put to nobody",
      view: {
        about: { project: "shop", item: "shop-1", channel: "", agent: "", role: "architect", picks: "first", after_restart: "again", restarts: 3, from: "backlog", to: "", told: "", why: "new", note: "", asking: "", hands: true },
        done: [{ key: "card", do: "board.get", status: "ended", output: { status: "ready" } }],
      },
      answer: { end: "on", said: { agent: "", decision: "" } },
    },
    {
      name: "what it asks is said of the card",
      view: {
        about: { project: "shop", item: "shop-1", channel: "", agent: "", role: "architect", picks: "first", after_restart: "again", restarts: 3, from: "backlog", to: "", told: "", why: "new", note: "", asking: "", hands: true },
        done: [
          { key: "card", do: "board.get", status: "ended", output: { status: "backlog", title: "Cart", body: "", more: {} } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Plan it." } },
          { key: "put", do: "call", status: "ended", output: { came: "asks", there: true, slot: "a1", question: "Which?", decision: "ask" } },
        ],
      },
      answer: { do: [
        { key: "card", do: "board.get", with: { id: "shop-1" }, must: true },
        { key: "asks", do: "text.put", with: { parts: [
          { from: "proposal-round.md", with: {
            why: [
              { if: true, from: "proposal-round/new.md" }, { if: false, from: "proposal-round/changed.md" },
              { if: false, from: "proposal-round/back-said.md" }, { if: false, from: "proposal-round/back.md" },
              { if: false, from: "proposal-round/new.md" }, { if: false, from: "proposal-round/back-said.md" },
              { if: false, from: "proposal-round/said.md" },
            ],
            note: "", item: "shop-1", title: "Cart", body: "", planned: [{ if: null, from: "proposal-round/planned.md" }],
            plan: "", told: "",
          } },
          "\n",
        ] }, must: true },
        { key: "put", do: "call", with: { blueprint: "std/turn", as: "turn-shop-1", with: {
          project: "shop", item: "shop-1", channel: "", agent: "", role: "architect", picks: "first", after_restart: "again",
          restarts: 3, asking: "", thread: "plan", ends: ["propose=on", "ask=asks", "leave=left"], prompt: "Plan it.",
          stays: "in backlog",
        } }, must: true },
        { key: "asked", do: "emit", with: { topic: "card.asked", card: "shop-1", project: "shop", asker: "a1", question: "Which?" }, must: true },
      ] },
    },
  ],
};

var WAIT = {};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has ended. Where
// one fails, so does the run, as the text's did.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given, must: true });
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

// What it is asked, in the text's words: what brought the card to it; what
// was said, where anything was; the card; and what it last said of it,
// where it said anything.
function asking(about, card) {
  var why = about.why, said = about.note != "";
  var plan = or((card.more || {}).plan, null);
  return {
    parts: [
      {
        from: "proposal-round.md",
        with: {
          why: [
            { if: why == "new", from: "proposal-round/new.md" },
            { if: why == "changed", from: "proposal-round/changed.md" },
            { if: why == "back" && said, from: "proposal-round/back-said.md" },
            { if: why == "back" && !said, from: "proposal-round/back.md" },
            { if: why == "came" && !said, from: "proposal-round/new.md" },
            { if: why == "came" && said, from: "proposal-round/back-said.md" },
            { if: ["new", "changed", "back", "came"].indexOf(why) < 0, from: "proposal-round/said.md" },
          ],
          note: about.note,
          item: about.item,
          title: or(card.title, null),
          body: or(card.body, null),
          planned: [{ if: plan, from: "proposal-round/planned.md" }],
          plan: or(plan, ""),
          told: about.told,
        },
      },
      "\n",
    ],
  };
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var said = { end: "on", said: { agent: "", decision: "" } };
  try {
    var card = s.need("card", "board.get", { id: about.item });
    // Put to its agent for one turn, if it is still here to be planned.
    if (card.status != about.from) return said;
    var asks = s.need("asks", "text.put", asking(about, card));
    var put = s.need("put", "call", {
      blueprint: "std/turn", as: "turn-" + about.item,
      with: {
        project: about.project, item: about.item, channel: about.channel,
        // Whoever this was told, or else whoever the card is given to,
        // where that is an agent.
        agent: about.agent, role: about.role, picks: about.picks, after_restart: about.after_restart,
        restarts: about.restarts, asking: about.asking, thread: "plan", ends: ["propose=on", "ask=asks", "leave=left"],
        prompt: or(asks.text, null), stays: "in " + about.from,
      },
    });
    var slot = or(put.slot, null);
    said.said = { agent: or(slot, ""), decision: or(put.decision, "") };
    if (about.channel != "" && !put.there) {
      s.need("nobody", "channel.post", {
        channel: about.channel,
        body: about.item + ": no " + about.role + " is free to say how it would be done; it stays in " + about.from,
      });
    }
    // What it asked is said of the card, for the card's own to put on it.
    if (put.came == "asks") {
      s.need("asked", "emit", {
        topic: "card.asked", card: about.item, project: about.project, asker: slot, question: or(put.question, null),
      });
    }
    if (put.came != "on" || or(put.reply, null) == "") return said;
    // What it proposed is kept on the card as its plan, and said of the
    // card, so that its history names who planned it.
    s.need("planned", "board.update", { id: about.item, fields: { plan: or(put.reply, null) } });
    var planned = "planned by " + or(slot, "");
    s.need("said", "emit", { topic: "card.planned", card: about.item, project: about.project, agent: slot, waits: about.to == "" });
    if (about.to != "" && about.hands) s.need("on", "board.move", { id: about.item, to: about.to, note: planned });
    if (about.to == "" && about.channel != "") {
      s.need("waits", "channel.post", {
        channel: about.channel,
        body: about.item + ": " + or(slot, "") + " has said how it would be done; the plan is on the card. Move the card on to accept it, or say on the card what should be otherwise.",
      });
    }
    if (!about.hands) {
      // Where its stage hands the card on, that the card has a plan is
      // said for the stage to hear, with what is said as it goes on.
      s.need("planned_here", "emit", {
        topic: "stage.came", card: about.item, project: about.project, stage: about.from, came: "on", says: planned,
        hands: true,
      });
    }
    return said;
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
