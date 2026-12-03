// std/connect: smart connect, a file once (card 808). A file of a project
// (CSV, TSV, JSON, JSON Lines) is made a table, from a contract an agent
// proposes and the person who asked approves. Applied as that person by
// the door (`POST /api/connect`, `mw connect <project> <file>`), one a
// file (`connect-<path>`). Each stage is one keyed decision, so a daemon
// stopped anywhere takes it up where it was:
//
//   read      the file: what it is, its columns and kinds guessed, a
//             sample, its fingerprint (`source.read`)
//   floor     the contract that guess comes to, with no agent (`connect.floor`)
//   turn      one agent asked for a better contract, in the words of
//             `connect.md`: names, kinds, counts and up to 20 rows cut short
//             (names alone where asked, or where a table keeps the file
//             private), never the file or its path, which its program is
//             not shown; its answer checked (`connect.check`), and once
//             more with what was wrong; else the floor, said so
//   shown     the proposal said to wait, and the asker told in their inbox
//   decided   the person's answer, heard as the door says it: approved as
//             it was or changed (checked again), or declined; past the
//             time it waits, it goes no further
//   table     the table made (`connect.make`), written by hand afterwards
//   rows      its rows laid down a window at a time (`source.load`)
//   kept      the contract kept as a row of the project's `fills`: the
//             pipeline the table came from
//   told      the asker told what came of it
//
// What it came to is what its run says as it ends, as a round of a
// pipeline says it (`added`, `refused`, the `diff` of its first rows).

// What the cases are of: a file read, the floor guessed, and an agent's proposal.
var READ = { path: "data/customers.csv", format: "csv", rows: 3, fingerprint: "f1", columns: [{ name: "name", filled: 3, distinct: 3, longest: 5, guess: { kind: "text" } }], sample: [{ name: "Ada" }], names_only: false, private: false };
var FLOOR = { contract: { name: "Customers", fills: "customers", source: { kind: "file", path: "data/customers.csv", format: "csv" }, sync: { when: "once" }, fields: [{ from: "name", to: "name", kind: "text" }] }, text: "floor", asked: "asked" };
var PROPOSED = { name: "Clients", fills: "clients", source: { kind: "file", path: "data/customers.csv", format: "csv" }, sync: { when: "once" }, fields: [{ from: "name", to: "name", kind: "text" }] };

var meta = {
  name: "std/connect",
  version: "1",
  description: "Makes a file of the project a table, once: the file read, a contract proposed by an agent (or guessed with none), approved by whoever asked, the table made and its rows loaded.",
  takes: [
    { name: "project", kind: "text", says: "The project whose file it is." },
    { name: "path", kind: "text", says: "The file, from the top of the project's folder." },
    { name: "names_only", kind: "flag", default: false, says: "Whether the agent is sent the columns' names alone, and no rows of the file." },
    { name: "agent", kind: "text", default: "", says: "The agent asked, by its name; whichever of the project's is free where none is named." },
    { name: "within", kind: "text", default: "30m", says: "How long the agent's turn may take." },
    { name: "waits", kind: "text", default: "7d", says: "How long the proposal waits for the person who asked." },
  ],
  does: [
    "source.read", "connect.floor", "text.put", "agent.task", "connect.check", "connect.shown", "inbox.tell",
    "connect.make", "source.load", "record.add",
  ],
  holds: ["records", "projects", "agents", "inbox", "blueprints"],
  ends: ["loaded", "declined", "expired"],
  on_fail: [{ do: "inbox.tell", with: {
    to: "applier", why: "connected", says: "Connecting ${params.path} did not go on: ${run.error}",
  } }],
  stops: [{ do: "inbox.tell", with: {
    to: "applier", why: "connected", says: "Connecting ${params.path} was stopped.",
  } }],
  cases: [
    {
      name: "the file is read and the floor guessed before anybody is asked",
      view: view({}, [done("read", "source.read", READ)]),
      answer: { do: [readStep(), floorStep()] },
    },
    {
      name: "the agent is asked in the words of connect.md, shown the names, kinds and sample but never the path",
      view: view({}, [done("read", "source.read", READ), done("floor", "connect.floor", FLOOR), done("asks", "text.put", { text: "Propose." })]),
      answer: { do: [readStep(), floorStep(), asksStep(1, []), turnStep(1)] },
    },
    {
      name: "with no agent the floor is offered, said so, and the asker told it waits for them",
      view: view({}, [
        done("read", "source.read", READ), done("floor", "connect.floor", FLOOR), done("asks", "text.put", { text: "Propose." }),
        done("turn", "agent.task", { available: false }), done("shown", "connect.shown", { place: 41 }),
        done("waits", "inbox.tell", {}),
      ]),
      answer: { do: [
        readStep(), floorStep(), asksStep(1, []), turnStep(1),
        shownStep("", true), waitsStep("", true), decidedStep(41),
      ] },
    },
    {
      name: "an agent that cannot answer (the built-in assistant, a program signed out) leaves the floor offered, and nothing fails",
      view: view({}, [
        done("read", "source.read", READ), done("floor", "connect.floor", FLOOR), done("asks", "text.put", { text: "Propose." }),
        { key: "turn", do: "agent.task", status: "failed", why: "shop-architect-1 could not do it: the built-in assistant cannot do this work" },
      ]),
      answer: { do: [readStep(), floorStep(), asksStep(1, []), turnStep(1), shownStep("", true)] },
    },
    {
      name: "an answer that is wrong is asked about again once, with what was wrong",
      view: view({}, [
        done("read", "source.read", READ), done("floor", "connect.floor", FLOOR), done("asks", "text.put", { text: "Propose." }),
        done("turn", "agent.task", { available: true, slot: "scout", reply: "no" }),
        done("checked", "connect.check", { wrong: ["it said no contract"] }), done("asks-2", "text.put", { text: "Again." }),
      ]),
      answer: { do: [
        readStep(), floorStep(), asksStep(1, []), turnStep(1), checkStep(1, "no"),
        asksStep(2, ["it said no contract"]), turnStep(2),
      ] },
    },
    {
      name: "an agent's contract that checks is what is shown, with who proposed it",
      view: view({}, [
        done("read", "source.read", READ), done("floor", "connect.floor", FLOOR), done("asks", "text.put", { text: "Propose." }),
        done("turn", "agent.task", { available: true, slot: "scout", reply: "```toml\n...\n```" }),
        done("checked", "connect.check", { wrong: [], contract: PROPOSED, text: "proposed", changed: ["Called it Clients."] }),
      ]),
      answer: { do: [
        readStep(), floorStep(), asksStep(1, []), turnStep(1), checkStep(1, "```toml\n...\n```"), shownStep("scout", false),
      ] },
    },
    {
      name: "approved, the table is made, its rows loaded, the pipeline kept and the asker told",
      view: view({}, approvedDone().concat([
        done("table", "connect.make", { name: "customers" }),
        done("rows", "source.load", { added: 2, refused: 1, left: [{ row: 2, field: "age", why: "`x` is no number" }], shown: [{ id: "shop-customers-1", fields: { name: "Ada" } }], rows: 3 }),
        done("kept", "record.add", { id: "shop-fills-1" }),
        done("told", "inbox.tell", {}),
      ])),
      answer: { end: "loaded", said: {
        came: "loaded", pipeline: "Customers", table: "customers", path: "data/customers.csv", rows: 3,
        added: 2, changed: 0, removed: 0, refused: [{ row: 2, field: "age", why: "`x` is no number" }], refused_count: 1, none: "",
        diff: { added: [{ id: "shop-customers-1", fields: { name: "Ada" } }], changed: [], removed: [] },
      } },
    },
    {
      name: "approved as the person changed it, what they wrote is checked again and made",
      view: view({}, approvedDone()),
      answer: { do: approvedSteps().concat([
        { key: "table", must: true, do: "connect.make", with: { project: "shop", contract: FLOOR.contract } },
      ]) },
    },
    {
      name: "declined, nothing is made",
      view: view({}, floorWaited({ approved: false, why: "wrong file" })),
      answer: { end: "declined", said: { came: "declined", why: "wrong file", pipeline: "Customers", table: "customers", path: "data/customers.csv" } },
    },
    {
      name: "past the time it waits nothing is made, and the asker is told",
      view: view({}, floorWaitedOut().concat([done("expired", "inbox.tell", {})])),
      answer: { end: "expired", said: { came: "expired", why: "", pipeline: "Customers", table: "customers", path: "data/customers.csv" } },
    },
  ],
};

function view(about, steps) {
  var all = { project: "shop", path: "data/customers.csv", names_only: false, agent: "", within: "30m", waits: "7d" };
  for (var key in about) all[key] = about[key];
  return { about: all, instance: { id: "in_c1" }, done: steps };
}
function done(key, does, output) {
  return { key: key, do: does, status: "ended", output: output };
}
function readStep() {
  return { key: "read", must: true, do: "source.read", with: { project: "shop", path: "data/customers.csv", names_only: false } };
}
function floorStep() {
  return { key: "floor", must: true, do: "connect.floor", with: { project: "shop", read: READ } };
}
function asksStep(n, wrong) {
  return { key: n === 1 ? "asks" : "asks-2", must: true, do: "text.put", with: { parts: [{ from: "connect.md", with: {
    rows: "3", format: "csv", columns: "- `name`: text, said in 3 rows, 3 different, the longest 5 letters",
    sample: [{ from: "connect/sample.md", with: { rows: "1. name: Ada" } }], floor: "asked",
    again: wrong.length ? [{ from: "connect/again.md", with: { wrong: "- " + wrong.join("\n- ") } }] : [],
  } }] } };
}
function turnStep(n) {
  return { key: n === 1 ? "turn" : "turn-2", do: "agent.task", with: {
    slot: "", prompt: n === 1 ? "Propose." : "Again.", if_available: true, asking: n === 1 ? "connect" : "connect-2",
    within: "30m", hidden: ["data/customers.csv"],
  } };
}
function checkStep(n, reply) {
  return { key: n === 1 ? "checked" : "checked-2", must: true, do: "connect.check", with: { project: "shop", read: READ, floor: FLOOR.contract, reply: reply } };
}
function shownStep(by, floor) {
  var contract = floor ? FLOOR.contract : PROPOSED;
  return { key: "shown", must: true, do: "connect.shown", with: {
    project: "shop", path: "data/customers.csv", pipeline: contract.name, table: contract.fills, by: by, floor: floor,
  } };
}
function waitsStep(by, floor) {
  var says = (floor ? "No agent proposed a contract for data/customers.csv: the factory's own guess" : by + "'s contract for data/customers.csv")
    + " waits for you to approve, change or decline it.";
  return { key: "waits", must: true, do: "inbox.tell", with: {
    to: "applier", why: "asked", says: says, once: "connect in_c1 asked", about: "in_c1", place: "connect:in_c1",
  } };
}
function decidedStep(place) {
  return { key: "decided", must: true, do: "wait", with: {
    event: "project.connect.decided", where: "event.data.instance == 'in_c1'", after: place, timeout: "7d",
  } };
}
function floorWaitedSteps() {
  return [
    done("read", "source.read", READ), done("floor", "connect.floor", FLOOR), done("asks", "text.put", { text: "Propose." }),
    done("turn", "agent.task", { available: false }), done("shown", "connect.shown", { place: 41 }), done("waits", "inbox.tell", {}),
  ];
}
function floorWaited(data) {
  return floorWaitedSteps().concat([done("decided", "wait", { timed_out: false, event: { data: data } })]);
}
function floorWaitedOut() {
  return floorWaitedSteps().concat([done("decided", "wait", { timed_out: true })]);
}
function approvedDone() {
  return floorWaited({ approved: true, contract: "changed" }).concat([
    done("approved", "connect.check", { wrong: [], contract: FLOOR.contract, text: "changed" }),
  ]);
}
function approvedSteps() {
  return [
    readStep(), floorStep(), asksStep(1, []), turnStep(1), shownStep("", true), waitsStep("", true), decidedStep(41),
    { key: "approved", must: true, do: "connect.check", with: { project: "shop", read: READ, floor: FLOOR.contract, text: "changed" } },
  ];
}

// What has been decided so far, a step at a time: each decided only once the one before it has settled.
function Steps(view) {
  this.done = {};
  var done = this.done;
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
  this.failing = null;
}
// What it cannot go on without: what it gave, once it has ended; where it fails, the run fails with it (`must`).
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, must: true, do: does, with: given || {} });
  var done = this.done[key];
  if (!done || done.status === "in hand") return null;
  if (done.status === "ended") return done.output || {};
  this.failing = { key: key, why: done.why || "" };
  return null;
};
Steps.prototype.answer = function () {
  if (this.failing) this.decided.push({ key: this.failing.key + "-failed", do: "fail", with: { message: this.failing.why } });
  return { do: this.decided };
};
// What it goes on without: what it gave once it has ended, or why it failed.
Steps.prototype.tried = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given || {} });
  var done = this.done[key];
  if (!done || done.status === "in hand") return null;
  if (done.status === "ended") return done.output || {};
  return { failed: done.why || "it failed" };
};
Steps.prototype.fail = function (key, why) {
  this.decided.push({ key: key, do: "fail", with: { message: why } });
  return { do: this.decided };
};

function an(kind) {
  return /^[aeiou]/.test(kind) ? "an " + kind : "a " + kind;
}

// The columns as the agent is told them, a line each.
function columnsSaid(read) {
  return (read.columns || []).map(function (one) {
    var guess = one.guess || {};
    var kind = guess.kind || "text";
    if (guess.of && guess.of.length) kind += " (one of " + guess.of.join(", ") + ")";
    if (guess.change) kind += ", read by `" + guess.change + "`";
    return "- `" + one.name + "`: " + kind + ", said in " + one.filled + " rows, " + one.distinct + " different, the longest " + one.longest + " letters";
  }).join("\n");
}

// The sample as the agent is told it: each row a line of its columns and values; nothing where only names go.
function sampleSaid(read) {
  var rows = read.sample || [];
  if (read.names_only || !rows.length) return [{ from: "connect/names.md" }];
  var lines = rows.map(function (row, at) {
    var cells = [];
    for (var name in row) cells.push(name + ": " + row[name]);
    return (at + 1) + ". " + cells.join(" | ");
  });
  return [{ from: "connect/sample.md", with: { rows: lines.join("\n") } }];
}

// One agent asked for a contract, and its answer checked: what it proposed where it checked.
function proposed(s, about, read, floor, n, wrong) {
  var asks = s.need(n === 1 ? "asks" : "asks-2", "text.put", { parts: [{ from: "connect.md", with: {
    rows: String(read.rows), format: read.format, columns: columnsSaid(read), sample: sampleSaid(read), floor: floor.asked,
    again: wrong.length ? [{ from: "connect/again.md", with: { wrong: "- " + wrong.join("\n- ") } }] : [],
  } }] });
  if (!asks) return null;
  // An agent that cannot answer (the built-in assistant, a program signed out) leaves the floor offered, never a failure.
  var turn = s.tried(n === 1 ? "turn" : "turn-2", "agent.task", {
    slot: about.agent || "", prompt: asks.text, if_available: true, asking: n === 1 ? "connect" : "connect-2",
    within: about.within || "30m", hidden: [about.path],
  });
  if (!turn) return null;
  if (turn.failed || !turn.available) return { none: true };
  var checked = s.need(n === 1 ? "checked" : "checked-2", "connect.check", {
    project: about.project, read: read, floor: floor.contract, reply: turn.reply || "",
  });
  if (!checked) return null;
  if (checked.wrong && checked.wrong.length) return { wrong: checked.wrong, by: turn.slot };
  return { contract: checked.contract, text: checked.text, by: turn.slot };
}

function ended(came, contract, about, more) {
  var said = { came: came, pipeline: contract.name, table: contract.fills, path: about.path };
  for (var key in more) said[key] = more[key];
  return { end: came, said: said };
}

function next(view) {
  var about = view.about || {};
  var me = (view.instance || {}).id || "";
  var s = new Steps(view);
  var read = s.need("read", "source.read", { project: about.project, path: about.path, names_only: !!about.names_only });
  if (!read) return s.answer();
  var floor = s.need("floor", "connect.floor", { project: about.project, read: read });
  if (!floor) return s.answer();
  var first = proposed(s, about, read, floor, 1, []);
  if (!first) return s.answer();
  var chosen = first;
  if (first.wrong) {
    chosen = proposed(s, about, read, floor, 2, first.wrong);
    if (!chosen) return s.answer();
  }
  var by = chosen.contract ? chosen.by || "" : "";
  var contract = chosen.contract || floor.contract;
  var isFloor = !chosen.contract;
  var shown = s.need("shown", "connect.shown", {
    project: about.project, path: about.path, pipeline: contract.name, table: contract.fills, by: by, floor: isFloor,
  });
  if (!shown) return s.answer();
  var says = (isFloor ? "No agent proposed a contract for " + about.path + ": the factory's own guess" : by + "'s contract for " + about.path)
    + " waits for you to approve, change or decline it.";
  // What opens the line: this connect's proposal and what came of it (`connect:<instance>`).
  var place = "connect:" + me;
  if (!s.need("waits", "inbox.tell", { to: "applier", why: "asked", says: says, once: "connect " + me + " asked", about: me, place: place })) {
    return s.answer();
  }
  var decided = s.need("decided", "wait", {
    event: "project.connect.decided", where: "event.data.instance == '" + me + "'", after: shown.place, timeout: about.waits || "7d",
  });
  if (!decided) return s.answer();
  if (decided.timed_out) {
    var late = "Nobody approved the contract for " + about.path + " in the time it waits, and nothing was made of it.";
    if (!s.need("expired", "inbox.tell", { to: "applier", why: "connected", says: late, once: "connect " + me + " expired", about: me, place: place })) {
      return s.answer();
    }
    return ended("expired", contract, about, { why: "" });
  }
  var answer = (decided.event || {}).data || {};
  if (!answer.approved) return ended("declined", contract, about, { why: answer.why || "" });
  var approved = s.need("approved", "connect.check", { project: about.project, read: read, floor: floor.contract, text: answer.contract || "" });
  if (!approved) return s.answer();
  if (approved.wrong && approved.wrong.length) return s.fail("approved-wrong", "What was approved is refused: " + approved.wrong.join("; "));
  contract = approved.contract;
  if (!s.need("table", "connect.make", { project: about.project, contract: contract })) return s.answer();
  var rows = s.need("rows", "source.load", { project: about.project, contract: contract, fingerprint: read.fingerprint });
  if (!rows) return s.answer();
  var kept = s.need("kept", "record.add", {
    project: about.project, collection: "fills", fields: { title: contract.name, contract: approved.text, on: true },
  });
  if (!kept) return s.answer();
  var left = rows.refused ? " (" + rows.refused + (rows.refused === 1 ? " value" : " values") + " left out)" : "";
  var told = contract.name + " is made: " + rows.added + (rows.added === 1 ? " row" : " rows") + " from " + about.path + left + ".";
  if (!s.need("told", "inbox.tell", { to: "applier", why: "connected", says: told, once: "connect " + me + " loaded", about: me, place: place })) {
    return s.answer();
  }
  return ended("loaded", contract, about, {
    rows: rows.rows, added: rows.added, changed: 0, removed: 0, refused: rows.left || [], refused_count: rows.refused || 0, none: "",
    diff: { added: rows.shown || [], changed: [], removed: [] },
  });
}
