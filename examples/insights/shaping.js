// insights-shaping: what the insights pipelines' contracts cannot say of
// what came, said here. Each contract of examples/insights names it as
// its shape blueprint (`[shape] blueprint = "insights-shaping"`) and says
// which it shapes (`with = { shapes = "build" }`); it is handed what came
// (`data`) and gives back what the contract's fields are read from, or
// why nothing is written of it (`none`):
//
// - `build`: a build's title, from what it was and where it ran; its card,
//   where that card is on the board (one that is not is left out, so a
//   row is never refused for it); the days since `epoch`, where one
//   is given; and whether it began `warm` or `cold` (`warmth`, as
//   `cargo xtask build-times` reads it), said in its title, and left out
//   where it is neither: a build that does not say is not cold.
// - `deployment`: an install's title (when it was, in words), and what was
//   built and why in words.
// - `install`: the train an install marks installed, found by its release
//   (the first eight of the commit); nothing where no train of it is kept.
// - `train`: a train's release (its first eight), its title, its cards
//   added to those its row has (on the board), how long it has waited for
//   main (or that it is not there yet), and when it was installed where the
//   Deployments table says.
//
// A time is said as a date with its time (`2026-12-07T18:17:00+01:00`),
// which a date column keeps and sorts by; a title says it in words
// (`Dec 7, 6:17 PM`), as it was said.
//
// A step's output is kept with its run for as long as the run is, so each
// read keeps only the rows it decides on: the train its release names
// (`rows.keyed`, at most two rows), and the installs of that release
// (`rows.read` with `only`). Reading the tables whole kept the whole
// Merge-trains table in every round's step (card 1130).
//
//   mw blueprint load examples/insights/shaping.js

var meta = {
  name: "insights-shaping",
  description: "Shapes what is said of a build, an install and a train for the insights pipelines' contracts.",
  takes: [
    { name: "pipeline", kind: "text", sentence: "The pipeline it shapes for." },
    { name: "data", kind: "table", sentence: "What came." },
    { name: "shapes", kind: "text", sentence: "What it shapes: build, deployment, install or train." },
    { name: "board", kind: "text", default: "board", sentence: "The table whose records a build's `card` and a train's `cards` name." },
    { name: "trains", kind: "text", default: "merge-trains", sentence: "The table of trains." },
    { name: "deployments", kind: "text", default: "deployments", sentence: "The table of installs." },
    { name: "epoch", kind: "text", default: "", sentence: "A day (`2026-11-22`) a build's `days` counts from; nothing for none." },
  ],
  does: ["rows.keyed", "rows.read", "board.list"],
  ends: ["shaped"],
  cases: [
    {
      name: "a build is titled by what it was and where it ran, its card kept where it is on the board",
      view: {
        about: given("build", { kind: "build", built: "cli", where: "compare/target/work/web713", card: "shop-7", date: "2026-11-23", began: "6:00:00 PM CET" }, { epoch: "2026-11-22" }),
        done: [{ key: "card", do: "board.list", status: "ended", output: { ids: [] } }],
      },
      answer: { end: "shaped", said: { data: {
        kind: "build", built: "cli", where: "compare/target/work/web713", date: "2026-11-23", began: "6:00:00 PM CET",
        title: "build cli · web713", days: "1.750",
      } } },
    },
    {
      name: "a measured build says whether it began warm or cold, in its title too",
      view: { about: given("build", { kind: "measured", built: "everything", worktree: "slot-2", warmth: " Cold " }), done: [] },
      answer: { end: "shaped", said: { data: { kind: "measured", built: "everything", worktree: "slot-2", warmth: "cold", title: "measured everything · slot-2 · cold" } } },
    },
    {
      name: "a build that says neither warm nor cold is left without it",
      view: { about: given("build", { kind: "build", built: "cli", worktree: "main", warmth: "lukewarm" }), done: [] },
      answer: { end: "shaped", said: { data: { kind: "build", built: "cli", worktree: "main", title: "build cli · main" } } },
    },
    {
      name: "an install is titled when it was, and says what was built and why",
      view: { about: given("deployment", { commit: "abcdef0123", before: "99887766aa", subject: "Train 40", commits: ["abcdef0", "1234567"], at: "2026-12-01T18:17:00+01:00" }), done: [] },
      answer: { end: "shaped", said: { data: {
        commit: "abcdef0123", before: "99887766aa", subject: "Train 40", commits: ["abcdef0", "1234567"], at: "2026-12-01T18:17:00+01:00",
        title: "Dec 1, 6:17 PM", branch: "release", built: "built from abcdef01 of release: Train 40",
        why: "2 commits since 99887766: abcdef0 1234567",
      } } },
    },
    {
      name: "an install whose train is not kept marks nothing",
      view: {
        about: given("install", { commit: "abcdef0123", at: "2026-12-01T18:17:00+01:00" }),
        done: [{ key: "train", do: "rows.keyed", status: "ended", output: { row: null, rows: [], count: 0 } }],
      },
      answer: { end: "shaped", said: { none: "no train of abcdef01 is kept" } },
    },
    {
      name: "an install of a train kept marks it installed when it was",
      view: {
        about: given("install", { commit: "abcdef0123", at: "2026-12-01T18:17:00+01:00" }),
        done: [{ key: "train", do: "rows.keyed", status: "ended", output: { row: { id: "shop-merge-trains-9", release: "abcdef01" } } }],
      },
      answer: { end: "shaped", said: { data: { release: "abcdef01", installed: "2026-12-01T18:17:00+01:00" } } },
    },
    {
      name: "an install finds its train by its release alone, and never reads the table of trains whole",
      view: { about: given("install", { commit: "abcdef0123", at: "2026-12-01T18:17:00+01:00" }), done: [] },
      answer: { do: [{ key: "train", must: true, do: "rows.keyed", with: { collection: "merge-trains", cell: "release", says: "abcdef01" } }] },
    },
    {
      name: "a train reads only the installs of its release, and keeps only those",
      view: {
        about: given("train", { release: "abcdef0123" }),
        done: [{ key: "train", do: "rows.keyed", status: "ended", output: { row: null, rows: [], count: 0 } }],
      },
      answer: { do: [
        { key: "train", must: true, do: "rows.keyed", with: { collection: "merge-trains", cell: "release", says: "abcdef01" } },
        { key: "installs", do: "rows.read", with: {
          collection: "deployments", saying: { built: { starts: "built from abcdef01 " } }, only: ["chosen"],
        } },
      ] },
    },
    {
      name: "a train kept already has its cards added to, and its install found",
      view: {
        about: given("train", { release: "abcdef0123", cards: ["shop-2", "shop-9"], on_main: "yes", to_main_seconds: 90000 }),
        done: [
          { key: "train", do: "rows.keyed", status: "ended", output: { row: { id: "shop-merge-trains-9", release: "abcdef01", cards: ["shop-1"] } } },
          { key: "installs", do: "rows.read", status: "ended", output: { chosen: [{ title: "Dec 1, 6:17 PM", at: "2026-12-01T18:17:00+01:00", built: "built from abcdef01 of release" }] } },
          { key: "cards", do: "board.list", status: "ended", output: { ids: ["shop-2"] } },
        ],
      },
      answer: { end: "shaped", said: { data: {
        release: "abcdef01", cards: ["shop-1", "shop-2"], on_main: "yes", to_main_seconds: 90000, to_main: "1 d 1 h",
        installed: "2026-12-01T18:17:00+01:00",
      } } },
    },
    {
      name: "a train that landed is titled when, in words, and keeps its times as dates",
      view: {
        about: given("train", { release: "abcdef0123", landed: "2026-12-07T09:05:00+01:00", first_commit: "2026-12-06T23:40:12+01:00" }),
        done: [
          { key: "train", do: "rows.keyed", status: "ended", output: { row: null, rows: [], count: 0 } },
          { key: "installs", do: "rows.read", status: "ended", output: { chosen: [] } },
        ],
      },
      answer: { end: "shaped", said: { data: {
        release: "abcdef01", landed: "2026-12-07T09:05:00+01:00", first_commit: "2026-12-06T23:40:12+01:00", title: "Train landed Dec 7, 9:05 AM",
      } } },
    },
    {
      name: "a train not yet on main says so, and one of a project with no table of installs is found installed nowhere",
      view: {
        about: given("train", { release: "abcdef01", commits: 3, on_main: "no" }),
        done: [
          { key: "train", do: "rows.keyed", status: "ended", output: { row: null, rows: [], count: 0 } },
          { key: "installs", do: "rows.read", status: "failed", why: "the project `shop` has no collection called `deployments`" },
        ],
      },
      answer: { end: "shaped", said: { data: {
        release: "abcdef01", commits: 3, on_main: "no", title: "Train abcdef01", to_main: "not yet on main",
      } } },
    },
  ],
};

function given(shapes, data, more) {
  var about = { pipeline: "x", data: data, shapes: shapes, board: "board", trains: "merge-trains", deployments: "deployments", epoch: "" };
  for (var name in more || {}) about[name] = more[name];
  return about;
}

var WAIT = {};

function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, must: true, do: does, with: given });
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};

// The same, for what it can go on without: nothing, where it failed.
Steps.prototype.may = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given });
  var one = this.done[key];
  if (!one || one.status === "in hand") throw WAIT;
  return one.status === "ended" ? one.output || {} : {};
};

function said(value) {
  return value !== undefined && value !== null && value !== "" && !(Array.isArray(value) && !value.length);
}

function words(value) {
  if (!said(value)) return "";
  return Array.isArray(value) ? value.join(" ") : String(value);
}

function list(value) {
  if (!said(value)) return [];
  if (Array.isArray(value)) return value.map(String);
  return String(value).split(/[\s,]+/).filter(function (one) { return one; });
}

function copy(data) {
  var out = {};
  for (var name in data) out[name] = data[name];
  return out;
}

// The cards of `ids` that are on the board: one that is not is left out.
function onBoard(s, about, key, ids) {
  if (!ids.length) return [];
  return s.need(key, "board.list", { ids: ids }).ids || [];
}

var MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

// A date with its time (`2026-12-07T18:17:00+01:00`) in words, as it was
// said there: `Dec 7, 6:17 PM`. Anything else is said as it is.
function when(value) {
  var at = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})/.exec(words(value));
  if (!at) return words(value);
  var hour = Number(at[4]);
  return MONTHS[Number(at[2]) - 1] + " " + Number(at[3]) + ", " + (hour % 12 || 12) + ":" + at[5] + (hour < 12 ? " AM" : " PM");
}

// The days from `epoch` to when a build began, to three places: from its
// date's own time where it says one, else from `began`.
function days(epoch, date, began) {
  var day = /^(\d{4})-(\d{2})-(\d{2})(?:T(\d{2}:\d{2}(?::\d{2})?))?/;
  var from = day.exec(epoch || ""), on = day.exec(date || "");
  if (on && on[4]) began = on[4];
  var clock = /^\s*(\d{1,2}):(\d{2})(?::(\d{2}))?\s*([AaPp][Mm])?/.exec(began || "");
  if (!from || !on || !clock) return "";
  var hour = Number(clock[1]) % (clock[4] ? 12 : 24) + (clock[4] && /p/i.test(clock[4]) ? 12 : 0);
  var at = Date.UTC(+on[1], +on[2] - 1, +on[3], hour, +clock[2], +(clock[3] || 0));
  return ((at - Date.UTC(+from[1], +from[2] - 1, +from[3])) / 86400000).toFixed(3);
}

// How long a train waited, as a person says it: 42 min, 3 h 5 min, 2 d 4 h.
function waited(seconds) {
  var whole = Math.floor(Number(seconds));
  if (!isFinite(whole)) return "";
  if (whole < 3600) return Math.floor(whole / 60) + " min";
  if (whole < 86400) return Math.floor(whole / 3600) + " h " + Math.floor((whole % 3600) / 60) + " min";
  return Math.floor(whole / 86400) + " d " + Math.floor((whole % 86400) / 3600) + " h";
}

function build(s, about, data) {
  var out = copy(data);
  var cards = onBoard(s, about, "card", list(data.card));
  delete out.card;
  if (cards.length) out.card = cards[0];
  var where = words(data.where);
  var worktree = words(data.worktree) || where.split("/").filter(function (one) { return one; }).pop() || "here";
  out.title = [words(data.kind) || "build", words(data.built)].filter(said).join(" ") + " · " + worktree;
  // Warm or cold, as the measuring read it; anything else is not said, so a row from before stays empty.
  var warmth = words(data.warmth).trim().toLowerCase();
  delete out.warmth;
  if (warmth === "warm" || warmth === "cold") {
    out.warmth = warmth;
    out.title += " · " + warmth;
  }
  if (about.epoch) out.days = days(about.epoch, data.date, data.began);
  return out;
}

function deployment(data) {
  var out = copy(data);
  var commit = words(data.commit), before = words(data.before);
  var commits = list(data.commits);
  out.branch = words(data.branch) || "release";
  out.title = when(data.at) || "Installed " + commit.slice(0, 8);
  if (commit) out.built = "built from " + commit.slice(0, 8) + " of " + out.branch + (said(data.subject) ? ": " + data.subject : "");
  var why = before ? commits.length + " commits since " + before.slice(0, 8) + ": " : "";
  out.why = commits.length ? why + commits.join(" ") : commit;
  return out;
}

// The train a release names: the one row of the table of trains its key
// names (a run of an earlier text taken up mid-way read it as `chosen`).
function trainOf(s, about, release) {
  var found = s.need("train", "rows.keyed", { collection: about.trains, cell: "release", says: release });
  return found.row || (found.chosen || [])[0] || null;
}

function install(s, about, data) {
  var release = words(data.commit).slice(0, 8);
  if (!release) return { none: "it says no commit" };
  var train = trainOf(s, about, release);
  if (!train) return { none: "no train of " + release + " is kept" };
  // When, as a date: an install that says no time marks nothing a date column could keep.
  if (!said(data.at)) return { none: "the install of " + release + " says no time (`at`)" };
  return { data: { release: release, installed: words(data.at) } };
}

function train(s, about, data) {
  var out = copy(data);
  var release = words(data.release).slice(0, 8);
  if (!release) return { none: "it says no release" };
  out.release = release;
  var had = trainOf(s, about, release);
  // A project with no table of installs has none to find. Only the installs of this release are kept (`only`).
  var built = "built from " + release + " ";
  var read = s.may("installs", "rows.read", { collection: about.deployments, saying: { built: { starts: built } }, only: ["chosen"] });
  var installs = read.chosen || read.rows || [];
  var named = onBoard(s, about, "cards", list(data.cards));
  var cards = list(had && had.cards);
  named.forEach(function (card) { if (cards.indexOf(card) < 0) cards.push(card); });
  delete out.cards;
  if (cards.length) out.cards = cards;
  var onMain = data.on_main === true || data.on_main === "yes" ? "yes" : data.on_main === false || data.on_main === "no" ? "no" : "";
  if (onMain) out.on_main = onMain;
  else delete out.on_main;
  var title = said(data.landed) ? "Train landed " + when(data.landed) : had ? "" : "Train " + release;
  if (title) out.title = title;
  if (said(data.to_main_seconds)) out.to_main = waited(data.to_main_seconds);
  else if (onMain === "no") out.to_main = "not yet on main";
  var install = installs.filter(function (row) { return words(row.built).indexOf(built) === 0; }).pop();
  // Its install's time, as the Deployments table keeps it (`at`), or its title where it keeps none.
  var at = install && (said(install.at) ? install.at : install.title);
  if (!said(data.installed) && said(at)) out.installed = words(at);
  return { data: out };
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var data = about.data || {};
  try {
    var made;
    if (about.shapes === "build") made = { data: build(s, about, data) };
    else if (about.shapes === "deployment") made = { data: deployment(data) };
    else if (about.shapes === "install") made = install(s, about, data);
    else if (about.shapes === "train") made = train(s, about, data);
    else made = { none: "it shapes a build, a deployment, an install or a train, and was asked for `" + about.shapes + "`" };
    return { end: "shaped", said: made };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
