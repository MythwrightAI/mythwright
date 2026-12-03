// std/automations: what is done for a row of a table by itself. When a row
// is added, changed or comes to match, and meets conditions, somebody is
// told in their inbox or on their bell, something is said in a channel, a
// field of the row is set, or an agent is asked: a row of the project's
// `automations` says each.
//
// Applied for a project (as its first automation is made in the client, as
// whoever makes it, or by hand), it declares that table. Which automations
// are due is worked out where a row is written, in the write that keeps it
// (`automation.due` is said with the row or not at all), so a row that sets
// nothing off begins nothing here. What is due is done a thing after
// another, each by the factory's bot and within what whoever wrote the
// automation may do (`automation.do`), and what came of it is said
// (`automation.done`). A thing that cannot be done is said, and the next is
// done all the same.
//
//   mw apply std/automations --project shop --environment ''

var TABLE = {
  key: "table",
  do: "collection.ensure",
  with: {
    name: "automations",
    title: "Automations",
    description: "What is done by itself when a row of a table is added, changed or comes to match.",
    model: "automation",
    beside: "board",
    fields: {
      title: { type: "text", required: true },
      // The table whose rows it acts on, by its name.
      table: { type: "text", required: true },
      when: { type: "choice", of: ["matches", "added", "changed"] },
      // The conditions a row is to meet, as a view's filter has them, as JSON; empty for every row.
      if: { type: "text" },
      // What is done, in order, as JSON.
      then: { type: "text", required: true },
      on: { type: "flag" },
      // How many times it acts in an hour at most; 60 where it does not say.
      limit: { type: "number" },
      // Who wrote what it goes by, all of whom are to be let do it: the factory writes these.
      table_by: { type: "text", writer_of: "table", quiet: true, hidden: true },
      when_by: { type: "text", writer_of: "when", quiet: true, hidden: true },
      if_by: { type: "text", writer_of: "if", quiet: true, hidden: true },
      then_by: { type: "text", writer_of: "then", quiet: true, hidden: true },
    },
    views: { all: { kind: "table" } },
    history: {
      "record.created": "{actor} made it",
      "record.updated": "{actor} changed its {changed}",
      "record.removed": "{actor} deleted it",
    },
  },
};

var meta = {
  name: "std/automations",
  version: 1,
  description: "Does something by itself when a row of a table is added, changed or comes to match: tells somebody, says something in a channel, sets a field or asks an agent.",
  hears: [{ name: "due", on: "automation.due" }],
  does: ["collection.ensure", "automation.due", "automation.do", "automation.done", "agent.task"],
  holds: ["records", "projects", "agents", "channels"],
  ends: ["on"],
  cases: [
    {
      name: "declares the table as it is applied",
      view: { done: [] },
      answer: { do: [TABLE] },
    },
    {
      name: "asks what is due",
      view: { heard: heard(), done: [] },
      answer: { do: [due()] },
    },
    {
      name: "does each thing in turn, the next once the one before has ended",
      view: { heard: heard(), done: [asked([{ do: "tell" }, { do: "say" }])] },
      answer: { do: [due(), step(0)] },
    },
    {
      name: "goes on past a thing that could not be done, and says it",
      view: {
        heard: heard(),
        done: [
          asked([{ do: "tell" }, { do: "say" }]),
          { key: "step-0", do: "automation.do", status: "failed", why: "no such channel" },
          { key: "step-1", do: "automation.do", status: "ended", output: {} },
        ],
      },
      answer: { do: [due(), step(0), step(1), came("no such channel")] },
    },
    {
      name: "does nothing of one that may not act, and says why",
      view: { heard: heard(), done: [asked([], "the row was deleted")] },
      answer: { do: [due(), came("the row was deleted")] },
    },
    {
      name: "says nothing of one done already",
      view: { heard: heard(), done: [asked([], "it was done already")] },
      answer: { end: "on" },
    },
    {
      name: "asks an agent what it is asked, in a conversation of the automation's own",
      view: {
        heard: heard(),
        done: [
          asked([{ do: "ask" }]),
          { key: "step-0", do: "automation.do", status: "ended", output: { ask: { slot: "ada", prompt: "Look.", thread: "automation:shop-automations-1", channel: "shop" } } },
        ],
      },
      answer: {
        do: [
          due(),
          step(0),
          { key: "ask-0", do: "agent.task", with: { slot: "ada", prompt: "Look.", thread: "automation:shop-automations-1", channel: "shop", asking: "act_1 0" } },
        ],
      },
    },
    {
      name: "what came of it is said once, and then it rests",
      view: {
        heard: heard(),
        done: [
          asked([{ do: "tell" }]),
          { key: "step-0", do: "automation.do", status: "ended", output: {} },
          { key: "came", do: "automation.done", status: "ended", output: {} },
        ],
      },
      answer: { end: "on" },
    },
  ],
};

function heard() {
  return { topic: "automation.due", data: { act: "act_1", automation: "shop-automations-1", project: "shop", collection: "builds", record: "shop-builds-7" } };
}
function due() {
  return { key: "due", do: "automation.due", with: { act: "act_1", project: "shop" } };
}
function step(at) {
  return { key: "step-" + at, do: "automation.do", with: { act: "act_1", project: "shop", step: at } };
}
function came(said) {
  return { key: "came", do: "automation.done", with: { act: "act_1", project: "shop", came: said } };
}
function asked(steps, why) {
  return { key: "due", do: "automation.due", status: "ended", output: { steps: steps, why: why || "" } };
}

var WAIT = {};
var DONE = "it was done already";

function next(view) {
  var done = view.done || [];
  var decided = [];
  // What a decision came to, once it has ended or failed.
  function settled(one) {
    decided.push(one);
    for (var i = 0; i < done.length; i++) {
      if (done[i].key === one.key && done[i].status !== "in hand") return done[i];
    }
    throw WAIT;
  }
  function need(one) {
    var was = settled(one);
    if (was.status === "failed") {
      decided.push({ key: "failed-for", do: "fail", with: { message: "step `" + one.key + "` failed: " + (was.why || "") } });
      throw WAIT;
    }
    return was.output || {};
  }
  try {
    if (!view.heard) {
      need(TABLE);
      return { end: "on" };
    }
    var data = view.heard.data || {};
    var of = function (more) {
      var given = { act: data.act, project: data.project };
      for (var name in more) given[name] = more[name];
      return given;
    };
    var found = need({ key: "due", do: "automation.due", with: of({}) });
    if (found.why === DONE) return { end: "on" };
    var wrong = found.why ? [found.why] : [];
    var steps = found.steps || [];
    for (var at = 0; at < steps.length; at++) {
      var one = settled({ key: "step-" + at, do: "automation.do", with: of({ step: at }) });
      var ask = one.status === "ended" && (one.output || {}).ask;
      if (ask) {
        var given = { slot: ask.slot, prompt: ask.prompt, thread: ask.thread };
        if (ask.channel) given.channel = ask.channel;
        given.asking = data.act + " " + at;
        one = settled({ key: "ask-" + at, do: "agent.task", with: given });
      }
      if (one.status === "failed") wrong.push(one.why || "it could not be done");
    }
    need({ key: "came", do: "automation.done", with: of({ came: wrong.join("; ") }) });
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: decided };
    throw e;
  }
}
