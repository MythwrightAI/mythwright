// std/milestone: a gate for one release of a project's board (card 1425, spec
// @-topics-1377), started once a release, the next started by the one before.
// A build of many cards is a dozen gates a person sees, not every card.
//
// It waits until every card of its release is done: the board read, its cards
// asked whether each is passed (`items.passed`), and, where some are not yet,
// a card moved on the board waited for (or `every`, where none moves). Then its
// checks run: the application's check command (`command`, a program and its
// arguments, run with no shell). A person presses on a short demo of it in the
// channel under the project's `guided`, or under any mode where a check
// failed; under `autopilot` a release whose checks pass goes on with no press.
// Changes asked are cards of the release, a line each, with the person's words
// as their reason, and it waits for those too. Only Approve releases it: words
// with no choice leave its gate standing.
//
// Passed, the release is said released, the next planned release's cards that
// wait on nothing still open are made ready (`build.start`), and the next
// release's milestone is started. Under `agent` and `direct` no milestone runs.
//
//   mw apply std/milestone --project shop --key milestone-1 --param release=shop-releases-1 \
//       --param 'command=["cargo","xtask","check"]'

// What the cases are shown: two releases, and three cards of them.
var RELEASES = [
  { id: "shop-releases-1", title: "Alpha", state: "planned", target: "2026-12-20" },
  { id: "shop-releases-2", title: "Beta", state: "planned", target: "2027-01-10" },
];
var BOARD = {
  first: "backlog", last: "done", columns: ["backlog", "ready", "doing", "review", "done"],
  items: [
    { id: "shop-1", title: "Shelves", status: "done", release: "shop-releases-1" },
    { id: "shop-2", title: "Paint", status: "doing", release: "shop-releases-1" },
    { id: "shop-3", title: "Sign", status: "backlog", release: "shop-releases-2" },
  ],
};

var meta = {
  name: "std/milestone",
  version: 2,
  description: "A gate for one release of a project's board: it waits until the release's cards are done, runs its checks, asks a person where the mode says, and starts the next release.",
  takes: [
    { name: "project", label: "Project", kind: "text", says: "The project whose board it is." },
    { name: "release", label: "Release", kind: "text", says: "The release, by its row's id in the board's `releases`." },
    { name: "title", label: "Title", kind: "text", default: "", says: "What the release is called, as its gate says it; its row's title where none is said." },
    { name: "channel", label: "Channel", kind: "text", default: "", says: "Where its gate is asked; the project's own channel where none is named." },
    { name: "mode", label: "Gate mode", choices: ["", "guided", "autopilot"], kind: "text", default: "", says: "How its gate is pressed, where it is not the project's mode (`run-mode`): `guided`, a person presses it; `autopilot`, it passes as its checks pass. It asks more people than the project's mode and never fewer: under the project's `guided` a person presses, whatever it says." },
    { name: "command", label: "Command", kind: "list", default: [], says: "The application's check command, a program and its arguments, run with no shell where the release's cards are done; none, no command." },
    { name: "demo", label: "Demo", kind: "text", default: "", says: "How a person sees the release working, said with its gate: a short demo." },
    { name: "next", label: "Next", kind: "text", default: "", says: "The release after it, by its row's id; the first planned release after it, by its target, where none is said." },
    { name: "every", label: "Interval", kind: "text", default: "1h", says: "How long it waits for a card of the board to move before it reads the board again, as `1h`." },
  ],
  does: ["rows.read", "board.list", "items.passed", "shell", "channel.post", "board.add", "record.update", "build.start"],
  holds: ["board", "records", "projects", "channels", "blueprints"],
  ends: ["released", "stopped"],
  cases: [
    {
      name: "it reads its project's mode and its board first",
      view: { about: about({}), instance: { id: "in_m1" }, done: [] },
      answer: { do: [modeOf_()] },
    },
    {
      name: "a release whose cards are not all done waits for a card to move",
      view: { about: about({}), instance: { id: "in_m1" }, done: [
        ended("mode", "rows.read", { rows: [] }), ended("releases", "rows.read", { rows: RELEASES }),
        ended("board-0", "board.list", BOARD), ended("passed-0", "items.passed", { came: "waiting", waiting: ["shop-2"] }),
      ] },
      answer: { do: [modeOf_(), releasesOf(), {
        key: "moved-0", must: true, do: "wait", with: { event: "board.item.moved", where: "event.data.project == 'shop'", timeout: "1h" },
      }, boardOf(0), passedOf(0)] },
    },
  ],
};

function about(more) {
  var given = { project: "shop", release: "shop-releases-1", title: "", channel: "", mode: "", command: [], demo: "", next: "", every: "1h" };
  for (var key in more) given[key] = more[key];
  return given;
}
function ended(key, does, output) {
  return { key: key, do: does, status: "ended", output: output };
}
function modeOf_() {
  return { key: "mode", do: "rows.read", with: { project: "shop", collection: "run-mode" } };
}
function releasesOf() {
  return { key: "releases", must: true, do: "rows.read", with: { project: "shop", collection: "releases" } };
}
function boardOf(n) {
  return { key: "board-" + n, must: true, do: "board.list", with: { project: "shop" } };
}
function passedOf(n) {
  return { key: "passed-" + n, must: true, do: "items.passed", with: {
    items: ["shop-1", "shop-2"], rows: [BOARD.items[0], BOARD.items[1]], passes: "done", waits: ["backlog", "ready", "doing", "review"],
  } };
}

var WAIT = {};

function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
Steps.prototype.need = function (key, does, given, each) {
  var one = { key: key, must: true, do: does, with: given };
  if (each) one.each = each;
  this.decided.push(one);
  var done = this.done[key];
  if (!done || done.status !== "ended") throw WAIT;
  return done.output || {};
};
Steps.prototype.tried = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given });
  var done = this.done[key];
  if (!done || done.status === "in hand") throw WAIT;
  if (done.status === "ended") return done.output || {};
  return { failed: done.why || "it failed" };
};
// Both, the second begun once the first is: a wait listening before what it waits for is asked.
Steps.prototype.both = function (first, second) {
  this.decided.push(first, second);
  var a = this.done[first.key], b = this.done[second.key];
  if (!a || a.status !== "ended" || !b || b.status !== "ended") throw WAIT;
  return a.output || {};
};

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

// The most times one run reads the board before it hands the rest on: four decisions each, well under 256.
var MOST_READS = 40;

function releaseOf(item) {
  return item.release || (item.more || {}).release || "";
}

// The release after `id`: the first planned one after it by its target, or the first planned one after it as listed.
function after(rows, id) {
  var at = -1;
  for (var i = 0; i < rows.length; i++) if (rows[i].id === id) at = i;
  var mine = at >= 0 ? rows[at] : {};
  var later = rows.filter(function (row, n) {
    if (row.id === id || (row.state && row.state !== "planned")) return false;
    if (mine.target && row.target) return row.target > mine.target;
    return n > at;
  });
  later.sort(function (a, b) { return String(a.target || "~").localeCompare(String(b.target || "~")); });
  return later[0] || null;
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var me = (view.instance || {}).id || "milestone";
  try {
    var mode = modeUnder(about.mode, function () { return s.tried("mode", "rows.read", { project: about.project, collection: "run-mode" }); });
    if (mode === "agent" || mode === "direct") return { end: "stopped", said: { unguided: mode } };
    var releases = s.need("releases", "rows.read", { project: about.project, collection: "releases" }).rows || [];
    var row = releases.filter(function (one) { return one.id === about.release; })[0] || {};
    var title = about.title || row.title || about.release;
    var cards = [], board = {};
    for (var round = 0, n = 0; ; round++, n++) {
      // Until every card of the release is done: the board read, and a card moved waited for where some are not.
      for (; ; n++) {
        if (n >= MOST_READS) {
          var rest = s.need("rest", "call", { blueprint: "std/milestone", as: "rest", with: about });
          return { end: rest.stopped ? "stopped" : "released", said: rest };
        }
        // A card moved is listened for before the board is read, so one that moves in between is heard.
        var moved = { key: "moved-" + n, must: true, do: "wait", with: { event: "board.item.moved", where: "event.data.project == '" + about.project + "'", timeout: about.every || "1h" } };
        s.decided.push(moved);
        board = s.need("board-" + n, "board.list", { project: about.project });
        cards = (board.items || []).filter(function (item) { return releaseOf(item) === about.release; });
        if (!cards.length) break;
        var waits = (board.columns || []).filter(function (column) { return column !== board.last; });
        var passed = s.need("passed-" + n, "items.passed", {
          items: cards.map(function (card) { return card.id; }), rows: cards, passes: board.last, waits: waits,
        });
        if (passed.came === "passed") break;
        if ((s.done[moved.key] || {}).status !== "ended") throw WAIT;
      }
      // Its checks: the application's check command, where it has one.
      var reasons = [];
      if ((about.command || []).length) {
        var ran = s.tried("check-" + round, "shell", { cmd: about.command });
        if (ran.failed) reasons.push("`" + about.command.join(" ") + "` did not pass: " + ran.failed);
        else if (ran.code !== 0) reasons.push("`" + about.command.join(" ") + "` ended " + ran.code + ": " + String(ran.stderr || ran.stdout || "").trim().split("\n").slice(-3).join(" "));
      }
      if (mode !== "guided" && !reasons.length) break;
      var body = "The release **" + title + "** has every card done (" + cards.length + ")" +
        (reasons.length ? ", and its checks did not pass:\n\n- " + reasons.join("\n- ") : ", and its checks passed.") +
        (about.demo ? "\n\nSee it working: " + about.demo : "") +
        "\n\nApprove it, or choose Changes asked and write them, a line each: each becomes a card of the release with your words.";
      var name = "m-" + me + "-" + (round + 1);
      var press = new Gate(s, round, name, about.channel || about.project, body, ["Approve", "Changes asked", "Stop"]).pressed();
      if (press.choice === "Stop") return { end: "stopped", said: { release: about.release, stopped: true } };
      if (press.choice === "Approve") break;
      // Changes asked come back as cards of the release, each with the person's words as its reason.
      var lines = press.comment.split("\n").map(function (line) { return line.replace(/^[-*\s]+/, "").trim(); }).filter(Boolean);
      if (!lines.length) lines = ["Changes asked at the release " + title];
      s.need("changes-" + round, "board.add", {}, lines.map(function (line) {
        return { project: about.project, title: line.slice(0, 120), body: "Asked at the milestone of " + title + ": " + line, fields: { release: about.release } };
      }));
    }
    s.need("released", "record.update", { id: about.release, fields: { state: "released" } });
    var then = about.next ? releases.filter(function (one) { return one.id === about.next; })[0] : after(releases, about.release);
    if (!then) return { end: "released", said: { release: about.release, cards: cards.length, next: null } };
    var built = s.need("built", "build.start", { project: about.project, release: then.id });
    s.need("next", "start", { blueprint: "std/milestone", as: "milestone-" + then.id, with: {
      project: about.project, release: then.id, channel: about.channel, mode: about.mode, command: about.command, every: about.every,
    } });
    return { end: "released", said: { release: about.release, cards: cards.length, next: then.id, ready: built.moved || [] } };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
