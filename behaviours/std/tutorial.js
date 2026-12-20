// std/tutorial: the tour the factory's conductor offers. It says each step
// in its channel, under the message it was offered from, waits for the
// person who took it to do that step for real (a `wait` on what is said
// as they do it, by them), checks it off and says the next: a line in a
// channel, a page, a table, a card on a board, and an agent brought in.
//
// Each step is decided one after another under its own name, so a run
// taken up after a stop goes on from the step it was at; each wait hears
// from where the one before it heard, so nothing done between two is
// missed. It runs as whoever took it, and asks nothing of them but what
// they do themselves.

var STEPS = [
  {
    key: "said", event: "channel.message", scope: "fleet",
    ask: "Say something in a channel: open any channel in the side panel and write a line.",
    done: "you said something in a channel",
  },
  {
    key: "page", event: "topic.revised", scope: "fleet",
    ask: "Write a page: New page in the side panel, give it a title and a line or two.",
    done: "you wrote a page",
  },
  {
    key: "table", event: "collection.ensured", scope: "fleet",
    ask: "Make a table in a project: open the project, then New table, with a field or two.",
    done: "you made a table",
  },
  {
    key: "card", event: "board.item.created", scope: "fleet",
    ask: "Add a card to a board: open a project's Board and add a card to its backlog.",
    done: "you added a card",
  },
  {
    key: "agent", event: "agent.slot.created", scope: "fleet",
    ask: "Bring in an agent: open Agents, then Add, and choose a program you have signed in to.",
    done: "you brought in an agent",
  },
];

var meta = {
  name: "std/tutorial",
  version: "1",
  description: "A tour of the factory: a channel, a page, a table, a board and an agent, each done for real by whoever takes it and checked off.",
  takes: [
    { name: "channel", label: "Channel", kind: "text", sentence: "The channel it speaks in: the factory's conductor's, where it was offered." },
    { name: "thread", label: "Thread", kind: "text", default: "", sentence: "The message it says each step under: the one it was offered from." },
    {
      name: "person", label: "Person", kind: "text", default: "",
      sentence: "Whoever took it, as an actor (`user:<id>`): each step is checked off as they do it. Nobody, and anybody's does.",
    },
  ],
  does: ["channel.post"],
  holds: ["channels", "projects", "records", "board", "agents"],
  ends: ["done"],
  cases: [
    {
      name: "it says the first step first",
      view: { about: { channel: "ch-1", thread: "msg-1", person: "user:ada" } },
      answer: { do: [{ key: "ask-0", do: "channel.post", must: true, with: {
        channel: "ch-1", thread: "msg-1", body: "Step 1 of 5. Say something in a channel: open any channel in the side panel and write a line.",
      } }] },
    },
    {
      name: "said, it waits for the person to do it, as them",
      view: {
        about: { channel: "ch-1", thread: "msg-1", person: "user:ada" },
        done: [{ key: "ask-0", do: "channel.post", status: "ended", output: { id: "msg-2" } }],
      },
      answer: { do: [
        { key: "ask-0", do: "channel.post", must: true, with: {
          channel: "ch-1", thread: "msg-1", body: "Step 1 of 5. Say something in a channel: open any channel in the side panel and write a line.",
        } },
        { key: "wait-0", do: "wait", must: true, with: {
          event: "channel.message", scope: "fleet", where: "event.source.actor == 'user:ada'",
        } },
      ] },
    },
    {
      name: "done, it is checked off and the next is said, heard from where the last was",
      view: {
        about: { channel: "ch-1", thread: "msg-1", person: "user:ada" },
        done: [
          { key: "ask-0", do: "channel.post", status: "ended", output: { id: "msg-2" } },
          { key: "wait-0", do: "wait", status: "ended", output: { timed_out: false, place: { in: "factory", seq: 9 } } },
          { key: "ask-1", do: "channel.post", status: "ended", output: { id: "msg-3" } },
        ],
      },
      answer: { do: [
        { key: "ask-0", do: "channel.post", must: true, with: {
          channel: "ch-1", thread: "msg-1", body: "Step 1 of 5. Say something in a channel: open any channel in the side panel and write a line.",
        } },
        { key: "wait-0", do: "wait", must: true, with: {
          event: "channel.message", scope: "fleet", where: "event.source.actor == 'user:ada'",
        } },
        { key: "ask-1", do: "channel.post", must: true, with: {
          channel: "ch-1", thread: "msg-1",
          body: "Done: you said something in a channel. Step 2 of 5. Write a page: New page in the side panel, give it a title and a line or two.",
        } },
        { key: "wait-1", do: "wait", must: true, with: {
          event: "topic.revised", scope: "fleet", where: "event.source.actor == 'user:ada'", after: { in: "factory", seq: 9 },
        } },
      ] },
    },
    {
      name: "with nobody said, what any person does is checked off",
      view: {
        about: { channel: "ch-1", thread: "", person: "" },
        done: [{ key: "ask-0", do: "channel.post", status: "ended", output: { id: "msg-2" } }],
      },
      answer: { do: [
        { key: "ask-0", do: "channel.post", must: true, with: {
          channel: "ch-1", body: "Step 1 of 5. Say something in a channel: open any channel in the side panel and write a line.",
        } },
        { key: "wait-0", do: "wait", must: true, with: {
          event: "channel.message", scope: "fleet", where: "starts_with(event.source.actor ?? '', 'user:')",
        } },
      ] },
    },
  ],
};

var WAIT = {};

function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
// A step the tour does not let fail: what it gave, once it has ended.
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given, must: true });
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};

// Whose doing is checked off: the person's, said as a test of `where`; a
// name that cannot be said in one is nobody's in particular.
function by(person) {
  if (person && /^[a-z]+:[A-Za-z0-9_.:-]+$/.test(person)) return "event.source.actor == '" + person + "'";
  return "starts_with(event.source.actor ?? '', 'user:')";
}

function said(about, body) {
  var post = { channel: about.channel, body: body };
  if (about.thread) post.thread = about.thread;
  return post;
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  try {
    var after = null;
    var before = "";
    for (var nth = 0; nth < STEPS.length; nth++) {
      var step = STEPS[nth];
      var asks = "Step " + (nth + 1) + " of " + STEPS.length + ". " + step.ask;
      s.need("ask-" + nth, "channel.post", said(about, before ? "Done: " + before + ". " + asks : asks));
      var wait = { event: step.event, scope: step.scope, where: by(about.person) };
      if (after) wait.after = after;
      var heard = s.need("wait-" + nth, "wait", wait);
      after = heard.place || null;
      before = step.done;
    }
    s.need("end", "channel.post", said(about,
      "Done: " + before + ". That is the tour: you have used a channel, a page, a table, a board and an agent. " +
      "Ask me here (`@conductor help`) for what I take."));
    return { end: "done", said: {} };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
