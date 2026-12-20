// std/connect: smart connect (cards 808, 821 and 822). A file of a
// project (CSV, TSV, JSON, JSON Lines) is made a table, from a contract an
// agent proposes and the person who asked approves, read once or kept in
// sync; and a file kept in sync is read again, a round at a time, each
// time somebody asks (Sync now), and where its contract says so by
// itself: on a timer, at a time of day or as it changes (`std/synced`
// asks for those). Applied as that person by the door: to connect (`POST
// /api/connect`, `mw connect <project> <file> [--sync [--when ...]]`),
// one a file (`connect-<path>`); for a round (`POST
// /api/fills/<project>/<name>/sync`, `mw pipeline sync`; by itself, as
// whoever last set the pipeline), one a round (`sync-<row>-<n>`), its
// `pipeline` the row of the project's `fills`.
// Each stage is one keyed decision, so a daemon stopped anywhere takes it
// up where it was.
//
// Connecting:
//
//   read      the file: what it is, its columns and kinds guessed, a
//             sample, its fingerprint (`source.read`)
//   floor     the contract that guess comes to, with no agent (`connect.floor`;
//             kept in sync, each row known by a key it guesses)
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
//   table     the table made (`connect.make`): written by hand afterwards
//             where read once, kept by its pipeline where kept in sync
//   rows      its rows laid down a window at a time (`source.load`)
//   kept      the contract kept as a row of the project's `fills`: the
//             pipeline the table came from
//   told      the asker told what came of it
//
// A round of a file kept in sync:
//
//   contract  the contract in force, and what the rounds before left
//             (`sync.contract`): the file's fingerprint, its columns
//   read      the file again: the same fingerprint writes nothing, and says so
//   shape     whether its shape changed (a column new, gone, or of another
//             kind; `sync.shape`): where it did, nothing is written until
//             the next version of the contract is proposed (by an agent, in
//             the words of `connect-next.md`, else the floor's guess) and
//             approved as connecting's is, and made (`sync.reshape`)
//   plan      what the file comes to against the table by its key
//             (`sync.plan`); a pipeline that approves every round
//             (`approve = "every"`) waits for the person here
//   wrote     the rows it adds and changes (`sync.write`)
//   removed   those the file has not got, into the Trash (`sync.remove`):
//             more than a fifth of the table, or a file of no rows, waits
//             for the person first (approved, they go; declined, they stay)
//   done      what it took, measured (`sync.done`), and the asker told
//
// What it came to is what its run says as it ends, as a round of a
// pipeline says it (`added`, `changed`, `removed`, `refused`, and the
// `diff`: rows added, changed with each field's was and now, removed with
// where each is in the Trash), with `rows` read, `written` and `took`.

// What the cases are of: a file read, the floor guessed, and an agent's proposal.
var READ = { path: "data/customers.csv", format: "csv", rows: 3, fingerprint: "f1", columns: [{ name: "name", filled: 3, distinct: 3, longest: 5, guess: { kind: "text" } }], sample: [{ name: "Ada" }], names_only: false, private: false };
var FLOOR = { contract: { name: "Customers", fills: "customers", source: { kind: "file", path: "data/customers.csv", format: "csv" }, sync: { when: "once" }, fields: [{ from: "name", to: "name", kind: "text" }] }, text: "floor", asked: "asked" };
var PROPOSED = { name: "Clients", fills: "clients", source: { kind: "file", path: "data/customers.csv", format: "csv" }, sync: { when: "once" }, fields: [{ from: "name", to: "name", kind: "text" }] };
// What a round's cases are of: a pipeline kept in sync, and the file as it is now.
var SYNCED = { name: "Customers", fills: "customers", source: { kind: "file", path: "data/customers.csv", format: "csv" }, sync: { when: "asked", key: "name", approve: "shape", deletes: "trash", history: true }, fields: [{ from: "name", to: "name", kind: "text" }] };
var GOT = { id: "shop-fills-1", name: "Customers", contract: SYNCED, fingerprint: "f1", columns: READ.columns, since: 100 };
var READ2 = { path: "data/customers.csv", format: "csv", rows: 4, fingerprint: "f2", columns: READ.columns, sample: [], names_only: false, private: false };
var PLAN = { rows: 4, adds: 1, changes: 1, removes: 0, total: 3, refused: 0, guarded: false, why: "", removing: [], overwritten: [] };
var WROTE = {
  added: 1, changed: 1, refused: 0, left: [], overwritten: ["shop-customers-2"], windows: 1,
  diff: { added: [{ id: "shop-customers-4", fields: { name: "Edsger" } }], changed: [{ id: "shop-customers-2", fields: { age: { was: 36, now: 37 } } }] },
};

var meta = {
  name: "std/connect",
  version: "3",
  labels: ["pipeline"],
  // Called by the file it makes a table of: its pipeline is named only once its contract is approved (card 901).
  process_name: "${params.path}",
  description: "Makes a file of the project a table, once or kept in sync: the file read, a contract proposed by an agent (or guessed with none), approved by whoever asked, the table made and its rows loaded; and syncs one kept in sync a round at a time, by its key, a changed shape asked about again and its rows taken away guarded.",
  takes: [
    { name: "project", label: "Project", kind: "text", says: "The project whose file it is." },
    { name: "path", label: "Path", kind: "text", says: "The file, from the top of the project's folder." },
    { name: "names_only", label: "Names only", kind: "flag", default: false, says: "Whether the agent is sent the columns' names alone, and no rows of the file." },
    { name: "agent", label: "Agent", kind: "text", default: "", says: "The agent asked, by its name; whichever of the project's is free where none is named." },
    { name: "within", label: "Time limit", kind: "text", default: "30m", says: "How long the agent's turn may take." },
    { name: "waits", label: "How long to wait", kind: "text", default: "7d", says: "How long a proposal, or a round's changes, waits for the person who asked." },
    { name: "sync", label: "Keep in sync", kind: "flag", default: false, says: "Whether the table is kept in sync with the file, read again by its key each time somebody asks, rather than made once." },
    { name: "pipeline", label: "Pipeline", kind: "text", default: "", says: "For a round of a file kept in sync: its pipeline, by the row of the project's `fills` that holds it." },
    { name: "when", label: "When to sync", kind: "text", default: "asked", says: "Kept in sync, when it is read again: each time somebody asks (`asked`), `every 1h`, `at 02:00 Europe/Zagreb` or as it changes (`watch`)." },
    { name: "began", label: "What started the round", choices: ["asked", "every", "at", "watch"], kind: "text", default: "asked", says: "For a round: what began it, somebody asking (`asked`, Sync now) or the pipeline by itself (`every`, `at`, `watch`)." },
    { name: "late", label: "Reason for delay", kind: "text", default: "", says: "For a round begun by itself: why it began late, where it was due while the factory was stopped, in a sentence." },
  ],
  does: [
    "source.read", "connect.floor", "text.put", "agent.task", "connect.check", "connect.shown", "inbox.tell",
    "connect.make", "source.load", "record.add", "sync.contract", "sync.shape", "sync.reshape", "sync.plan",
    "sync.write", "sync.remove", "sync.done",
  ],
  holds: ["records", "projects", "agents", "inbox", "blueprints"],
  ends: ["loaded", "declined", "expired", "synced", "same"],
  on_fail: [{ do: "inbox.tell", with: {
    to: "applier", why: "connected", says: "Smart connect of ${params.path} did not go on: ${run.error}",
  } }],
  stops: [{ do: "inbox.tell", with: {
    to: "applier", why: "connected", says: "Smart connect of ${params.path} was stopped.",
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
      name: "kept in sync, the floor guesses a key and the agent is asked to keep the file in sync by it",
      view: view({ sync: true }, [done("read", "source.read", READ), done("floor", "connect.floor", FLOOR)]),
      answer: { do: [readStep(), floorStep(true), asksStep(1, [], true)] },
    },
    {
      name: "kept in sync on a timer, the floor guesses a key and the agent's answer is held to when it is read again",
      view: view({ sync: true, when: "every 1h" }, [
        done("read", "source.read", READ), done("floor", "connect.floor", FLOOR), done("asks", "text.put", { text: "Propose." }),
        done("turn", "agent.task", { available: true, slot: "scout", reply: "```toml\n...\n```" }),
      ]),
      answer: { do: [
        readStep(), { key: "floor", must: true, do: "connect.floor", with: { project: "shop", read: READ, when: "every 1h" } },
        asksStep(1, [], true), turnStep(1),
        { key: "checked", must: true, do: "connect.check", with: { project: "shop", read: READ, floor: FLOOR.contract, when: "every 1h", reply: "```toml\n...\n```" } },
      ] },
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
        fingerprint: "f1", complete: true,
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
    {
      name: "a round reads the contract in force, then the file again, empty or not",
      view: roundView([done("contract", "sync.contract", GOT)]),
      answer: { do: [contractStep(), roundReadStep()] },
    },
    {
      name: "a round of a file as the last round left it writes nothing, and says so",
      view: roundView([done("contract", "sync.contract", GOT), done("read", "source.read", READ)]),
      answer: { end: "same", said: sameSaid() },
    },
    {
      name: "a round of a file whose shape is the same plans what it writes by the key, writes it and tells whoever began it",
      view: roundView(sameShape().concat([
        done("plan", "sync.plan", PLAN), done("wrote", "sync.write", WROTE), done("done", "sync.done", { took: 12 }),
        done("told", "inbox.tell", {}),
      ])),
      answer: { end: "synced", said: syncedSaid() },
    },
    {
      name: "a round measures what it took once it has written",
      view: roundView(sameShape().concat([done("plan", "sync.plan", PLAN), done("wrote", "sync.write", WROTE)])),
      answer: { do: sameShapeSteps().concat([
        planStep(), writeStep(),
        { key: "done", must: true, do: "sync.done", with: { project: "shop", written: 2 } },
      ]) },
    },
    {
      name: "a round of a file whose shape changed writes nothing and asks an agent for the next version, in the words of connect-next.md",
      view: roundView([
        done("contract", "sync.contract", GOT), done("read", "source.read", READ2),
        done("shape", "sync.shape", reshapedOutput()),
      ]),
      answer: { do: [contractStep(), roundReadStep(), shapeStep(), nextAsksStep()] },
    },
    {
      name: "the next version approved is made, and the round goes on with it",
      view: roundView(reshapedApproved()),
      answer: { do: reshapedSteps().concat([
        { key: "reshaped", must: true, do: "sync.reshape", with: { project: "shop", pipeline: "shop-fills-1", contract: SYNCED } },
      ]) },
    },
    {
      name: "the next version declined writes nothing",
      view: roundView(reshapedWaited({ approved: false, why: "not now" })),
      answer: { end: "declined", said: declinedSaid("not now") },
    },
    {
      name: "a round that would take more than a fifth of the table away waits for whoever began it, the rest written",
      view: roundView(sameShape().concat([done("plan", "sync.plan", guardedPlan()), done("wrote", "sync.write", WROTE)])),
      answer: { do: sameShapeSteps().concat([
        planStep(), writeStep(),
        { key: "shown-removals", must: true, do: "connect.shown", with: {
          project: "shop", path: "data/customers.csv", pipeline: "Customers", table: "customers", by: "", floor: false, asks: "removals",
        } },
      ]) },
    },
    {
      name: "removals declined stay, and the round says it left them",
      view: roundView(sameShape().concat([
        done("plan", "sync.plan", guardedPlan()), done("wrote", "sync.write", WROTE),
        done("shown-removals", "connect.shown", { place: 52 }), done("waits-removals", "inbox.tell", {}),
        done("guarded", "wait", { timed_out: false, event: { data: { approved: false } } }),
        done("done", "sync.done", { took: 12 }), done("told", "inbox.tell", {}),
      ])),
      answer: { end: "synced", said: keptSaid() },
    },
    {
      name: "removals approved go into the Trash",
      view: roundView(sameShape().concat([
        done("plan", "sync.plan", guardedPlan()), done("wrote", "sync.write", WROTE),
        done("shown-removals", "connect.shown", { place: 52 }), done("waits-removals", "inbox.tell", {}),
        done("guarded", "wait", { timed_out: false, event: { data: { approved: true } } }),
      ])),
      answer: { do: sameShapeSteps().concat([
        planStep(), writeStep(), shownRemovalsStep(), waitsRemovalsStep(),
        { key: "guarded", must: true, do: "wait", with: {
          event: "project.connect.decided", where: "event.data.instance == 'in_r1' && event.data.asks == 'removals'", after: 52, timeout: "7d",
        } },
        { key: "removed", must: true, do: "sync.remove", with: roundGiven() },
      ]) },
    },
    {
      name: "a round begun by itself tells whoever set it in its pipeline's one line, with what began it and why it was late",
      view: itselfView(sameShape().concat([done("plan", "sync.plan", PLAN), done("wrote", "sync.write", WROTE), done("done", "sync.done", { took: 12 })])),
      answer: { do: sameShapeSteps().concat([
        planStep(), writeStep(), { key: "done", must: true, do: "sync.done", with: { project: "shop", written: 2 } },
        { key: "told", must: true, do: "inbox.tell", with: {
          to: "applier", why: "connected", once: "connect in_r1 synced", about: "shop-fills-1", place: "connect:in_r1",
          says: "Customers is synced from data/customers.csv on its timer: 1 added, 1 changed, 0 removed. 1 row written here since the last sync was made what the file says. It was due while the factory was stopped, and began as it started again.",
        } },
      ]) },
    },
    {
      name: "a round begun by itself says what began it as it ends, and why it was late",
      view: itselfView([done("contract", "sync.contract", GOT), done("read", "source.read", READ)]),
      answer: { end: "same", said: itselfSaid() },
    },
    {
      name: "a pipeline that approves every round waits before it writes anything",
      view: roundView(everyRound()),
      answer: { do: everySteps() },
    },
  ],
};

function view(about, steps) {
  var all = { project: "shop", path: "data/customers.csv", names_only: false, agent: "", within: "30m", waits: "7d", sync: false, pipeline: "" };
  for (var key in about) all[key] = about[key];
  return { about: all, instance: { id: "in_c1" }, done: steps };
}
function roundView(steps) {
  var one = view({ pipeline: "shop-fills-1" }, steps);
  one.instance = { id: "in_r1" };
  return one;
}
function itselfView(steps) {
  var one = roundView(steps);
  one.about.began = "every";
  one.about.late = "It was due while the factory was stopped, and began as it started again.";
  return one;
}
function itselfSaid() {
  var said = sameSaid();
  said.began = "every";
  said.late = "It was due while the factory was stopped, and began as it started again.";
  return said;
}
function done(key, does, output) {
  return { key: key, do: does, status: "ended", output: output };
}
function readStep() {
  return { key: "read", must: true, do: "source.read", with: { project: "shop", path: "data/customers.csv", names_only: false } };
}
function floorStep(sync) {
  var given = { project: "shop", read: READ };
  if (sync) given.when = "asked";
  return { key: "floor", must: true, do: "connect.floor", with: given };
}
function asksStep(n, wrong, sync) {
  return { key: n === 1 ? "asks" : "asks-2", must: true, do: "text.put", with: { parts: [{ from: "connect.md", with: {
    rows: "3", format: "csv", columns: "- `name`: text, said in 3 rows, 3 different, the longest 5 letters",
    sample: [{ from: "connect/sample.md", with: { rows: "1. name: Ada" } }], floor: "asked",
    kept: [{ from: sync ? "connect/synced.md" : "connect/once.md" }],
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
function contractStep() {
  return { key: "contract", must: true, do: "sync.contract", with: { project: "shop", pipeline: "shop-fills-1" } };
}
function roundReadStep() {
  return { key: "read", must: true, do: "source.read", with: { project: "shop", path: "data/customers.csv", names_only: false, empty: true } };
}
function shapeStep() {
  return { key: "shape", must: true, do: "sync.shape", with: { project: "shop", read: READ2, was: READ.columns, contract: SYNCED } };
}
function sameShape() {
  return [done("contract", "sync.contract", GOT), done("read", "source.read", READ2), done("shape", "sync.shape", { changed: [] })];
}
function sameShapeSteps() {
  return [contractStep(), roundReadStep(), shapeStep()];
}
function roundGiven() {
  return { project: "shop", contract: SYNCED, fingerprint: "f2", since: 100 };
}
function planStep() {
  return { key: "plan", must: true, do: "sync.plan", with: roundGiven() };
}
function writeStep() {
  return { key: "wrote", must: true, do: "sync.write", with: roundGiven() };
}
function guardedPlan() {
  return { rows: 4, adds: 1, changes: 1, removes: 2, total: 5, refused: 0, guarded: true, why: "2 of the table's 5 rows would go, more than 20% of them", removing: [], overwritten: [] };
}
function shownRemovalsStep() {
  return { key: "shown-removals", must: true, do: "connect.shown", with: {
    project: "shop", path: "data/customers.csv", pipeline: "Customers", table: "customers", by: "", floor: false, asks: "removals",
  } };
}
function waitsRemovalsStep() {
  return { key: "waits-removals", must: true, do: "inbox.tell", with: {
    to: "applier", why: "asked", once: "connect in_r1 removals", about: "in_r1", place: "connect:in_r1",
    says: "Customers: 2 of the table's 5 rows would go, more than 20% of them, the file having none of them. Approve it to take them away into the Trash, or decline it and they stay.",
  } };
}
function sameSaid() {
  return {
    came: "same", pipeline: "Customers", table: "customers", path: "data/customers.csv", rows: 3, fingerprint: "f1",
    added: 0, changed: 0, removed: 0, kept: 0, refused: [], refused_count: 0, written: 0, complete: true,
    none: "the file is as it was when it was last synced",
  };
}
function syncedSaid() {
  return {
    came: "synced", pipeline: "Customers", table: "customers", path: "data/customers.csv", rows: 4, fingerprint: "f2",
    added: 1, changed: 1, removed: 0, kept: 0, refused: [], refused_count: 0, written: 2, complete: true, none: "",
    overwritten: ["shop-customers-2"], took: 12,
    diff: { added: WROTE.diff.added, changed: WROTE.diff.changed, removed: [] },
  };
}
function keptSaid() {
  var said = syncedSaid();
  said.kept = 2;
  said.complete = false;
  return said;
}
function declinedSaid(why) {
  return {
    came: "declined", pipeline: "Customers", table: "customers", path: "data/customers.csv", rows: 4, fingerprint: "f2",
    added: 0, changed: 0, removed: 0, kept: 0, refused: [], refused_count: 0, written: 0, complete: false, none: "", why: why,
  };
}
function reshapedOutput() {
  return { changed: ["The column `age` is new."], contract: SYNCED, text: "next", asked: "next asked", was: "was" };
}
function nextAsksStep() {
  return { key: "asks", must: true, do: "text.put", with: { parts: [{ from: "connect-next.md", with: {
    changed: "- The column `age` is new.", was: "was",
    rows: "4", format: "csv", columns: "- `name`: text, said in 3 rows, 3 different, the longest 5 letters",
    sample: [{ from: "connect/names.md" }], floor: "next asked", again: [],
  } }] } };
}
function reshapedWaitedSteps() {
  return [
    done("contract", "sync.contract", GOT), done("read", "source.read", READ2), done("shape", "sync.shape", reshapedOutput()),
    done("asks", "text.put", { text: "Propose." }), done("turn", "agent.task", { available: false }),
    done("shown", "connect.shown", { place: 61 }), done("waits", "inbox.tell", {}),
  ];
}
function reshapedWaited(data) {
  return reshapedWaitedSteps().concat([done("decided", "wait", { timed_out: false, event: { data: data } })]);
}
function reshapedApproved() {
  return reshapedWaited({ approved: true, contract: "" }).concat([
    done("approved", "connect.check", { wrong: [], contract: SYNCED, text: "next" }),
  ]);
}
function reshapedSteps() {
  return [
    contractStep(), roundReadStep(), shapeStep(), nextAsksStep(),
    { key: "turn", do: "agent.task", with: {
      slot: "", prompt: "Propose.", if_available: true, asking: "connect", within: "30m", hidden: ["data/customers.csv"],
    } },
    { key: "shown", must: true, do: "connect.shown", with: {
      project: "shop", path: "data/customers.csv", pipeline: "Customers", table: "customers", by: "", floor: true,
    } },
    { key: "waits", must: true, do: "inbox.tell", with: {
      to: "applier", why: "asked", once: "connect in_r1 asked", about: "in_r1", place: "connect:in_r1",
      says: "data/customers.csv changed its shape, and no agent proposed the next version of Customers: the factory's own guess waits for you to approve, change or decline it. Nothing is synced until you do.",
    } },
    { key: "decided", must: true, do: "wait", with: {
      event: "project.connect.decided", where: "event.data.instance == 'in_r1'", after: 61, timeout: "7d",
    } },
    { key: "approved", must: true, do: "connect.check", with: { project: "shop", read: READ2, floor: SYNCED, text: "", was: SYNCED } },
  ];
}
function everyContract() {
  var contract = JSON.parse(JSON.stringify(SYNCED));
  contract.sync.approve = "every";
  return contract;
}
function everyRound() {
  var got = JSON.parse(JSON.stringify(GOT));
  got.contract = everyContract();
  return [
    done("contract", "sync.contract", got), done("read", "source.read", READ2), done("shape", "sync.shape", { changed: [] }),
    done("plan", "sync.plan", PLAN),
  ];
}
function everySteps() {
  var given = { project: "shop", contract: everyContract(), fingerprint: "f2", since: 100 };
  return [
    contractStep(), roundReadStep(),
    { key: "shape", must: true, do: "sync.shape", with: { project: "shop", read: READ2, was: READ.columns, contract: everyContract() } },
    { key: "plan", must: true, do: "sync.plan", with: given },
    { key: "shown-changes", must: true, do: "connect.shown", with: {
      project: "shop", path: "data/customers.csv", pipeline: "Customers", table: "customers", by: "", floor: false, asks: "changes",
    } },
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

function listed(lines) {
  return "- " + lines.join("\n- ");
}

// What an agent is asked in: for a table, in the words of connect.md, kept once or in sync as asked; for the next
// version of a contract in force (`next`: what it was and what changed of the file), in those of connect-next.md.
function asking(about, read, floor, wrong, next) {
  var again = wrong.length ? [{ from: "connect/again.md", with: { wrong: listed(wrong) } }] : [];
  var common = { rows: String(read.rows), format: read.format, columns: columnsSaid(read), sample: sampleSaid(read), floor: floor.asked };
  if (next) {
    var said = { changed: listed(next.changed), was: next.was };
    for (var key in common) said[key] = common[key];
    said.again = again;
    return { parts: [{ from: "connect-next.md", with: said }] };
  }
  common.kept = [{ from: about.sync ? "connect/synced.md" : "connect/once.md" }];
  common.again = again;
  return { parts: [{ from: "connect.md", with: common }] };
}

// What a contract is checked with: held to the file, how it is kept, and the version in force where it is the next.
function checking(about, read, floor, said, next) {
  var given = { project: about.project, read: read, floor: floor };
  if (about.sync && !next) given.when = about.when || "asked";
  for (var key in said) given[key] = said[key];
  if (next) given.was = next.contract;
  return given;
}

// One agent asked for a contract, and its answer checked: what it proposed where it checked.
function proposed(s, about, read, floor, n, wrong, next) {
  var asks = s.need(n === 1 ? "asks" : "asks-2", "text.put", asking(about, read, floor, wrong, next));
  if (!asks) return null;
  // An agent that cannot answer (the built-in assistant, a program signed out) leaves the floor offered, never a failure.
  var turn = s.tried(n === 1 ? "turn" : "turn-2", "agent.task", {
    slot: about.agent || "", prompt: asks.text, if_available: true, asking: n === 1 ? "connect" : "connect-2",
    within: about.within || "30m", hidden: [about.path],
  });
  if (!turn) return null;
  if (turn.failed || !turn.available) return { none: true };
  var checked = s.need(n === 1 ? "checked" : "checked-2", "connect.check", checking(about, read, floor.contract, { reply: turn.reply || "" }, next));
  if (!checked) return null;
  if (checked.wrong && checked.wrong.length) return { wrong: checked.wrong, by: turn.slot };
  return { contract: checked.contract, text: checked.text, by: turn.slot };
}

// The agent's proposal, asked once more where it was wrong; else the floor: what is offered, by whom.
function chosen(s, about, read, floor, next) {
  var first = proposed(s, about, read, floor, 1, [], next);
  if (!first) return null;
  var one = first;
  if (first.wrong) {
    one = proposed(s, about, read, floor, 2, first.wrong, next);
    if (!one) return null;
  }
  return one.contract ? { contract: one.contract, by: one.by || "", floor: false } : { contract: floor.contract, by: "", floor: true };
}

// Says that something waits for whoever asked, tells them in their inbox, and waits for their answer: what they
// answered (or that the time it waits went by), once they have.
function waitFor(s, about, me, what) {
  var shown = { project: about.project, path: about.path, pipeline: what.pipeline, table: what.table, by: what.by, floor: what.floor };
  if (what.asks) shown.asks = what.asks;
  var place = s.need(what.keys[0], "connect.shown", shown);
  if (!place) return null;
  var told = { to: "applier", why: "asked", says: what.says, once: "connect " + me + " " + what.once, about: me, place: "connect:" + me };
  if (!s.need(what.keys[1], "inbox.tell", told)) return null;
  // A round's changes and removals are heard by what they answer, so an answer to one is never another's.
  var where = "event.data.instance == '" + me + "'" + (what.asks ? " && event.data.asks == '" + what.asks + "'" : "");
  return s.need(what.keys[2], "wait", { event: "project.connect.decided", where: where, after: place.place, timeout: about.waits || "7d" });
}

function ended(came, contract, about, more) {
  var said = { came: came, pipeline: contract.name, table: contract.fills, path: about.path };
  for (var key in more) said[key] = more[key];
  return { end: came, said: said };
}

function connect(s, about, me) {
  var read = s.need("read", "source.read", { project: about.project, path: about.path, names_only: !!about.names_only });
  if (!read) return s.answer();
  var floorWith = { project: about.project, read: read };
  if (about.sync) floorWith.when = about.when || "asked";
  var floor = s.need("floor", "connect.floor", floorWith);
  if (!floor) return s.answer();
  var offered = chosen(s, about, read, floor, null);
  if (!offered) return s.answer();
  var contract = offered.contract;
  var says = (offered.floor ? "No agent proposed a contract for " + about.path + ": the factory's own guess" : offered.by + "'s contract for " + about.path)
    + " waits for you to approve, change or decline it.";
  // What opens the line: this connect's proposal and what came of it (`connect:<instance>`).
  var place = "connect:" + me;
  var decided = waitFor(s, about, me, {
    keys: ["shown", "waits", "decided"], pipeline: contract.name, table: contract.fills, by: offered.by, floor: offered.floor,
    says: says, once: "asked",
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
  var approved = s.need("approved", "connect.check", checking(about, read, floor.contract, { text: answer.contract || "" }, null));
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
  var when = (contract.sync || {}).when || "once";
  var synced = when === "asked" ? " It is kept in sync with the file: Sync now reads it again."
    : when !== "once" ? " It is kept in sync with the file, read again " + whenSaid(when) + ", and each time you press Sync now." : "";
  var told = contract.name + " is made: " + rows.added + (rows.added === 1 ? " row" : " rows") + " from " + about.path + left + "." + synced;
  if (!s.need("told", "inbox.tell", { to: "applier", why: "connected", says: told, once: "connect " + me + " loaded", about: me, place: place })) {
    return s.answer();
  }
  return ended("loaded", contract, about, {
    rows: rows.rows, added: rows.added, changed: 0, removed: 0, refused: rows.left || [], refused_count: rows.refused || 0, none: "",
    diff: { added: rows.shown || [], changed: [], removed: [] }, fingerprint: read.fingerprint, complete: true,
  });
}

function plural(n, one) {
  return n + " " + (n === 1 ? one : one + "s");
}

// What a round comes to where it writes nothing, or nothing more.
function unwritten(came, contract, read, more) {
  var said = {
    came: came, pipeline: contract.name, table: contract.fills, path: contract.source.path, rows: read.rows, fingerprint: read.fingerprint,
    added: 0, changed: 0, removed: 0, kept: 0, refused: [], refused_count: 0, written: 0, complete: false, none: "",
  };
  for (var key in more) said[key] = more[key];
  return { end: came, said: said };
}

// Past the time it waits, nothing more is written, and whoever began it is told.
function lapsed(s, me, contract, read) {
  var says = "Nobody answered the round of " + contract.name + " in the time it waits: nothing more of it was written.";
  if (!s.need("expired", "inbox.tell", { to: "applier", why: "connected", says: says, once: "connect " + me + " expired", about: me, place: "connect:" + me })) {
    return s.answer();
  }
  return unwritten("expired", contract, read, { why: "" });
}

function round(s, about, me) {
  var got = s.need("contract", "sync.contract", { project: about.project, pipeline: about.pipeline });
  if (!got) return s.answer();
  var contract = got.contract;
  var path = contract.source.path;
  var read = s.need("read", "source.read", { project: about.project, path: path, names_only: !!about.names_only, empty: true });
  if (!read) return s.answer();
  if (got.fingerprint && got.fingerprint === read.fingerprint) {
    return unwritten("same", contract, read, { complete: true, none: "the file is as it was when it was last synced" });
  }
  var shape = s.need("shape", "sync.shape", { project: about.project, read: read, was: got.columns, contract: contract });
  if (!shape) return s.answer();
  if ((shape.changed || []).length) {
    var next = { was: shape.was, changed: shape.changed, contract: contract };
    var offered = chosen(s, about, read, shape, next);
    if (!offered) return s.answer();
    var says = (offered.floor ? path + " changed its shape, and no agent proposed the next version of " + contract.name + ": the factory's own guess"
      : offered.by + "'s next version of " + contract.name + ", " + path + " having changed its shape,")
      + " waits for you to approve, change or decline it. Nothing is synced until you do.";
    var decided = waitFor(s, about, me, {
      keys: ["shown", "waits", "decided"], pipeline: contract.name, table: contract.fills, by: offered.by, floor: offered.floor,
      says: says, once: "asked",
    });
    if (!decided) return s.answer();
    if (decided.timed_out) return lapsed(s, me, contract, read);
    var answer = (decided.event || {}).data || {};
    if (!answer.approved) return unwritten("declined", contract, read, { why: answer.why || "" });
    var approved = s.need("approved", "connect.check", checking(about, read, shape.contract, { text: answer.contract || "" }, next));
    if (!approved) return s.answer();
    if (approved.wrong && approved.wrong.length) return s.fail("approved-wrong", "What was approved is refused: " + approved.wrong.join("; "));
    if (!s.need("reshaped", "sync.reshape", { project: about.project, pipeline: about.pipeline, contract: approved.contract })) return s.answer();
    contract = approved.contract;
  }
  var given = { project: about.project, contract: contract, fingerprint: read.fingerprint, since: got.since };
  var plan = s.need("plan", "sync.plan", given);
  if (!plan) return s.answer();
  var sync = contract.sync || {};
  var removes = sync.deletes === "keep" ? 0 : plan.removes;
  var counts = plural(plan.adds, "row") + " to add, " + plural(plan.changes, "row") + " to change and " + plural(removes, "row") + " to take away";
  var waited = { pipeline: contract.name, table: contract.fills, by: "", floor: false };
  // A pipeline that approves every round is asked before anything is written, removals and all.
  var every = sync.approve === "every" && plan.adds + plan.changes + removes > 0;
  if (every) {
    waited.keys = ["shown-changes", "waits-changes", "allowed"];
    waited.asks = "changes";
    waited.once = "changes";
    waited.says = "A round of " + contract.name + " from " + path + " waits for you: " + counts + ". Approve it, or decline it and nothing is written.";
    var allowed = waitFor(s, about, me, waited);
    if (!allowed) return s.answer();
    if (allowed.timed_out) return lapsed(s, me, contract, read);
    var yes = (allowed.event || {}).data || {};
    if (!yes.approved) return unwritten("declined", contract, read, { why: yes.why || "" });
  }
  var wrote = s.need("wrote", "sync.write", given);
  if (!wrote) return s.answer();
  var removed = { removed: 0, rows: [] };
  var kept = 0;
  if (removes > 0) {
    var go = true;
    if (plan.guarded && !every) {
      waited.keys = ["shown-removals", "waits-removals", "guarded"];
      waited.asks = "removals";
      waited.once = "removals";
      waited.says = contract.name + ": " + plan.why + ", the file having none of them. Approve it to take them away into the Trash, or decline it and they stay.";
      var guarded = waitFor(s, about, me, waited);
      if (!guarded) return s.answer();
      go = !guarded.timed_out && ((guarded.event || {}).data || {}).approved === true;
    }
    if (go) {
      removed = s.need("removed", "sync.remove", given);
      if (!removed) return s.answer();
    } else {
      kept = removes;
    }
  }
  var written = wrote.added + wrote.changed + removed.removed;
  var took = s.need("done", "sync.done", { project: about.project, written: written });
  if (!took) return s.answer();
  var over = (wrote.overwritten || []).length;
  var itself = BEGAN[about.began || "asked"];
  var told = contract.name + " is synced from " + path + (itself ? " " + itself : "") + ": " + wrote.added + " added, " + wrote.changed + " changed, " + removed.removed + " removed"
    + (wrote.refused ? ", " + plural(wrote.refused, "value") + " left out" : "") + "."
    + (over ? " " + plural(over, "row") + " written here since the last sync " + (over === 1 ? "was" : "were") + " made what the file says." : "")
    + (kept ? " " + plural(kept, "row") + " the file has not got " + (kept === 1 ? "stays" : "stay") + ", as you asked." : "")
    + (about.late ? " " + about.late : "");
  // A round begun by itself is told in one line of its pipeline's, raised each round and saying the latest.
  var of = itself ? about.pipeline : me;
  if (!s.need("told", "inbox.tell", { to: "applier", why: "connected", says: told, once: "connect " + me + " synced", about: of, place: "connect:" + me })) {
    return s.answer();
  }
  var said = {
    came: "synced", pipeline: contract.name, table: contract.fills, path: path, rows: read.rows, fingerprint: read.fingerprint,
    added: wrote.added, changed: wrote.changed, removed: removed.removed, kept: kept, refused: wrote.left || [], refused_count: wrote.refused || 0,
    written: written, complete: kept === 0, none: "", overwritten: wrote.overwritten || [], took: took.took,
  };
  if (sync.history !== false) said.diff = { added: wrote.diff.added, changed: wrote.diff.changed, removed: removed.rows || [] };
  return { end: "synced", said: said };
}

// What began a round by itself, as its line says it.
var BEGAN = { every: "on its timer", at: "at its time of day", watch: "as the file changed" };

// When a file kept in sync by itself is read again, in words: `every 1h`, `at 02:00 Europe/Zagreb`, `as it changes`.
function whenSaid(when) {
  return when === "watch" ? "as it changes" : when;
}

function next(view) {
  var about = view.about || {};
  var me = (view.instance || {}).id || "";
  var s = new Steps(view);
  if (!about.pipeline) return connect(s, about, me);
  var answer = round(s, about, me);
  // A round begun by itself says what began it, and why late where it was.
  if (answer.end && BEGAN[about.began || "asked"]) answer.said.began = about.began;
  if (answer.end && about.late) answer.said.late = about.late;
  return answer;
}
