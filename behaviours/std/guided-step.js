// std/guided-step: one step of a guided process (`std/guided`), worked to its
// end. Its process calls it once for each step it comes to, handing it the
// step's row as it was read, and goes on as it says: to the next step, back
// to an earlier one, past an optional one, or to a stop.
//
// A step is worked in rounds. Each round the step's agent is asked in the
// words of `guided.md`, in a conversation of the step's own, with what the
// last round's checks found and what a person asked for. As its turn ends,
// the checks its row names are run, each a fixed thing with a sentence for
// each way it fails (`file`: the file the row names is there, and was changed
// since the step was given to its agent to work). A round whose
// checks fail goes back to the agent with their sentences, up to the row's
// most (`rounds`, the process's where it says none).
//
// An agent outside the factory may work a step as any may: told in its box,
// waited for as long as `waits` says and reminded once before that runs out
// (`agent.task` with `external`). A step whose row `ends` on a page or a file
// (`page:<id>`, `file:<path>`) tells its agent in its box and goes on as that is
// changed, with no answer asked of the agent (card 1421).
//
// Before a step whose checks pass is gated, whatever a person wrote in the process's channel since the step began
// (or since it was last judged) is handed to its agent to judge (`guided/heard.md`, card 1487): it answers them
// (`ANSWERED`), works the step again with their words (`AGAIN`), or goes on at their word (`ON`), and the gate waits
// for that. Its row's `judges_words` set off turns this off; it is on where the row says nothing.
//
// When the rounds run out, the person is asked what to do, in every mode: try
// again, skip an optional step, go back, or stop. A step whose checks pass is
// gated as the project's mode says: under `guided` a person presses each gate;
// under `autopilot` a gate passes as its checks pass, but a step that spends,
// publishes or deletes (`asks`) still waits for a person. A press is a choice
// of a `decide` block in the process's channel, for people only, so no agent
// approves its own work: Approve, Changes asked (their words are the next
// round's), Skip, Back to an earlier step, or Stop. Only Approve approves:
// words with no choice leave the gate standing, and are handed to the step's
// agent to judge (`guided/asked.md`), which answers them or works the step
// again with them, and never passes it.
//
// One run of a blueprint makes at most 256 decisions. A step whose rounds and
// presses would come near that ends saying `again`, with what it was given
// back, and its process calls it once more where it was.
//
//   mw apply std/guided-step --project shop --param row=… --param step='{…}' --param channel=shop

var meta = {
  name: "std/guided-step",
  version: 2,
  description: "One step of a guided process, worked in rounds by its agent, checked, and gated as the project's mode says.",
  takes: [
    { name: "project", label: "Project", kind: "text", says: "The project whose process this is." },
    { name: "process", label: "Process", kind: "text", default: "", says: "What the process is called, as its agent and its gates say it." },
    { name: "row", label: "Row", kind: "text", says: "The step's row, by its id: what the process knows the step by." },
    { name: "step", label: "Step", kind: "table", says: "The step's row as it was read: `title`, `learn`, `who`, `checks`, `file`, `sections`, `milestones`, `ends`, `gate`, `asks`, `optional`, `rounds`, `judges_words`." },
    { name: "place", label: "Place", kind: "number", default: 1, says: "Where the step stands among the process's steps, from 1." },
    { name: "of", label: "Total steps", kind: "number", default: 1, says: "How many steps the process has." },
    { name: "earlier", label: "Earlier steps", kind: "list", default: [], says: "The steps before this one, each its `id` and `title`: those a person may go back to." },
    { name: "channel", label: "Channel", kind: "text", default: "", says: "The channel its gates and questions are asked in; the project's where none is named." },
    { name: "agent", label: "Agent", kind: "text", default: "", says: "The agent that works the step where its row names none: an agent by its name, or `role:<role>`." },
    { name: "mode", label: "Gate mode", choices: ["", "guided", "autopilot"], kind: "text", default: "", says: "How its gate is pressed, where it is not the project's mode (`run-mode`), which is read at each gate: `guided`, a person presses each gate; `autopilot`, a gate passes as its checks pass. It asks more people than the project's mode and never fewer: under the project's `guided` a person presses, whatever it says. Under the project's `agent` or `direct` it stops at its gate." },
    { name: "rounds", label: "Rounds", kind: "number", default: 3, says: "How many rounds a step is given where its row says none." },
    { name: "within", label: "Time limit", kind: "text", default: "", says: "How long one round's turn may take, as `30m`; as long as it takes where none is said. An external agent is waited for the least of this and `waits`." },
    { name: "waits", label: "How long to wait", kind: "text", default: "1d", says: "How long an external agent, or a step that ends on a page or a file, is waited for in one round, as `1d`; it is reminded once before that runs out." },
    { name: "reasons", label: "Reasons", kind: "list", default: [], says: "What the checks found last, where the step is worked again after `again`." },
    { name: "changes", label: "Changes", kind: "text", default: "", says: "What a person asked for last, where the step is worked again after `again`." },
    { name: "fuel", label: "Fuel", kind: "number", default: 0, says: "How much one call of a model may spend in its check (`sim`); the engine's usual where none is said." },
  ],
  does: ["text.put", "agent.task", "inbox.tell", "fs.read", "channel.post", "channel.said", "rows.read", "sections.checked", "tickets.checked", "team.checked", "sim.check"],
  holds: ["agents", "channels", "records", "projects"],
  ends: ["next", "back", "skip", "stop", "again"],
  cases: [
    {
      name: "the step's agent is asked in its words first",
      view: { about: about({}), instance: { id: "in_s1" }, done: [] },
      answer: { do: [asksOf(1, "", "")] },
    },
    {
      name: "asked, the agent works the step in a conversation of the step's own",
      view: { about: about({}), instance: { id: "in_s1" }, done: [ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" })] },
      answer: { do: [asksOf(1, "", ""), wasOf(1), turnOf(1)] },
    },
    {
      name: "a file the step names that is not there goes back to the agent with why",
      view: {
        about: about({}), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: false }),
        ],
      },
      answer: { do: [
        asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1),
        asksOf(2, "- `spec.md` is not there: the step is to make it.", ""),
      ] },
    },
    {
      name: "a file that was there before and is as it was goes back to the agent with why",
      view: {
        about: about({}), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: true, content: "# Last month", written: 5 }),
          ended("turn-1", "agent.task", { available: true, reply: "Done." }), ended("file-1", "fs.read", { exists: true, content: "# Last month", written: 5 }),
        ],
      },
      answer: { do: [
        asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1),
        asksOf(2, "- `spec.md` was not changed: it is as it was before the step was worked.", ""),
      ] },
    },
    {
      name: "a section the step's row asks for that its file has not got goes back to the agent with why",
      view: {
        about: about({ step: { checks: ["sections"], sections: ["Purpose"] } }), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
          ended("sections-1", "sections.checked", { passed: false, reasons: ["it has no section `Purpose`: add a heading `## Purpose` and what it says"] }),
        ],
      },
      answer: { do: [
        asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1),
        { key: "sections-1", must: true, do: "sections.checked", with: { content: "# Spec", required: ["Purpose"] } },
        asksOf(2, "- It has no section `Purpose`: add a heading `## Purpose` and what it says.", ""),
      ] },
    },
    {
      name: "a step that ends on a page tells its agent and waits for the page, listening first",
      view: { about: about({ agent: "scribe", step: { checks: [], ends: "page:@-topics-7" } }), instance: { id: "in_s1" }, done: [ended("asks-1", "text.put", { text: "Write it." })] },
      answer: { do: [
        { key: "asks-1", must: true, do: "text.put", with: { parts: [{ from: "guided.md", with: {
          process: "Brief", place: 2, of: 3, step: "Spec", learn: "Write the spec.", file: [{ from: "guided/file.md", with: { file: "spec.md" } }],
          reasons: [], changes: [],
        } }] } },
        { key: "made-1", must: true, do: "wait", with: { event: "topic.revised", where: "event.data.record == '@-topics-7'", timeout: "1d" } },
        { key: "told-1", must: true, do: "inbox.tell", with: { to: "agent:scribe", says: "Write it.", why: "guided", about: "r2:1" } },
      ] },
    },
    {
      name: "a model's check spends what its process was told one call may",
      view: {
        about: about({ fuel: 90000000, step: { checks: ["sim"] } }), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "var meta = {};" }),
        ],
      },
      answer: { do: [
        asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1),
        { key: "sim-1", must: true, do: "sim.check", with: { source: "var meta = {};", fuel: 90000000 } },
      ] },
    },
    {
      name: "under autopilot a step whose checks pass goes on to the next with no press",
      view: {
        about: about({}), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
          ended("heard-1", "channel.said", { said: [], last: "" }), ended("mode-1", "rows.read", { rows: [] }),
        ],
      },
      answer: { end: "next", said: { went: "next", rounds: 1, pressed: false, reasons: [] } },
    },
    {
      name: "under guided a step whose checks pass waits for a person's press in the channel",
      view: {
        about: about({ mode: "guided" }), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
          ended("heard-1", "channel.said", { said: [], last: "" }),
        ],
      },
      answer: { do: [asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1), heardOf(1, "")].concat(gateOf(1, "Done.", false)) },
    },
    {
      name: "under autopilot a step that publishes still waits for a person",
      view: {
        about: about({ step: { asks: "publish" } }), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
          ended("heard-1", "channel.said", { said: [], last: "" }), ended("mode-1", "rows.read", { rows: [] }),
        ],
      },
      answer: { do: [asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1), heardOf(1, ""), modeRead(1)].concat(gateOf(1, "Done.", true)) },
    },
    {
      name: "what a person wrote while the step was worked is handed to its agent to judge before its gate",
      view: {
        about: about({}), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
          ended("heard-1", "channel.said", { said: [{ id: "m1", author: "user:ada", name: "Ada", body: "make it azure" }], last: "m1" }),
        ],
      },
      answer: { do: [
        asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1), heardOf(1, ""),
        { key: "judging-1", must: true, do: "text.put", with: { parts: [{ from: "guided/heard.md", with: {
          process: "Brief", place: 2, of: 3, step: "Spec", said: "> Ada: make it azure",
        } }] } },
      ] },
    },
    {
      name: "an agent that acts on what was said works the step again in the person's words, and the gate waits",
      view: {
        about: about({}), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
          ended("heard-1", "channel.said", { said: [{ id: "m1", author: "user:ada", name: "Ada", body: "make it azure" }], last: "m1" }),
          ended("judging-1", "text.put", { text: "Judge it." }),
          ended("judged-1", "agent.task", { available: true, reply: "AGAIN\nI will make it azure." }),
          ended("answer-1", "channel.post", { id: "m2" }),
        ],
      },
      answer: { do: [
        asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1), heardOf(1, ""),
        { key: "judging-1", must: true, do: "text.put", with: { parts: [{ from: "guided/heard.md", with: {
          process: "Brief", place: 2, of: 3, step: "Spec", said: "> Ada: make it azure",
        } }] } },
        judgedOf(1),
        { key: "answer-1", must: true, do: "channel.post", with: { channel: "shop", body: "Brief, step 2 of 3: **Spec**: I will make it azure." } },
        asksOf(2, "", "Ada: make it azure"),
      ] },
    },
    {
      name: "an agent that answered what was said lets the gate pass, and what is said after is judged next",
      view: {
        about: about({}), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
          ended("heard-1", "channel.said", { said: [{ id: "m1", author: "user:ada", name: "Ada", body: "is it blue?" }], last: "m1" }),
          ended("judging-1", "text.put", { text: "Judge it." }),
          ended("judged-1", "agent.task", { available: true, reply: "ANSWERED\nIt is blue." }),
          ended("answer-1", "channel.post", { id: "m2" }), ended("mode-1", "rows.read", { rows: [] }),
        ],
      },
      answer: { end: "next", said: { went: "next", rounds: 1, pressed: false, reasons: [], judged: ["answered"] } },
    },
    {
      name: "a step whose row says not to judge what was said reads nothing of the channel",
      view: {
        about: about({ step: { judges_words: false } }), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }), ended("mode-1", "rows.read", { rows: [] }),
        ],
      },
      answer: { end: "next", said: { went: "next", rounds: 1, pressed: false, reasons: [] } },
    },
    {
      name: "a press of Back to an earlier step goes back to it",
      view: { about: about({ mode: "guided" }), instance: { id: "in_s1" }, done: gated().concat([saidOf(1, 7, { id: "msg-1", choice: "Back to Purpose", by: "user:ada" })]) },
      answer: { end: "back", said: { went: "back", to: "r1", rounds: 1, pressed: true, reasons: [] } },
    },
    {
      name: "Approve pressed by a person on its own message passes the step",
      view: { about: about({ mode: "guided" }), instance: { id: "in_s1" }, done: gated().concat([saidOf(1, 7, { id: "msg-1", choice: "Approve", by: "user:ada" })]) },
      answer: { end: "next", said: { went: "next", rounds: 1, pressed: true, reasons: [] } },
    },
    {
      name: "an answer to a block of the same name in another message passes nothing, and the gate goes on waiting",
      view: { about: about({ mode: "guided" }), instance: { id: "in_s1" }, done: gated().concat([saidOf(1, 7, { id: "msg-9", choice: "Approve", by: "user:ada" })]) },
      answer: { do: [asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1), heardOf(1, "")].concat(gateOf(1, "Done.", false), [waitOf(1, 2, 7)]) },
    },
    {
      name: "what an agent says on it passes nothing",
      view: { about: about({ mode: "guided" }), instance: { id: "in_s1" }, done: gated().concat([saidOf(1, 7, { id: "msg-1", choice: null, comment: "It reads well.", by: "agent:scribe" })]) },
      answer: { do: [asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1), heardOf(1, "")].concat(gateOf(1, "Done.", false), [waitOf(1, 2, 7)]) },
    },
    {
      name: "a person's words with no choice are handed to the step's agent to judge, and the gate stands",
      view: { about: about({ mode: "guided" }), instance: { id: "in_s1" }, done: gated().concat([saidOf(1, 7, { id: "msg-1", choice: null, comment: "Not yet: it has no prices.", by: "user:ada", by_name: "Ada" })]) },
      answer: { do: [asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1), heardOf(1, "")].concat(gateOf(1, "Done.", false), [wordedOf()]) },
    },
    {
      name: "a process handed autopilot is still asked of a person where its project is guided",
      view: {
        about: about({}), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
          ended("heard-1", "channel.said", { said: [], last: "" }), ended("mode-1", "rows.read", { rows: [{ mode: "guided" }] }),
        ],
      },
      answer: { do: [asksOf(1, "", ""), wasOf(1), turnOf(1), fileOf(1), heardOf(1, ""), modeRead(1)].concat(gateOf(1, "Done.", false)) },
    },
  ],
};

// What a case is shown of its settings: a second step of three that writes `spec.md`.
function about(more) {
  var given = {
    project: "shop", process: "Brief", row: "r2", place: 2, of: 3, channel: "shop", agent: "role:writer", mode: "autopilot",
    rounds: 3, within: "30m", waits: "1d", reasons: [], changes: "", earlier: [{ id: "r1", title: "Purpose" }],
    step: { title: "Spec", learn: "Write the spec.", checks: ["file"], file: "spec.md", gate: true, asks: "", optional: false, rounds: 0 },
  };
  for (var key in more) {
    if (key === "step") for (var cell in more.step) given.step[cell] = more.step[cell];
    else given[key] = more[key];
  }
  return given;
}
function ended(key, does, output) {
  return { key: key, do: does, status: "ended", output: output };
}
function asksOf(round, reasons, changes) {
  return { key: "asks-" + round, must: true, do: "text.put", with: { parts: [{ from: "guided.md", with: {
    process: "Brief", place: 2, of: 3, step: "Spec", learn: "Write the spec.",
    file: [{ from: "guided/file.md", with: { file: "spec.md" } }],
    reasons: reasons ? [{ from: "guided/reasons.md", with: { round: round, reasons: reasons } }] : [],
    changes: changes ? [{ from: "guided/changes.md", with: { changes: changes } }] : [],
  } }] } };
}
function turnOf(round) {
  return { key: "turn-" + round, do: "agent.task", with: {
    slot: "", role: "writer", prompt: "Write it.", if_available: true, asking: "guided-in_s1-" + round, within: "30m",
    thread: "guided:in_s1", external: true, waits: "1d", work: "work step 2 of 3 of Brief, Spec",
  } };
}
function heardOf(round, after) {
  return { key: "heard-" + round, do: "channel.said", with: after ? { channel: "shop", after: after } : { channel: "shop" } };
}
function judgedOf(round) {
  return { key: "judged-" + round, do: "agent.task", with: {
    slot: "", role: "writer", prompt: "Judge it.", if_available: true, asking: "guided-in_s1-judged-" + round, within: "30m",
    thread: "guided:in_s1", external: true, waits: "1d", work: "judge what was said at step 2 of 3 of Brief, Spec",
  } };
}
function wasOf(round) {
  return { key: "was-" + round, must: true, do: "fs.read", with: { path: "spec.md", missing_ok: true } };
}
function fileOf(round) {
  return { key: "file-" + round, must: true, do: "fs.read", with: { path: "spec.md", missing_ok: true } };
}
function modeRead(round) {
  return { key: "mode-" + round, do: "rows.read", with: { project: "shop", collection: "run-mode" } };
}
// The waits of a gate after its first, each held to the message it said and begun just after the one before.
function waitOf(nth, again, seq) {
  return { key: "wait-" + nth + "-" + again, must: true, do: "wait", with: {
    event: "channel.decided", after: { in: "shop", seq: seq },
    where: "event.data.block == 'g-in_s1-" + nth + "' && starts_with(event.data.by ?? '', 'user:') && event.data.id == 'msg-1'",
  } };
}
function saidOf(nth, seq, data) {
  return ended("wait-" + nth, "wait", { timed_out: false, place: { in: "shop", seq: seq }, event: { data: data } });
}
function gated() {
  return [
    ended("asks-1", "text.put", { text: "Write it." }), ended("was-1", "fs.read", { exists: false, content: "" }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
    ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
    ended("heard-1", "channel.said", { said: [], last: "" }),
    ended("gate-1", "channel.post", { id: "msg-1" }),
  ];
}
function wordedOf() {
  return { key: "judging-g1-1", must: true, do: "text.put", with: { parts: [{ from: "guided/asked.md", with: {
    process: "Brief", place: 2, of: 3, step: "Spec", said: "> Ada: Not yet: it has no prices.",
  } }] } };
}
function gateOf(nth, reply, asked) {
  var why = asked ? " It publishes, so it waits for a person whatever the mode." : "";
  return [
    { key: "wait-" + nth, must: true, do: "wait", with: { event: "channel.decided", where: "event.data.block == 'g-in_s1-" + nth + "' && starts_with(event.data.by ?? '', 'user:')" } },
    { key: "gate-" + nth, must: true, do: "channel.post", with: { channel: "shop", body:
      "Brief, step 2 of 3: **Spec** passed its checks in round 1." + why + "\n\n> " + reply + "\n\nApprove it, or choose Changes asked and say what to change.\n\n" +
      "```decide\nApprove | Changes asked | Back to Purpose | Stop\nname: g-in_s1-" + nth + "\nwho: people\n```" } },
  ];
}

var WAIT = {};

// The project's mode, as its rows say it where it has any (`run-mode`); `autopilot` where it has none. Guided where any
// of them says so: a row added beside the project's never has fewer people asked (decision 0047).
function modeOf(read) {
  var rows = read && !read.failed ? read.rows || [] : [];
  if (rows.some(function (row) { return row.mode === "guided"; })) return "guided";
  var mode = rows.length ? rows[0].mode : "";
  return ["autopilot", "agent", "direct"].indexOf(mode) >= 0 ? mode : "autopilot";
}

// The mode a gate is pressed under: what the process was handed (`own`), which asks more people than its project's does
// and never fewer (decision 0047). `read` gives the project's, and is asked only where what was handed leaves it open.
function modeUnder(own, read) {
  if (own === "guided") return own;
  var mode = modeOf(read());
  return mode === "guided" ? mode : own || mode;
}

// What has been decided so far, a step at a time: each decided again in every answer, and the next only once the
// one before it has ended.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.count = (view.done || []).length;
  this.decided = [];
}
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, must: true, do: does, with: given });
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};
// One that may fail, its failure read as what it says: `{ failed: why }`.
Steps.prototype.tried = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given });
  var one = this.done[key];
  if (!one || one.status === "in hand") throw WAIT;
  if (one.status === "ended") return one.output || {};
  return { failed: one.why || "it failed" };
};
// Two decided together, the second begun once the first is: a wait listening before what it waits for is said.
Steps.prototype.both = function (first, second) {
  this.decided.push(first, second);
  var a = this.done[first.key], b = this.done[second.key];
  if (!a || a.status !== "ended" || !b || b.status !== "ended") throw WAIT;
  return a.output || {};
};

// The most decisions a run makes (`behaviour::MOST_DECIDED`), and how near a step comes before it hands the rest on.
var HANDED_ON_AT = 200;

// What each check means, given the step's row and what was read for it; each a sentence a way it fails.
var CHECKS = ["file", "sections", "tickets", "team", "sim"];

// What a step that waits for a person whatever the mode does, as its gate says it.
var DOES = { spend: "spends", publish: "publishes", "delete": "deletes" };

function list(value) {
  if (Array.isArray(value)) return value;
  if (typeof value === "string" && value.trim()) return value.split(",").map(function (one) { return one.trim(); });
  return [];
}

// Who works the step: its row's `who`, else the process's agent; `role:<role>` asks one of a role.
function worker(step, about) {
  var who = (step.who || about.agent || "").trim();
  if (who.indexOf("role:") === 0) return { slot: "", role: who.slice(5) };
  if (who.indexOf("agent:") === 0) return { slot: who.slice(6) };
  return { slot: who };
}

function said(text) {
  return (text || "").trim().split("\n").slice(0, 12).join("\n> ");
}

// What a step that ends on something made, not on its agent's answer, waits for (`ends`), its agent being one
// outside the factory, told in its box: `page:<id>`, the page
// revised; `file:<path>`, the file of the project changed. Nothing where its row says neither.
function endsOn(said) {
  var text = (said || "").trim();
  if (text.indexOf("page:") === 0 && text.length > 5) return { what: "page", id: text.slice(5), event: "topic.revised", where: "event.data.record == '" + text.slice(5) + "'" };
  if (text.indexOf("file:") === 0 && text.length > 5) return { what: "file", id: text.slice(5), event: "project.file.changed", where: "event.data.path == '" + text.slice(5) + "'" };
  return null;
}

// A round that ends on something made: its agent told in its box, and the page or the file waited for, the wait
// listening before the telling. Read as a turn: available where what it waited for came, with nothing to reply.
function made(s, step, about, who, prompt, round) {
  var on = endsOn(step.ends);
  if (!who.slot) return { available: false, why: "A step that ends on a page or a file names its agent in its row's `who`, by its name." };
  var wait = { key: "made-" + round, must: true, do: "wait", with: { event: on.event, where: on.where, timeout: about.waits || "1d" } };
  // Told in its box: an agent outside the factory has one; one the factory starts has none, and is asked by a turn.
  var tell = { key: "told-" + round, must: true, do: "inbox.tell", with: {
    to: "agent:" + who.slot, says: prompt, why: "guided", about: (about.row || "") + ":" + round,
  } };
  var heard = s.both(wait, tell);
  if (heard.timed_out) return { failed: "Nothing changed " + (on.what === "page" ? "the page `" : "`") + on.id + (on.what === "page" ? "`" : "`") + " within " + (about.waits || "1d") + ", the time the step waits." };
  return { available: true, reply: "The " + on.what + " `" + on.id + "` was changed." };
}

// The checks the row names, run on what the round left: the sentence of each way it failed, none where it passed.
// What each means is Rust with a table of cases (`crates/deciding`, `checked`); a file is read once a round for all.
function checked(s, step, about, round, was) {
  var reasons = [];
  var read = null, stale = false;
  function file(check) {
    if (!step.file) {
      reasons.push("The step checks `" + check + "` of its file and names none: say which in its row's `file`.");
      return null;
    }
    if (!read) read = s.need("file-" + round, "fs.read", { path: step.file, missing_ok: true });
    if (!read.exists) {
      reasons.push("`" + step.file + "` is not there: the step is to make it.");
      return null;
    }
    // One that was there before passes nothing by being there: what is checked is this step's work.
    if (was && was.exists && was.written === read.written && was.content === read.content) {
      if (!stale) reasons.push("`" + step.file + "` was not changed: it is as it was before the step was worked.");
      stale = true;
      return null;
    }
    return read.content || "";
  }
  function said(key, does, given) {
    var came = s.need(key + "-" + round, does, given);
    (came.reasons || []).forEach(function (one) { reasons.push(sentence(one)); });
  }
  var seen = {};
  list(step.checks).forEach(function (check) {
    if (seen[check]) return;
    seen[check] = true;
    var content;
    if (check === "file") {
      file(check);
    } else if (check === "sections") {
      content = file(check);
      if (content !== null) said("sections", "sections.checked", { content: content, required: list(step.sections) });
    } else if (check === "tickets") {
      content = file(check);
      if (content !== null) said("tickets", "tickets.checked", { content: content, milestones: list(step.milestones) });
    } else if (check === "sim") {
      // A simulation's model: it keeps to the contract, run headless (`sim.check`, `visuals.md`).
      content = file(check);
      // As much as its process was told one call may spend (card 1489), so a model need not be cheap at its first steps.
      if (content !== null) said("sim", "sim.check", about.fuel > 0 ? { source: content, fuel: about.fuel } : { source: content });
    } else if (check === "team") {
      // A project with no fleet has neither table: that it has no team is what the check says.
      var agents = s.tried("agents-" + round, "rows.read", { project: about.project, collection: "agents" });
      var stages = s.tried("stages-" + round, "rows.read", { project: about.project, collection: "stages" });
      if (agents.failed || stages.failed) {
        reasons.push("The project has no team to check: give it a fleet, whose `agents` and `stages` say who does what.");
        return;
      }
      said("team", "team.checked", { agents: agents.rows || [], columns: stages.rows || [] });
    } else {
      reasons.push("The step names a check `" + check + "`, which is none here: " + CHECKS.join(", ") + ".");
    }
  });
  return reasons;
}

// Whether a check of the step's reads its file.
function reads(step) {
  return !!step.file && list(step.checks).some(function (check) { return check !== "team" && CHECKS.indexOf(check) >= 0; });
}

// A check's words as a sentence: begun with a capital and ended with a stop.
function sentence(words) {
  var text = (words || "").trim();
  if (!text) return text;
  text = text.charAt(0).toUpperCase() + text.slice(1);
  return /[.!?]$/.test(text) ? text : text + ".";
}

// A question only a person answers, by pressing one of its choices (decision 0047): a `decide` block of a message of the
// run's own. The press is listened for before it is asked for; what is heard is held to that message, so a block of the
// same name in another message answers nothing; and it is held to a person, whatever the message says of who may.
// Words with no choice answer nothing either: they are handed back as they are said (`said`), or passed over (`pressed`),
// and the question stands. The same in `std/guided-step`, `std/milestone` and `std/simulate`, held so by a test.
function Gate(s, nth, name, channel, body, choices) {
  this.s = s;
  this.nth = nth;
  this.choices = choices;
  this.channel = channel;
  this.heard = 0;
  this.where = "event.data.block == '" + name + "' && starts_with(event.data.by ?? '', 'user:')";
  this.wait = { key: "wait-" + nth, must: true, do: "wait", with: { event: "channel.decided", where: this.where } };
  this.post = { key: "gate-" + nth, must: true, do: "channel.post", with: {
    channel: channel, body: body + "\n\n```decide\n" + choices.join(" | ") + "\nname: " + name + "\nwho: people\n```",
  } };
}
// What a person says of it next: `choice`, one of those it offers, with their `comment`; or `comment` alone.
Gate.prototype.said = function () {
  for (;;) {
    var out;
    if (!this.heard) {
      out = this.s.both(this.wait, this.post);
      this.id = (this.s.done[this.post.key].output || {}).id || "";
    } else {
      var next = { event: "channel.decided", where: this.where + " && event.data.id == '" + this.id + "'" };
      if (this.place) next.after = this.place;
      out = this.s.need("wait-" + this.nth + "-" + (this.heard + 1), "wait", next);
    }
    this.heard++;
    this.place = out.place;
    var data = (out.event || {}).data || {};
    if (!this.id || data.id !== this.id || String(data.by || "").indexOf("user:") !== 0) continue;
    if (data.choice && this.choices.indexOf(data.choice) < 0) continue;
    if (data.choice || data.comment) return { choice: data.choice || "", comment: data.comment || "", who: data.by_name || "Somebody" };
  }
};
// Says once, under it, that words alone leave it as it was.
Gate.prototype.stands = function () {
  if (this.told) return;
  this.told = true;
  this.s.tried("stands-" + this.nth, "channel.post", {
    channel: this.channel, thread: this.id, body: "This still waits: words alone choose nothing. Choose one of: " + this.choices.join(", ") + ".",
  });
};
// The choice a person presses, whatever is written before it.
Gate.prototype.pressed = function () {
  for (;;) {
    var said = this.said();
    if (said.choice) return said;
    this.stands();
  }
};

// What a person answers a gate with: a choice; or, of words alone that its agent works the step again with, those words
// as changes asked, `worded` by nobody's press.
function answered(gate, judge) {
  for (;;) {
    var said = gate.said();
    if (said.choice) return said;
    if (judge(gate, said) === "again") return { choice: "Changes asked", comment: said.who + ": " + said.comment.trim(), worded: true };
  }
}

// What a press says to do, as the step ends or goes on.
function went(choice, comment, about) {
  var earlier = about.earlier || [];
  for (var i = 0; i < earlier.length; i++) {
    if (choice === "Back to " + earlier[i].title) return { went: "back", to: earlier[i].id };
  }
  if (choice === "Skip") return { went: "skip" };
  if (choice === "Stop") return { went: "stop" };
  if (choice === "Changes asked" || choice === "Try again") return { went: "again", changes: comment };
  if (choice === "Approve") return { went: "next" };
  // A gate answers with a choice it offers: anything else passes nothing.
  return { went: "stop" };
}

// The choices a gate offers: the earlier steps the last twelve, so that a block has at most sixteen.
function backs(about) {
  return (about.earlier || []).slice(-12).map(function (one) { return "Back to " + one.title; });
}

function ending(how, rounds, pressed, reasons, judged) {
  var said = { went: how.went, rounds: rounds, pressed: pressed, reasons: reasons };
  if (how.to) said.to = how.to;
  if (how.changes) said.changes = how.changes;
  if (judged && judged.length) said.judged = judged;
  return { end: how.went, said: said };
}

// Whether what a person writes while the step is worked is judged before its gate: yes where its row says nothing.
function judges(step) {
  return step.judges_words !== false;
}

// What the agent judged of what was said, by the word its answer begins with, and the rest of its answer: anything
// it did not judge as asked is taken as answered, so the gate goes on as it would have.
function verdictOf(reply) {
  var text = (reply || "").trim();
  var first = (text.split(/\s/)[0] || "").replace(/[^A-Za-z]/g, "").toLowerCase();
  var word = ["answered", "again", "on"].indexOf(first) >= 0 ? first : "answered";
  var rest = word === first ? text.slice(text.split(/\s/)[0].length).trim() : text;
  return { word: word, rest: rest };
}

// What people said, as the agent is shown it (`> Ada: …`) and as the step's changes say it (`Ada: …`).
function saidLines(said, quoted) {
  return said.map(function (one) { return (quoted ? "> " : "") + (one.name || one.author || "Somebody") + ": " + (one.body || "").trim(); }).join("\n");
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var step = about.step || {};
  var me = (view.instance || {}).id || "step";
  var most = step.rounds > 0 ? step.rounds : about.rounds > 0 ? about.rounds : 3;
  var title = step.title || "the step";
  var where = (about.process ? about.process + ", " : "") + "step " + about.place + " of " + about.of + ": **" + title + "**";
  var who = worker(step, about);
  var ends = endsOn(step.ends);
  try {
    var reasons = list(about.reasons);
    var changes = about.changes || "";
    var tries = 0;
    var was = null;
    var gates = 0;
    var pressed = false;
    // The message of the channel read last for what people said, and what the agent judged each time (card 1487).
    var seen = "";
    var judged = [];
    var talk = about.channel || about.project;
    // What the step's agent makes of what people said, in the words of `from`: answered, or worked again with it.
    var made_of = function (key, from, words) {
      var judging = s.need("judging-" + key, "text.put", { parts: [{ from: from, with: {
        process: about.process || "", place: about.place, of: about.of, step: title, said: saidLines(words, true),
      } }] });
      var verdict = s.tried("judged-" + key, "agent.task", {
        slot: who.slot, role: who.role, prompt: judging.text, if_available: true, asking: "guided-" + me + "-judged-" + key,
        within: about.within || "", thread: "guided:" + me, external: true, waits: about.waits || "1d",
        work: "judge what was said at step " + about.place + " of " + about.of + (about.process ? " of " + about.process : "") + ", " + title,
      });
      var made = verdictOf(verdict.failed || !verdict.available ? "" : verdict.reply);
      judged.push(made.word);
      return made;
    };
    // What its agent makes of words said at a gate with no choice: `again`, or the gate stands.
    var judge = function (gate, said) {
      if (!judges(step)) return gate.stands();
      var key = "g" + gate.nth + "-" + gate.heard;
      var made = made_of(key, "guided/asked.md", [{ name: said.who, body: said.comment }]);
      if (made.word !== "again" && !made.rest) return gate.stands();
      s.need("answer-" + key, "channel.post", { channel: talk, body: where + ": " + (made.rest ? made.rest + "\n\n" : "") +
        (made.word === "again" ? "It is worked again with what was said, and asked afresh after." : "The question still waits for one of its choices.") });
      return made.word;
    };
    for (var round = 1; ; round++) {
      if (s.count >= HANDED_ON_AT) return ending({ went: "again", changes: changes }, round - 1, pressed, reasons);
      var asks = s.need("asks-" + round, "text.put", { parts: [{ from: "guided.md", with: {
        process: about.process || "", place: about.place, of: about.of, step: title, learn: step.learn || "",
        file: step.file ? [{ from: "guided/file.md", with: { file: step.file } }] : [],
        reasons: reasons.length ? [{ from: "guided/reasons.md", with: { round: round, reasons: "- " + reasons.join("\n- ") } }] : [],
        changes: changes ? [{ from: "guided/changes.md", with: { changes: changes } }] : [],
      } }] });
      // Its file as it stands before it is worked, and again where a person asked for changes: what its checks hold it to
      // have changed since. A round given for another check's sake need not write it again. One asked by version 1 read none.
      if (!tries) was = reads(step) && (s.done["was-" + round] || !s.done["turn-" + round]) ? s.need("was-" + round, "fs.read", { path: step.file, missing_ok: true }) : null;
      var turn = ends ? made(s, step, about, who, asks.text, round) : s.tried("turn-" + round, "agent.task", {
        slot: who.slot, role: who.role, prompt: asks.text, if_available: true, asking: "guided-" + me + "-" + round,
        within: about.within || "", thread: "guided:" + me, external: true, waits: about.waits || "1d",
        work: "work step " + about.place + " of " + about.of + (about.process ? " of " + about.process : "") + ", " + title,
      });
      tries++;
      if (turn.failed) reasons = [turn.failed];
      else if (!turn.available) reasons = [turn.why || "No agent could be asked to work the step: name one in its row's `who`, or give the project one of the role."];
      else reasons = checked(s, step, about, round, was);
      var asked = !!DOES[step.asks];
      if (!reasons.length && judges(step)) {
        // What people wrote since the step began, or since it was last judged, is judged before the gate.
        var heard = s.tried("heard-" + round, "channel.said", seen ? { channel: talk, after: seen } : { channel: talk });
        var words = heard.failed ? [] : heard.said || [];
        seen = heard.last || seen;
        if (words.length) {
          var judgedNow = made_of(round, "guided/heard.md", words);
          if (judgedNow.rest) s.need("answer-" + round, "channel.post", { channel: talk, body: where + ": " + judgedNow.rest });
          if (judgedNow.word === "again") {
            // Acted on: the step is worked again with their words, and its gate waits for that round's checks.
            changes = saidLines(words, false);
            tries = 0;
            continue;
          }
        }
      }
      if (!reasons.length) {
        // The project's mode, read again at each gate: a mode changed while the step was worked holds from here.
        var mode = modeUnder(about.mode, function () { return s.tried("mode-" + round, "rows.read", { project: about.project, collection: "run-mode" }); });
        if (mode === "agent" || mode === "direct") return ending({ went: "stop" }, round, pressed, ["The project's mode is now `" + mode + "`, so no guided process works its steps."], judged);
        if ((mode !== "guided" || step.gate === false) && !asked) return ending({ went: "next" }, round, pressed, reasons, judged);
        gates++;
        var why = asked && mode !== "guided" ? " It " + DOES[step.asks] + ", so it waits for a person whatever the mode." : "";
        var body = (about.process ? about.process + ", " : "") + "step " + about.place + " of " + about.of + ": **" + title +
          "** passed its checks in round " + round + "." + why + "\n\n> " + said(turn.reply) + "\n\nApprove it, or choose Changes asked and say what to change.";
        var choices = ["Approve", "Changes asked"].concat(step.optional ? ["Skip"] : [], backs(about), ["Stop"]);
        var press = answered(new Gate(s, gates, "g-" + me + "-" + gates, talk, body, choices), judge);
        pressed = pressed || !press.worded;
        var how = went(press.choice, press.comment, about);
        if (how.went !== "again") return ending(how, round, pressed, reasons, judged);
        changes = how.changes || "";
        reasons = [];
        tries = 0;
        continue;
      }
      changes = "";
      if (tries < most) continue;
      // The rounds ran out: asked of a person in every mode, rather than the process failing.
      gates++;
      var out = where + " did not pass its checks in " + tries + " rounds:\n\n- " + reasons.join("\n- ") +
        "\n\nChoose Try again and say what to do differently, or choose what the process does.";
      var asked2 = ["Try again"].concat(step.optional ? ["Skip"] : [], backs(about), ["Stop"]);
      var choice = answered(new Gate(s, gates, "g-" + me + "-" + gates, talk, out, asked2), judge);
      pressed = pressed || !choice.worded;
      var then = went(choice.choice, choice.comment, about);
      if (then.went !== "again") return ending(then, round, pressed, reasons, judged);
      changes = then.changes || "";
      tries = 0;
    }
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
