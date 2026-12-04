// std/feature-round: one round of a feature's planning, put to its agent
// once.
//
// The agent reads the feature and asks what it needs to know, says how it
// would be built, or leaves it as it is. What it asks is kept on the
// feature as its question; what it proposes, as its plan, and the feature
// then waits where a plan is accepted. Every round of one feature is one
// conversation, so the agent that began with it is the one that goes on.
//
// A feature that gathers cards on the board already (`gathers`, or a
// label) has them shown to its agent with it, each as it stands. What a
// label comes to is written into `gathers` until the feature has a plan,
// so that the plan and whoever accepts it speak of the same cards. Which
// cards those are, and how they are shown, is `tickets.named`'s.
//
// What the blueprint of the same name did (`blueprints/std/feature-round.bp`,
// version 4), as a blueprint: its steps decided one after another under
// their names, asking in the text's words (`prompts/feature-round.md`).
// Beside the text, its agent is asked by the word it is handed (`asking`),
// so that a round stopped as it asks its agent finds the turn it asked
// for; the text's failed there, and its feature was never planned.

var meta = {
  name: "std/feature-round",
  version: 5,
  description: "One round of a feature's planning: its agent asks what it needs to know, says how it would be built, or leaves it as it is.",
  takes: [
    { name: "project", kind: "text", sentence: "The project it works in." },
    { name: "id", kind: "text", sentence: "The feature's id." },
    { name: "agent", kind: "text", default: "", sentence: "Which agent; the role's, if empty." },
    { name: "role", kind: "text", default: "architect", sentence: "Whose agent plans it." },
    { name: "picks", kind: "text", default: "first", sentence: "How it is picked: `first`, `turn`, `least` or `rank`." },
    { name: "channel", kind: "text", default: "", sentence: "Where it reports; nowhere if empty." },
    { name: "at", kind: "text", default: "backlog", sentence: "Where a feature is planned." },
    { name: "planned", kind: "text", default: "planned", sentence: "Where it waits with a plan." },
    { name: "told", kind: "text", default: "", sentence: "What the agent is told besides." },
    {
      name: "why", kind: "text", default: "new",
      sentence: "What brought the feature to its agent: `new`, `changed` (what it asks was changed), `said` (something was said on it) or `back` (it was sent back).",
    },
    { name: "note", kind: "text", default: "", sentence: "What was said, for `said`." },
    {
      name: "asking", kind: "text", default: "",
      sentence: "Which round of the feature this is, in a word of whatever asks for it that it says for this round and for no other (`std/feature` says the event that brought the feature to its agent): a round the daemon was stopped in as it asked its agent finds the turn it asked for, and the agent is not asked twice or left unasked. Left empty, such a round fails, as the text's did.",
    },
  ],
  does: ["record.get", "rows.read", "tickets.named", "record.update", "text.put", "agent.task", "channel.post"],
  holds: ["records", "channels", "agents"],
  ends: ["on"],
  cases: [
    {
      name: "a feature no longer where it is planned is put to nobody",
      view: {
        about: { project: "shop", id: "shop-features-1", agent: "", role: "architect", picks: "first", channel: "", at: "backlog", planned: "planned", told: "", why: "new", note: "" },
        done: [
          { key: "now", do: "record.get", status: "ended", output: { data: { status: "building", title: "Cart" } } },
          { key: "board", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "named", do: "tickets.named", status: "ended", output: { fix: false, count: 0 } },
        ],
      },
      answer: { end: "on", said: { agent: "", decision: "" } },
    },
  ],
};

var WAIT = {};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has settled.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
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

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

// `null`, `false`, `0`, `""`, `[]` and `{}` are false, as a text's `when` has them.
function truthy(value) {
  if (Array.isArray(value)) return value.length > 0;
  if (value !== null && typeof value === "object") return Object.keys(value).length > 0;
  return !!value;
}

// What it is asked, in the text's words: what brought the feature to it;
// what was said, where anything was; the feature; the cards it gathers,
// where it gathers any; and what it last said of it, where it said anything.
function asking(about, data, named) {
  var why = about.why;
  var gathers = named.count > 0;
  return {
    parts: [
      {
        from: "feature-round.md",
        with: {
          why: [
            { if: why == "new", from: "feature-round/new.md" },
            { if: why == "changed", from: "feature-round/changed.md" },
            { if: why == "back", from: "feature-round/back.md" },
            { if: ["new", "changed", "back"].indexOf(why) < 0, from: "feature-round/said.md" },
          ],
          note: about.note,
          id: about.id,
          title: or(data.title, null),
          body: or(data.body, ""),
          gathers: [
            { if: gathers, from: "feature-round/gathers.md", with: { cards: or(named.shown, null) } },
            { if: gathers, say: "\n\n" },
          ],
          planned: [{ if: or(data.plan, null), from: "feature-round/planned.md" }],
          plan: or(data.plan, ""),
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
  try {
    var data = s.need("now", "record.get", { id: about.id }).data || {};
    var board = s.may("board", "rows.read", { project: about.project, collection: "board" });
    var named = s.need("named", "tickets.named", {
      rows: or((board.output || {}).rows, []), ids: or(data.gathers, []), label: or(data.labelled, ""),
      fresh: or(data.plan, "") == "", over: "done",
    });
    if (truthy(named.fix)) {
      // What the label came to is written on the feature, so that the cards
      // it gathers are the same from here on.
      s.need("fixed", "record.update", { id: about.id, fields: { gathers: or(named.ids, null) } });
      s.need("gathered", "emit", {
        topic: "feature.gathered", record: about.id, project: about.project, count: or(named.count, null),
        cards: or(named.listed, null),
      });
    }
    var said = { end: "on", said: { agent: "", decision: "" } };
    // Put to its agent while it is where features are planned, or waits with a plan.
    if (data.status != about.at && data.status != about.planned) return said;
    var asks = s.need("asks", "text.put", asking(about, data, named));
    var task = {
      slot: about.agent, role: about.role, pick: about.picks, about: { feature: about.id, title: or(data.title, null) },
      if_available: true, thread: "feature:" + about.id, channel: about.channel, options: ["propose", "ask", "leave"],
      prompt: or(asks.text, null),
    };
    // Stopped as it asks its agent, it finds the turn it asked for.
    if (or(about.asking, "") !== "") task.asking = about.asking;
    var put = s.need("put", "agent.task", task);
    said.said = { agent: or(put.slot, ""), decision: or(put.decision, "") };
    if (about.channel != "" && !truthy(put.available)) {
      s.need("nobody", "channel.post", {
        channel: about.channel,
        body: about.id + ": no " + about.role + " is free to say how it would be built; it stays in " + about.at,
      });
    }
    var available = truthy(put.available);
    var reply = or(put.reply, null);
    if (available && put.decision == "ask") {
      // What it asked is kept on the feature, which waits for an answer;
      // one that chose to ask and said nothing has asked what is wanted.
      var question = reply != "" ? reply : "What is wanted here? (It chose to ask, and did not say what.)";
      s.need(reply != "" ? "asked" : "asked_nothing", "record.update", { id: about.id, fields: { question: question } });
      s.need("asking", "emit", {
        topic: "feature.asked", record: about.id, project: about.project, agent: or(put.slot, null), question: reply,
      });
    }
    if (available && ["ask", "leave"].indexOf(put.decision) < 0 && reply != "") {
      // What it proposed is kept as the feature's plan, and the feature
      // waits where a plan is accepted.
      s.need("planned", "record.update", { id: about.id, fields: { plan: reply, question: "", status: about.planned } });
      s.need("said", "emit", { topic: "feature.planned", record: about.id, project: about.project, agent: or(put.slot, null) });
      if (about.channel != "") {
        s.need("waits", "channel.post", {
          channel: about.channel,
          body: about.id + ": " + or(put.slot, "") + " has said how it would be built; the plan is on the feature, in " +
            about.planned + ". Move it on to accept it, or say on it what should be otherwise.",
        });
      }
    }
    return said;
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
