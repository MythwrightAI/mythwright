// std/tests: a project's tests, run for one card where its work is, as a gate
// the card goes on past only once they pass. A segment: a row of the
// project's `segments` names it, and the fleet lays one in at `stage=work
// order=25` where the project names its test command (`tests` of
// `std/fleet`), after the work is kept and before it is handed on.
//
// What it does is this file, which a person may copy and change, and the
// row's cells:
//
// - `command`: what is run, where the card is worked (`in` says otherwise).
// - `stop_after`: how long it may run. Past it, it is stopped and the card
//   does not pass: a run that never ends is the card's to mend.
// - `at_once`: how many cards run it at once in the project, as places of
//   a pool (`std/pool`); others wait their turn. 0 is as many as come.
// - `record_to`: the table each run is kept in, which the conductor's
//   checker reads (`std/ready`).
// - `fails` (in `with`): `back`, the card goes back to whoever worked it
//   with the end of what was printed (the owner's default); `left`, it
//   stays for a person.
// - `rounds`: how often it goes back, or is run again, before a person is
//   asked.
//
// A run the machine ended is not the card's failure: one that ends with a
// code `machine` lists (137, a program killed from outside) or with no
// code at all, never having been stopped here, is run again (`again`),
// counted apart from the card going back, and kept as `cut`.
// What is said is its words (`std/prompts/tests/`).

var meta = {
  name: "std/tests",
  version: "3",
  description: "Runs a project's tests for one card where its work is: it goes on only where they pass, back with what they printed where they fail, and again where the machine cut them off.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project it works in." },
    { name: "item", label: "Card", kind: "text", sentence: "The card." },
    { name: "title", label: "Title", kind: "text", default: "", sentence: "What the card is called." },
    { name: "labels", label: "Labels", kind: "text", default: "", sentence: "The labels it holds, with a comma between." },
    { name: "command", label: "Command", kind: "text", default: "", sentence: "The test command, run by a shell where `in` says." },
    { name: "in", label: "Where to run", choices: ["card", "project"], kind: "text", default: "card", sentence: "Where the command is run: `card` or `project`." },
    { name: "record_to", label: "Where to record", kind: "text", default: "", sentence: "A table of the project each run is kept in." },
    { name: "warn_after", label: "Warn after", kind: "text", default: "", sentence: "How long it may run before somebody is told, as `20m`." },
    { name: "stop_after", label: "Stop after", kind: "text", default: "", sentence: "How long it may run before it is stopped and does not pass, as `1h`; no limit if empty." },
    { name: "at_once", label: "At once", kind: "number", default: 1, sentence: "How many cards of the project run it at once; the rest wait their turn. As many as come, if 0." },
    { name: "pool", label: "Pool", kind: "text", default: "tests", sentence: "What the places it takes are called, after the project's name: cards of rows that say the same wait for each other." },
    { name: "fails", label: "When tests fail", choices: ["back", "left"], kind: "text", default: "back", sentence: "What becomes of a card whose tests did not pass: `back` to whoever worked it, or `left` for a person." },
    { name: "machine", label: "Exit codes to retry", kind: "list", default: [137], sentence: "The exit codes that say the machine ended the run, not the tests: it is run again and not counted against the card. 137 is a program killed from outside (out of memory)." },
    { name: "tail", label: "Output characters to keep", kind: "number", default: 1200, sentence: "How many characters of the end of what a failing run printed the card goes back with." },
    { name: "asking", label: "Card round", kind: "text", default: "", sentence: "Which coming of the card this is." },
    { name: "worktree", label: "Worktree", kind: "flag", default: false, sentence: "Whether the card is worked in a place of its own." },
  ],
  does: [
    "place.changed", "segments.where", "instance.start", "shell", "place.head", "segments.recorded", "record.add",
    "text.put",
  ],
  holds: ["shell", "projects", "records", "blueprints"],
  // What it says: asking for a place and giving it back, and that a run goes on past `warn_after`.
  requires: ["emit:pool.asked", "emit:pool.released", "emit:card.slow"],
  ends: ["on", "back", "again", "left"],
  // It keeps nothing as it goes: begun again where the daemon stopped, the
  // command runs again from its start, and a run cut off says nothing.
  keeps_nothing: true,
  cases: [
    {
      name: "a card whose tests pass goes on, its place given back and its run kept",
      view: { about: about({}), done: ran({ status: "ended", output: { code: 0, stdout: "85 passed", stderr: "", duration_ms: 9000 } }).concat(released()) },
      answer: { end: "on", said: { came: "on", result: "passed" } },
    },
    {
      name: "a card whose tests fail goes back with the owner's words and the end of what they printed",
      view: { about: about({}), done: ran({ status: "failed", why: "exited with code 1: 3 of 85 failed", output: { code: 1, stdout: "3 of 85 failed", stderr: "", duration_ms: 9000 } })
        .concat(released()).concat([{ key: "words", do: "text.put", status: "ended", output: { text: "Tests must be passing." } }]) },
      answer: { end: "back", said: { came: "back", says: "Tests must be passing.", result: "failed" } },
    },
    {
      name: "a child ended for memory is reported on the card even after passing tests fill the tail",
      view: { about: about({ tail: 4 }), done: ran({ status: "failed", output: {
        code: 1, stdout: "85 passed", memory: "The build was ended for lack of memory at 8 GB of 8 GB."
      } }).concat(released()).concat([{ key: "words", do: "text.put", status: "ended", output: { text: "Tests failed." } }]) },
      answer: { end: "back", said: { came: "back", says: "Tests failed.\nThe build was ended for lack of memory at 8 GB of 8 GB.", result: "failed" } },
    },
    {
      name: "a cut run keeps the memory diagnosis when given again",
      view: { about: about({}), done: ran({ status: "failed", output: {
        code: 137, memory: "The build was ended for lack of memory at 8 GB of 8 GB."
      } }).concat(released()).concat([{ key: "words", do: "text.put", status: "ended", output: { text: "Cut off." } }]) },
      answer: { end: "again", said: { came: "again", why: "Cut off.\nThe build was ended for lack of memory at 8 GB of 8 GB.", result: "cut" } },
    },
    {
      name: "a run the machine killed is run again and does not count as a failure",
      view: { about: about({}), done: ran({ status: "failed", why: "exited with code 137", output: { code: 137, stdout: "", stderr: "", duration_ms: 9000 } })
        .concat(released()).concat([{ key: "words", do: "text.put", status: "ended", output: { text: "Cut off." } }]) },
      answer: { end: "again", said: { came: "again", why: "Cut off.", result: "cut" } },
    },
    {
      name: "a run stopped past its time does not pass",
      view: { about: about({ stop_after: "1h" }), done: ran({ status: "failed", why: "ran past 1h and was stopped", output: { code: null, stopped: "1h", stdout: "", stderr: "", duration_ms: 3600000 } })
        .concat(released()).concat([{ key: "words", do: "text.put", status: "ended", output: { text: "Too long." } }]) },
      answer: { end: "back", said: { came: "back", says: "Too long.", result: "failed" } },
    },
    {
      name: "a card waits for a place before its tests are run, and they are run with the row's limit",
      view: { about: about({ stop_after: "1h", warn_after: "20m" }), done: [
        { key: "where", do: "place.changed", status: "ended", output: { dir: ".lanes/shop-1", there: true } },
        { key: "at", do: "segments.where", status: "ended", output: { runs: true, dir: ".lanes/shop-1" } },
        { key: "pool", do: "instance.start", status: "ended", output: { instance: "in_pool1" } },
        { key: "place", do: "wait", status: "ended", output: {} },
      ] },
      answer: { do: [
        { key: "where", do: "place.changed", with: { item: "shop-1", stat: false } },
        { key: "at", do: "segments.where", must: true, with: { item: "shop-1", command: "cargo test", in: "card", dir: ".lanes/shop-1", there: true, worktree: true } },
        { key: "pool", do: "instance.start", must: true, with: { blueprint: "std/pool", key: "pool-tests", wait: true, params: { name: "shop:tests", project: "shop", limit: 1 } } },
        { key: "place", do: "wait", must: true, with: { event: "pool.granted", where: "event.data.to == instance.id && event.source.instance == 'in_pool1'", say: { topic: "pool.asked", pool: "shop:tests", about: "shop-1" } } },
        { key: "ran", do: "shell", with: { run: "cargo test", cwd: ".lanes/shop-1", env: { CARD: "shop-1", CARD_TITLE: "Add a cart", CARD_LABELS: "" }, stop_after: "1h" },
          watch: [{ after: "20m", emit: { topic: "card.slow", card: "shop-1", project: "shop", title: "Add a cart", command: "cargo test", after: "20m", running_ms: "${self.duration_ms}", asking: "" } }] },
      ] },
    },
    {
      name: "a card with no place of its own to run in is left for a person, and nothing is run",
      view: { about: about({}), done: [
        { key: "where", do: "place.changed", status: "ended", output: { dir: "", there: false } },
        { key: "at", do: "segments.where", status: "ended", output: { runs: false, why: "shop-1: `cargo test` was not run" } },
      ] },
      answer: { end: "left", said: { came: "left", says: "shop-1: `cargo test` was not run" } },
    },
  ],
};

// What the cases are played with: a card of `shop` worked in a place of its own, one at a time.
function about(more) {
  var all = {
    project: "shop", item: "shop-1", title: "Add a cart", labels: "", command: "cargo test", in: "card",
    record_to: "", warn_after: "", stop_after: "", at_once: 1, pool: "tests", fails: "back", machine: [137],
    tail: 1200, asking: "", worktree: true,
  };
  Object.keys(more).forEach(function (name) { all[name] = more[name]; });
  return all;
}
function ran(shell) {
  shell.key = "ran";
  shell.do = "shell";
  return [
    { key: "where", do: "place.changed", status: "ended", output: { dir: ".lanes/shop-1", there: true } },
    { key: "at", do: "segments.where", status: "ended", output: { runs: true, dir: ".lanes/shop-1" } },
    { key: "pool", do: "instance.start", status: "ended", output: {} },
    { key: "place", do: "wait", status: "ended", output: {} },
    shell,
  ];
}
function released() {
  return [{ key: "given-back", do: "emit", status: "ended", output: {} }];
}

var WAIT = {};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has ended.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
// A step the run cannot go on without: one that fails fails the run.
Steps.prototype.need = function (key, does, given, more) {
  this.decided.push(decision(key, does, given, more, true));
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};
// A step that may fail: the step as it ended, either way.
Steps.prototype.may = function (key, does, given, more) {
  this.decided.push(decision(key, does, given, more, false));
  var one = this.done[key];
  if (!one || one.status === "in hand" || !one.status) throw WAIT;
  return one;
};

function decision(key, does, given, more, must) {
  var one = { key: key, do: does, with: given };
  if (must) one.must = true;
  Object.keys(more || {}).forEach(function (name) { one[name] = more[name]; });
  return one;
}

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

// The end of what a run printed, both where it goes and where errors go, so many characters at most.
function tail(output, most) {
  var all = [or(output.stdout, ""), or(output.stderr, "")].filter(function (one) { return String(one).trim() !== ""; }).join("\n");
  return most > 0 && all.length > most ? all.slice(all.length - most) : all;
}

// What a run came to: `passed`, `failed` (by the tests, or past its time), or `cut` (the machine ended it).
function outcome(ran, machine) {
  if (ran.status === "ended") return "passed";
  var output = ran.output || {};
  if (output.stopped) return "stopped";
  var code = output.code;
  if (code === null || code === undefined) return output.duration_ms === undefined ? "unrun" : "cut";
  return machine.map(Number).indexOf(Number(code)) >= 0 ? "cut" : "failed";
}

function tested(s, about) {
  var item = about.item, project = about.project, command = or(about.command, "");
  var where = s.may("where", "place.changed", { item: item, stat: false });
  var place = where.status === "ended" ? where.output || {} : {};
  var at = s.need("at", "segments.where", {
    item: item, command: command, in: about.in, dir: or(place.dir, ""), there: or(place.there, true),
    worktree: about.worktree,
  });
  if (command.trim() === "" || !at.runs) {
    return { came: "left", says: or(at.why, item + ": its row names no test command, and nothing was run") };
  }
  // A place in the project's pool of them, waited for: so many run at once, never unbounded.
  var pool = project + ":" + or(about.pool, "tests"), places = Number(or(about.at_once, 1));
  if (places > 0) {
    var stood = s.need("pool", "instance.start", {
      blueprint: "std/pool", key: "pool-" + or(about.pool, "tests"), wait: true,
      params: { name: pool, project: project, limit: places },
    });
    // The place is taken from the pool this step started or found, by the instance the runner says said so, and
    // from nobody else who may say `pool.granted`: the pool is an instance of its own, of no card's tree, and its
    // topic says only that whoever said it may say that topic (card 1645).
    var held = "event.data.to == instance.id";
    if (/^[A-Za-z0-9_-]+$/.test(or(stood.instance, ""))) held += " && event.source.instance == '" + stood.instance + "'";
    s.need("place", "wait", {
      event: "pool.granted", where: held,
      say: { topic: "pool.asked", pool: pool, about: item },
    });
  }
  var shell = {
    run: command, cwd: at.dir, env: { CARD: item, CARD_TITLE: or(about.title, ""), CARD_LABELS: or(about.labels, "") },
  };
  if (or(about.stop_after, "") !== "") shell.stop_after = about.stop_after;
  var more = {};
  if (or(about.warn_after, "") !== "") {
    more.watch = [{ after: about.warn_after, emit: {
      topic: "card.slow", card: item, project: project, title: or(about.title, ""), command: command,
      after: about.warn_after, running_ms: "${self.duration_ms}", asking: or(about.asking, ""),
    } }];
  }
  var ran = s.may("ran", "shell", shell, more);
  if (places > 0) s.need("given-back", "emit", { topic: "pool.released", pool: pool, as: "" });
  var output = ran.output || {};
  var came = outcome(ran, or(about.machine, [137]));
  if (came === "unrun") return { came: "left", says: item + ": `" + command + "` could not be run: " + or(ran.why, "") };
  var result = came === "passed" ? "passed" : came === "cut" ? "cut" : "failed";
  if (or(about.record_to, "") !== "") kept(s, about, at, ran, result);
  if (came === "passed") return { came: "on", result: result };
  var holes = {
    card: item, command: command, code: String(or(output.code, "")), stop_after: or(about.stop_after, ""),
    printed: tail(output, Number(or(about.tail, 1200))) || (output.memory ? "" : or(ran.why, "")),
  };
  var file = came === "cut" ? "tests/cut.md" : came === "stopped" ? "tests/stopped.md" : "tests/failed.md";
  var words = s.need("words", "text.put", { parts: [{ from: file, with: holes }] }).text;
  // The diagnosis belongs to the step, outside the limit on what the command printed.
  if (output.memory) words += "\n" + output.memory;
  if (came === "cut") return { came: "again", why: words, result: result };
  var fails = or(about.fails, "back") === "left" ? "left" : "back";
  return { came: fails, says: words, result: result };
}

// Each run kept as a row of the table the row names: passed, failed, or cut by the machine.
function kept(s, about, at, ran, result) {
  var output = ran.output || {};
  var head = s.may("head", "place.head", { item: about.item, dir: at.dir });
  var row = s.need("row", "segments.recorded", {
    item: about.item, command: about.command, ok: result === "passed", code: or(output.code, ""),
    duration_ms: or(output.duration_ms, 0), printed: or(output.stdout, ""), also: tail({ stdout: output.stderr, stderr: output.memory }, 0),
    why: ran.status === "ended" ? "" : or(ran.why, ""),
    commit: head.status === "ended" ? or((head.output || {}).commit, "") : "",
  });
  var fields = row.row || {};
  fields.result = result;
  s.may("kept", "record.add", {
    collection: about.record_to, fields: fields, by_hand: false, declaring: {
      title: { type: "text", indexed: true }, day: { type: "date" }, time: { type: "text" },
      card: { type: "record", of: "board" }, result: { type: "choice", of: ["passed", "failed", "cut"] },
      code: { type: "number" }, seconds: { type: "number" }, command: { type: "text" }, commit: { type: "text" },
      printed: { type: "text", hidden: true },
    },
  });
}

function next(view) {
  var s = new Steps(view);
  try {
    var said = tested(s, view.about || {});
    return { end: said.came, said: said };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
