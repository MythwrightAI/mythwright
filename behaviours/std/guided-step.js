// std/guided-step: one step of a guided process (`std/guided`), worked to its
// end. Its process calls it once for each step it comes to, handing it the
// step's row as it was read, and goes on as it says: to the next step, back
// to an earlier one, past an optional one, or to a stop.
//
// A step is worked in rounds. Each round the step's agent is asked in the
// words of `guided.md`, in a conversation of the step's own, with what the
// last round's checks found and what a person asked for. As its turn ends,
// the checks its row names are run, each a fixed thing with a sentence for
// each way it fails (`file`: the file the row names is there). A round whose
// checks fail goes back to the agent with their sentences, up to the row's
// most (`rounds`, the process's where it says none).
//
// An agent outside the factory may work a step as any may: told in its box,
// waited for as long as `waits` says and reminded once before that runs out
// (`agent.task` with `external`). A step whose row `ends` on a page or a file
// (`page:<id>`, `file:<path>`) tells its agent in its box and goes on as that is
// changed, with no answer asked of the agent (card 1421).
//
// When the rounds run out, the person is asked what to do, in every mode: try
// again, skip an optional step, go back, or stop. A step whose checks pass is
// gated as the project's mode says: under `guided` a person presses each gate;
// under `autopilot` a gate passes as its checks pass, but a step that spends,
// publishes or deletes (`asks`) still waits for a person. A press is a choice
// of a `decide` block in the process's channel, for people only, so no agent
// approves its own work: Approve, Changes asked (their words are the next
// round's), Skip, Back to an earlier step, or Stop.
//
// One run of a blueprint makes at most 256 decisions. A step whose rounds and
// presses would come near that ends saying `again`, with what it was given
// back, and its process calls it once more where it was.
//
//   mw apply std/guided-step --project shop --param row=… --param step='{…}' --param channel=shop

var meta = {
  name: "std/guided-step",
  version: 1,
  description: "One step of a guided process, worked in rounds by its agent, checked, and gated as the project's mode says.",
  takes: [
    { name: "project", kind: "text", says: "The project whose process this is." },
    { name: "process", kind: "text", default: "", says: "What the process is called, as its agent and its gates say it." },
    { name: "row", kind: "text", says: "The step's row, by its id: what the process knows the step by." },
    { name: "step", kind: "table", says: "The step's row as it was read: `title`, `learn`, `who`, `checks`, `file`, `sections`, `milestones`, `ends`, `gate`, `asks`, `optional`, `rounds`." },
    { name: "place", kind: "number", default: 1, says: "Where the step stands among the process's steps, from 1." },
    { name: "of", kind: "number", default: 1, says: "How many steps the process has." },
    { name: "earlier", kind: "list", default: [], says: "The steps before this one, each its `id` and `title`: those a person may go back to." },
    { name: "channel", kind: "text", default: "", says: "The channel its gates and questions are asked in; the project's where none is named." },
    { name: "agent", kind: "text", default: "", says: "The agent that works the step where its row names none: an agent by its name, or `role:<role>`." },
    { name: "mode", kind: "text", default: "", says: "How its gate is pressed, where it is not the project's mode (`run-mode`), which is read at each gate: `guided`, a person presses each gate; `autopilot`, a gate passes as its checks pass. Under the project's `agent` or `direct` it stops at its gate." },
    { name: "rounds", kind: "number", default: 3, says: "How many rounds a step is given where its row says none." },
    { name: "within", kind: "text", default: "", says: "How long one round's turn may take, as `30m`; as long as it takes where none is said. An external agent is waited for the least of this and `waits`." },
    { name: "waits", kind: "text", default: "1d", says: "How long an external agent, or a step that ends on a page or a file, is waited for in one round, as `1d`; it is reminded once before that runs out." },
    { name: "reasons", kind: "list", default: [], says: "What the checks found last, where the step is worked again after `again`." },
    { name: "changes", kind: "text", default: "", says: "What a person asked for last, where the step is worked again after `again`." },
  ],
  does: ["text.put", "agent.task", "inbox.tell", "fs.read", "channel.post", "rows.read", "sections.checked", "tickets.checked", "team.checked", "sim.check"],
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
      view: { about: about({}), instance: { id: "in_s1" }, done: [ended("asks-1", "text.put", { text: "Write it." })] },
      answer: { do: [asksOf(1, "", ""), turnOf(1)] },
    },
    {
      name: "a file the step names that is not there goes back to the agent with why",
      view: {
        about: about({}), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: false }),
        ],
      },
      answer: { do: [
        asksOf(1, "", ""), turnOf(1), fileOf(1),
        asksOf(2, "- `spec.md` is not there: the step is to make it.", ""),
      ] },
    },
    {
      name: "a section the step's row asks for that its file has not got goes back to the agent with why",
      view: {
        about: about({ step: { checks: ["sections"], sections: ["Purpose"] } }), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
          ended("sections-1", "sections.checked", { passed: false, reasons: ["it has no section `Purpose`: add a heading `## Purpose` and what it says"] }),
        ],
      },
      answer: { do: [
        asksOf(1, "", ""), turnOf(1), fileOf(1),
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
      name: "under autopilot a step whose checks pass goes on to the next with no press",
      view: {
        about: about({}), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
        ],
      },
      answer: { end: "next", said: { went: "next", rounds: 1, pressed: false, reasons: [] } },
    },
    {
      name: "under guided a step whose checks pass waits for a person's press in the channel",
      view: {
        about: about({ mode: "guided" }), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
        ],
      },
      answer: { do: [asksOf(1, "", ""), turnOf(1), fileOf(1)].concat(gateOf(1, "Done.", false)) },
    },
    {
      name: "under autopilot a step that publishes still waits for a person",
      view: {
        about: about({ step: { asks: "publish" } }), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
        ],
      },
      answer: { do: [asksOf(1, "", ""), turnOf(1), fileOf(1)].concat(gateOf(1, "Done.", true)) },
    },
    {
      name: "a press of Back to an earlier step goes back to it",
      view: {
        about: about({ mode: "guided" }), instance: { id: "in_s1" },
        done: [
          ended("asks-1", "text.put", { text: "Write it." }), ended("turn-1", "agent.task", { available: true, reply: "Done." }),
          ended("file-1", "fs.read", { exists: true, content: "# Spec" }),
          ended("wait-1", "wait", { timed_out: false, event: { data: { choice: "Back to Purpose", by: "user:ada" } } }),
          ended("gate-1", "channel.post", { id: "msg-1" }),
        ],
      },
      answer: { end: "back", said: { went: "back", to: "r1", rounds: 1, pressed: true, reasons: [] } },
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
function fileOf(round) {
  return { key: "file-" + round, must: true, do: "fs.read", with: { path: "spec.md", missing_ok: true } };
}
function gateOf(nth, reply, asked) {
  var why = asked ? " It publishes, so it waits for a person whatever the mode." : "";
  return [
    { key: "wait-" + nth, must: true, do: "wait", with: { event: "channel.decided", where: "event.data.block == 'g-in_s1-" + nth + "'" } },
    { key: "gate-" + nth, must: true, do: "channel.post", with: { channel: "shop", body:
      "Brief, step 2 of 3: **Spec** passed its checks in round 1." + why + "\n\n> " + reply + "\n\nApprove it, or ask for changes in your own words.\n\n" +
      "```decide\nApprove | Changes asked | Back to Purpose | Stop\nname: g-in_s1-" + nth + "\nwho: people\n```" } },
  ];
}

var WAIT = {};

// The project's mode, as its row says it where it has one (`run-mode`); `autopilot` where it has none.
function modeOf(read) {
  var rows = read && !read.failed ? read.rows || [] : [];
  var mode = rows.length ? rows[0].mode : "";
  return ["guided", "autopilot", "agent", "direct"].indexOf(mode) >= 0 ? mode : "autopilot";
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
function checked(s, step, about, round) {
  var reasons = [];
  var read = null;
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
      if (content !== null) said("sim", "sim.check", { source: content });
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

// A check's words as a sentence: begun with a capital and ended with a stop.
function sentence(words) {
  var text = (words || "").trim();
  if (!text) return text;
  text = text.charAt(0).toUpperCase() + text.slice(1);
  return /[.!?]$/.test(text) ? text : text + ".";
}

// A gate: the press is listened for before it is asked for, by the block's name, which is this step's alone.
function gate(s, about, me, nth, body, choices) {
  var name = "g-" + me + "-" + nth;
  var wait = { key: "wait-" + nth, must: true, do: "wait", with: { event: "channel.decided", where: "event.data.block == '" + name + "'" } };
  var post = { key: "gate-" + nth, must: true, do: "channel.post", with: {
    channel: about.channel || about.project,
    body: body + "\n\n```decide\n" + choices.join(" | ") + "\nname: " + name + "\nwho: people\n```",
  } };
  var heard = s.both(wait, post);
  var data = (heard.event || {}).data || {};
  return { choice: data.choice || "", comment: data.comment || "", by: data.by || "" };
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
  return { went: "next" };
}

// The choices a gate offers: the earlier steps the last twelve, so that a block has at most sixteen.
function backs(about) {
  return (about.earlier || []).slice(-12).map(function (one) { return "Back to " + one.title; });
}

function ending(how, rounds, pressed, reasons) {
  var said = { went: how.went, rounds: rounds, pressed: pressed, reasons: reasons };
  if (how.to) said.to = how.to;
  if (how.changes) said.changes = how.changes;
  return { end: how.went, said: said };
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
    var gates = 0;
    var pressed = false;
    for (var round = 1; ; round++) {
      if (s.count >= HANDED_ON_AT) return ending({ went: "again", changes: changes }, round - 1, pressed, reasons);
      var asks = s.need("asks-" + round, "text.put", { parts: [{ from: "guided.md", with: {
        process: about.process || "", place: about.place, of: about.of, step: title, learn: step.learn || "",
        file: step.file ? [{ from: "guided/file.md", with: { file: step.file } }] : [],
        reasons: reasons.length ? [{ from: "guided/reasons.md", with: { round: round, reasons: "- " + reasons.join("\n- ") } }] : [],
        changes: changes ? [{ from: "guided/changes.md", with: { changes: changes } }] : [],
      } }] });
      var turn = ends ? made(s, step, about, who, asks.text, round) : s.tried("turn-" + round, "agent.task", {
        slot: who.slot, role: who.role, prompt: asks.text, if_available: true, asking: "guided-" + me + "-" + round,
        within: about.within || "", thread: "guided:" + me, external: true, waits: about.waits || "1d",
        work: "work step " + about.place + " of " + about.of + (about.process ? " of " + about.process : "") + ", " + title,
      });
      tries++;
      if (turn.failed) reasons = [turn.failed];
      else if (!turn.available) reasons = [turn.why || "No agent could be asked to work the step: name one in its row's `who`, or give the project one of the role."];
      else reasons = checked(s, step, about, round);
      var asked = !!DOES[step.asks];
      if (!reasons.length) {
        // The project's mode, read again at each gate: a mode changed while the step was worked holds from here.
        var mode = about.mode || modeOf(s.tried("mode-" + round, "rows.read", { project: about.project, collection: "run-mode" }));
        if (mode === "agent" || mode === "direct") return ending({ went: "stop" }, round, pressed, ["The project's mode is now `" + mode + "`, so no guided process works its steps."]);
        if ((mode !== "guided" || step.gate === false) && !asked) return ending({ went: "next" }, round, pressed, reasons);
        gates++;
        var why = asked && mode !== "guided" ? " It " + DOES[step.asks] + ", so it waits for a person whatever the mode." : "";
        var body = (about.process ? about.process + ", " : "") + "step " + about.place + " of " + about.of + ": **" + title +
          "** passed its checks in round " + round + "." + why + "\n\n> " + said(turn.reply) + "\n\nApprove it, or ask for changes in your own words.";
        var choices = ["Approve", "Changes asked"].concat(step.optional ? ["Skip"] : [], backs(about), ["Stop"]);
        var press = gate(s, about, me, gates, body, choices);
        pressed = true;
        var how = went(press.choice, press.comment, about);
        if (how.went !== "again") return ending(how, round, pressed, reasons);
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
        "\n\nTry again (in your own words, what to do differently), or choose what the process does.";
      var asked2 = ["Try again"].concat(step.optional ? ["Skip"] : [], backs(about), ["Stop"]);
      var choice = gate(s, about, me, gates, out, asked2);
      pressed = true;
      var then = went(choice.choice, choice.comment, about);
      if (then.went !== "again") return ending(then, round, pressed, reasons);
      changes = then.changes || "";
      tries = 0;
    }
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
